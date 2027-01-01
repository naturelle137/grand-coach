// SPDX-License-Identifier: EUPL-1.2

//! Thin, Godot-free adapter around one [`skat_app::Session`].
//!
//! Everything crossing the boundary is the serde form of the `skat-app` plain
//! data types, so GDScript only moves text. Opponent moves are computed on a
//! worker thread; each result carries the generation of the session it was
//! computed for, so a restarted or dropped session never receives it.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use skat_app::{
    AppError, AppEvent, AssistanceLevel, AttemptId, AttemptKind, Budget, Cancel, Card, CardTheme,
    CoachResult, Command, ComparisonRow, EntryAction, EntryGame, EntryStep, Evenings, FocusAnswer,
    FocusCommand, GameLog, GameRecording, LearningFileError, LearningHistory, MistakeSession,
    OpponentMove, PlayerId, PracticeComparison, PreAnswer, PreSession, PreTheme, PriorExposure,
    Progress, REPLAY_COACH_TIME_LIMIT, REPLAY_REVIEW_DECISION_LIMIT, REPLAY_REVIEW_TIME_LIMIT,
    RecordingEnd, RecordingFileError, ReplayCoach, ReplayCoachResult, ReplayPerspective,
    ReplayReviewResult, RetrievalEvent, SeriesCast, SeriesLength, SeriesStore, Session,
    SessionConfig, Stored, ThemeSession, TrainingCommand, TrainingFixture, TrainingSession,
    TrainingTopic, ValidationEvidence, ValidationResponse,
    practice_catalogue::{Observation, PracticeFamily, ValidationSet},
};

/// Structured failure at the boundary, serialised as `{"error": ...}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum AdapterError {
    /// Command or configuration text was not valid for its data type.
    Invalid(String),
    /// The configuration is not allowed (e.g. an unavailable engine).
    Config,
    /// Recording file failure.
    Recording(RecordingFileError),
    /// No completed game is available.
    NoRecording,
    /// `skat-app` rejected the command; the session is unchanged.
    App(AppError),
    /// No training is running.
    NoTraining,
    /// The training refused the command; it is unchanged.
    Training(skat_app::TrainingError),
    /// The own-mistake drill refused the command; it is unchanged.
    Mistake(skat_app::MistakeError),
    /// The card-play theme drill refused the command; it is unchanged.
    Theme(skat_app::ThemeError),
    /// The pre-play theme drill refused the command; it is unchanged.
    PreTheme(skat_app::PreThemeError),
    /// The catalogue or its learning history refused the operation.
    Learning(skat_app::LearningError),
    /// The learning history could not be saved.
    LearningFile(skat_app::LearningFileError),
    /// No club game entry is running (#794).
    NoEntry,
    /// The club game entry refused the step; the entry is unchanged.
    Entry(skat_app::EntryError),
}

impl AdapterError {
    /// JSON text `{"error": ...}` handed to the frontend.
    pub fn to_json(&self) -> String {
        #[derive(Serialize)]
        struct Wrapper<'a> {
            error: &'a AdapterError,
        }
        serde_json::to_string(&Wrapper { error: self }).expect("plain data serialises")
    }
}

struct Computed {
    generation: u64,
    mv: OpponentMove,
}

struct CoachDone {
    generation: u64,
    review: bool,
    result: CoachResult,
}

struct BiddingDone {
    generation: u64,
    result: skat_app::BiddingAdviceResult,
}

/// A finished analysis of the opened recording.
enum ReplayDone {
    Comment(ReplayCoachResult),
    Review(ReplayReviewResult),
}

/// Every analysis thread the adapter started. They run code of this library,
/// which Godot unloads at exit: a thread still running then crashes the
/// process (#900). So none is detached, and dropping this waits for all of
/// them; cancel their work first.
#[derive(Default)]
struct Workers(Vec<JoinHandle<()>>);

impl Workers {
    fn spawn(&mut self, work: impl FnOnce() + Send + 'static) {
        // A finished closure is not yet a finished thread: join, never drop.
        for done in self.0.extract_if(.., |w| w.is_finished()) {
            // A panic was already reported by the panic hook.
            let _ = done.join();
        }
        self.0.push(thread::spawn(work));
    }

    fn running(&self) -> usize {
        self.0.iter().filter(|w| !w.is_finished()).count()
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        for worker in self.0.drain(..) {
            let _ = worker.join();
        }
    }
}

/// The replay coach of the opened recording (D-69) and its two worker slots.
/// Results of another recording are refused by `skat-app` itself (stale key).
struct Replaying {
    coach: ReplayCoach,
    sender: Sender<ReplayDone>,
    receiver: Receiver<ReplayDone>,
    comment: Option<Cancel>,
    review: Option<Cancel>,
    review_started: Option<Instant>,
}

impl Replaying {
    fn stop_comment(&mut self) {
        if let Some(cancel) = self.comment.take() {
            cancel.cancel();
        }
    }

    fn stop_review(&mut self) {
        if let Some(cancel) = self.review.take() {
            cancel.cancel();
        }
        self.coach.cancel_review();
    }

    fn start_comment(&mut self, workers: &mut Workers) {
        let Some(job) = self.coach.request() else {
            return;
        };
        let cancel = Cancel::with_deadline(Instant::now() + REPLAY_COACH_TIME_LIMIT);
        self.comment = Some(cancel.clone());
        let sender = self.sender.clone();
        workers.spawn(move || {
            let _ = sender.send(ReplayDone::Comment(job.run(Some(&cancel))));
        });
    }

    /// Next review decision, bounded by the decision limit and what is left
    /// of the total limit.
    fn start_review(&mut self, workers: &mut Workers) {
        let Some(job) = self.coach.review_job() else {
            return;
        };
        let started = self.review_started.unwrap_or_else(Instant::now);
        let deadline =
            (Instant::now() + REPLAY_REVIEW_DECISION_LIMIT).min(started + REPLAY_REVIEW_TIME_LIMIT);
        let cancel = Cancel::with_deadline(deadline);
        self.review = Some(cancel.clone());
        let sender = self.sender.clone();
        workers.spawn(move || {
            let _ = sender.send(ReplayDone::Review(job.run(Some(&cancel))));
        });
    }
}

/// One session plus its asynchronous opponent computation.
pub struct Adapter {
    session: Session,
    generation: u64,
    cancel: Cancel,
    sender: Sender<Computed>,
    receiver: Receiver<Computed>,
    in_flight: bool,
    coach_sender: Sender<CoachDone>,
    coach_receiver: Receiver<CoachDone>,
    coach_in_flight: bool,
    review_in_flight: bool,
    bidding_sender: Sender<BiddingDone>,
    bidding_receiver: Receiver<BiddingDone>,
    bidding_in_flight: bool,
    learning: Learning,
    practice: Option<Practice>,
    replay: Option<GameRecording>,
    replaying: Option<Replaying>,
    replay_budget: Budget,
    training: Option<Training>,
    mistakes: Option<MistakeSession>,
    /// The real-table game being entered (#794).
    entry: Option<EntryGame>,
    themes: Option<ThemeSession>,
    pre_themes: Option<PreSession>,
    /// The file of the running series (#868).
    series: Option<SeriesStore>,
    /// The stored series offered at the start, until the player chooses.
    /// Nothing is written and no opponent moves meanwhile.
    offer: Option<Box<Session>>,
    workers: Workers,
}

/// A focused counting training outside the game (D-71) and the learning
/// attempt of its current presentation.
struct Training {
    session: TrainingSession,
    attempt: Option<AttemptId>,
    presented: Option<(TrainingFixture, u32)>,
}

/// A command of the own-mistake drill (#743).
#[derive(Deserialize)]
enum MistakeWireCommand {
    Answer(Card),
    Skip,
    Next,
}

#[derive(Deserialize)]
enum FocusWireCommand {
    Answer(FocusAnswer),
    Observe(Observation),
    Help,
    Assistance(AssistanceLevel),
    Skip,
    Retry,
    Next,
    /// Reserved learner validation (#54): the response and the learner's own
    /// report; the submission time is taken here, never sent by the script.
    SubmitValidation {
        response: ValidationWire,
        exposure: PriorExposure,
        own_words: String,
        clarity: String,
    },
}

/// Wire form of [`ValidationResponse`], which has no serde form itself.
#[derive(Deserialize)]
enum ValidationWire {
    Answer(FocusAnswer),
    Skip,
    Unclear,
    Stop,
    UnexpectedAid,
}

impl From<ValidationWire> for ValidationResponse {
    fn from(wire: ValidationWire) -> Self {
        match wire {
            ValidationWire::Answer(a) => Self::Answer(a),
            ValidationWire::Skip => Self::Skip,
            ValidationWire::Unclear => Self::Unclear,
            ValidationWire::Stop => Self::Stop,
            ValidationWire::UnexpectedAid => Self::UnexpectedAid,
        }
    }
}

/// Executable source identity recorded before a validation position is shown
/// (set by `build.rs`).
pub const BUILD_COMMIT: &str = env!("GRAND_COACH_BUILD_COMMIT");

fn unix_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

struct Practice {
    live: Session,
    source: GameRecording,
    attempt: u32,
    live_attempt: Option<AttemptId>,
}

/// The learning history (D-70) and the attempt of the running series. The
/// history is saved only while its file was read cleanly and no other
/// instance holds it: a damaged or unsupported file is kept unchanged.
#[derive(Default)]
struct Learning {
    history: LearningHistory,
    attempt: Option<AttemptId>,
    path: Option<PathBuf>,
    damaged: bool,
    save_failed: bool,
    /// Exclusive lock on the history file, released on drop.
    lock: Option<File>,
    /// Another holder has the lock; nothing is saved.
    locked: bool,
    /// The game log beside the history (#867).
    log: GameLog,
    /// The log file could not be read; it stays unchanged.
    log_damaged: bool,
    /// The evenings beside the history (#869).
    evenings: Evenings,
    /// The evenings file could not be read; it stays unchanged.
    evenings_damaged: bool,
    /// Session generation and games of the series last kept.
    kept: Option<(u64, usize)>,
    /// The data was deleted while a finished game was on the table: that
    /// game is not written again.
    forgotten: bool,
}

/// Tries to lock `<history>.lock` exclusively; returns the held lock and
/// whether someone else has it. The lock file stays behind and only blocks
/// while held. Any other failure does not count as a second instance: saving
/// then reports its own error.
fn lock_history(path: &Path) -> (Option<File>, bool) {
    let mut name = path.as_os_str().to_owned();
    name.push(".lock");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(name);
    let Ok(file) = file else {
        return (None, false);
    };
    match file.try_lock() {
        Ok(()) => (Some(file), false),
        Err(TryLockError::WouldBlock) => (None, true),
        Err(TryLockError::Error(_)) => (None, false),
    }
}

impl Learning {
    /// The file to save to: none without a path, for a damaged file or while
    /// another instance holds the lock.
    fn target(&self) -> Option<&Path> {
        self.path
            .as_deref()
            .filter(|_| !self.damaged && !self.locked)
    }

    /// Whether results are being written to a file that was read cleanly.
    fn reliable(&self) -> bool {
        self.target().is_some() && !self.save_failed
    }

    /// Stores the retrieval events among `events`, starting the series
    /// attempt on the first one.
    fn record(&mut self, events: &[AppEvent], kind: AttemptKind) {
        let retrieval: Vec<RetrievalEvent> = events
            .iter()
            .filter_map(|e| match e {
                AppEvent::Retrieval(r) => Some(*r),
                _ => None,
            })
            .collect();
        let mut attempt = self.attempt;
        self.record_attempt(&mut attempt, kind, &retrieval);
        self.attempt = attempt;
    }

    /// Records `events` in the attempt held in `attempt`, beginning one of
    /// `kind` first when there is none.
    fn record_attempt(
        &mut self,
        attempt: &mut Option<AttemptId>,
        kind: AttemptKind,
        events: &[RetrievalEvent],
    ) {
        if events.is_empty() {
            return;
        }
        let id = match *attempt {
            Some(id) => id,
            None => match self.history.begin_attempt(kind) {
                Ok(id) => *attempt.insert(id),
                Err(_) => return,
            },
        };
        if self.history.record(id, events).is_ok_and(|r| r.added > 0)
            && let Some(path) = self.target()
        {
            // A failed write keeps the in-memory history; the next event retries.
            let _ = self.history.save_local(path);
        }
    }
}

impl Learning {
    fn log_path(path: &Path) -> PathBuf {
        path.with_extension("games.json")
    }

    fn evenings_path(path: &Path) -> PathBuf {
        path.with_extension("evenings.json")
    }

    /// Writes the evenings; a failed write keeps them in memory and the next
    /// game retries.
    fn save_evenings(&mut self) {
        let path = self
            .path
            .as_deref()
            .filter(|_| !self.damaged && !self.locked && !self.evenings_damaged);
        if let Some(path) = path {
            let _ = self.evenings.save_local(Self::evenings_path(path));
        }
    }

    /// Adds a finished game, or its review, to the game log.
    fn log_game(&mut self, game: skat_app::LoggedGame) {
        if self.forgotten || self.evenings.is_deleted(game.recording) || !self.log.record(game) {
            return;
        }
        if let Some(path) = self.target()
            && !self.log_damaged
        {
            // A failed write keeps the in-memory log; the next game retries.
            let _ = self.log.save_local(Self::log_path(path));
        }
    }

    /// Stores the live questions (and their observation responses) of the
    /// running series, starting its attempt when there is none.
    fn record_live(&mut self, observations: &[skat_app::LiveAbstichObservation]) {
        if observations.is_empty() {
            return;
        }
        let id = match self.attempt {
            Some(id) => id,
            None => match self.history.begin_attempt(AttemptKind::Series) {
                Ok(id) => *self.attempt.insert(id),
                Err(_) => return,
            },
        };
        if self.history.record_live_abstich(id, observations) == Ok(true)
            && let Some(path) = self.target()
        {
            let _ = self.history.save_local(path);
        }
    }
}

impl Drop for Adapter {
    /// Cancels all work; dropping `workers` then waits for the threads.
    fn drop(&mut self) {
        self.cancel.cancel();
        self.replay_stop();
    }
}

fn parse_config(json: &str) -> Result<Session, AdapterError> {
    let config: SessionConfig =
        serde_json::from_str(json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
    let mut session = Session::try_new(config).map_err(|_| AdapterError::Config)?;
    session.offer_live_observation_step();
    Ok(session)
}

impl Adapter {
    /// Starts a session from a serialised [`SessionConfig`].
    pub fn new(config_json: &str) -> Result<Adapter, AdapterError> {
        let session = parse_config(config_json)?;
        let (sender, receiver) = channel();
        let (coach_sender, coach_receiver) = channel();
        let (bidding_sender, bidding_receiver) = channel();
        Ok(Adapter {
            session,
            generation: 0,
            cancel: Cancel::new(),
            sender,
            receiver,
            in_flight: false,
            coach_sender,
            coach_receiver,
            coach_in_flight: false,
            review_in_flight: false,
            bidding_sender,
            bidding_receiver,
            bidding_in_flight: false,
            learning: Learning::default(),
            practice: None,
            replay: None,
            replaying: None,
            replay_budget: Budget::INTERACTIVE,
            training: None,
            mistakes: None,
            entry: None,
            themes: None,
            pre_themes: None,
            series: None,
            offer: None,
            workers: Workers::default(),
        })
    }

    /// Replaces the session. Running work is cancelled and its result can no
    /// longer reach the new session. On error the old session stays.
    pub fn restart(&mut self, config_json: &str) -> Result<(), AdapterError> {
        let session = parse_config(config_json)?;
        self.practice = None;
        self.replace_session(session);
        self.learning.attempt = None;
        self.learning.forgotten = false;
        // A new series over the old one: the frontend asked before (#868).
        self.discard_series();
        Ok(())
    }

    /// Keeps the running series in the file at `path` (#868). Returns
    /// `{"offer": {"number", "games"}}` when it holds a series to continue,
    /// `{"unreadable": true}` when it cannot be resumed, else `""`. While
    /// another instance holds the learning history, nothing is read or
    /// written. A second call for the same file changes nothing.
    pub fn use_series_file(&mut self, path: PathBuf) -> String {
        if self.learning.locked || self.series.as_ref().is_some_and(|s| s.path() == path) {
            return String::new();
        }
        self.offer = None;
        let (store, stored) = SeriesStore::open(path);
        self.series = Some(store);
        match stored {
            Stored::Nothing => String::new(),
            Stored::Unreadable => serde_json::json!({"unreadable": true}).to_string(),
            Stored::Series(session) => {
                let games = match session.config().series {
                    SeriesLength::Fixed(games) => Some(games),
                    SeriesLength::Free => None,
                };
                let offer = serde_json::json!({
                    "offer": {"number": session.number(), "games": games}
                });
                self.offer = Some(session);
                offer.to_string()
            }
        }
    }

    /// Continues the offered series and returns its settings, the seed as
    /// text: `{"config": <SessionConfig>, "seed": "..."}`.
    pub fn resume_series(&mut self) -> Result<String, AdapterError> {
        let mut session = self.offer.take().ok_or(AdapterError::NoRecording)?;
        session.offer_live_observation_step();
        let config = session.config();
        self.practice = None;
        self.replace_session(*session);
        self.learning.attempt = None;
        // A finished game missing from the log was deleted (#867); continuing
        // the series must not bring it back.
        self.learning.forgotten = !self.learning.log_damaged
            && self.session.logged_game(0).is_some_and(|game| {
                let games = self.learning.log.games();
                !games.iter().any(|g| g.recording == game.recording)
            });
        Ok(serde_json::json!({"config": config, "seed": config.seed.to_string()}).to_string())
    }

    /// Forgets the stored series; the running one is stored from its next
    /// action.
    pub fn discard_series(&mut self) {
        self.offer = None;
        if let Some(store) = &mut self.series {
            store.remove();
        }
    }

    /// Stores the running series after a change. Practice leaves the file of
    /// the series as it is.
    fn save_series(&mut self) {
        if self.practice.is_none()
            && self.offer.is_none()
            && let Some(store) = &mut self.series
        {
            store.save(&self.session);
        }
    }

    fn replace_session(&mut self, session: Session) -> Session {
        self.cancel.cancel();
        self.cancel = Cancel::new();
        self.generation += 1;
        let (sender, receiver) = channel();
        self.sender = sender;
        self.receiver = receiver;
        self.in_flight = false;
        let (coach_sender, coach_receiver) = channel();
        self.coach_sender = coach_sender;
        self.coach_receiver = coach_receiver;
        self.coach_in_flight = false;
        self.review_in_flight = false;
        let (bidding_sender, bidding_receiver) = channel();
        self.bidding_sender = bidding_sender;
        self.bidding_receiver = bidding_receiver;
        self.bidding_in_flight = false;
        std::mem::replace(&mut self.session, session)
    }

    /// Keeps the learning history in the file at `path`: a valid file is
    /// loaded, a missing one is created by the first event, a damaged one
    /// stays unchanged and the history then lives in memory only. The adapter
    /// locks the file for its lifetime; while another instance holds that
    /// lock the history is read but never saved ([`Adapter::learning_locked`]).
    pub fn use_learning_file(&mut self, path: PathBuf) {
        let mut learning = Learning::default();
        // A restart on the same file keeps the lock; lock before reading so a
        // previous holder's last save is included.
        let held = (self.learning.path.as_ref() == Some(&path))
            .then(|| self.learning.lock.take())
            .flatten();
        (learning.lock, learning.locked) =
            held.map_or_else(|| lock_history(&path), |lock| (Some(lock), false));
        match LearningHistory::open_local(&path) {
            Ok(history) => learning.history = history,
            Err(error) => {
                learning.history.invalidate_exposure();
                learning.damaged = !matches!(error, LearningFileError::Missing);
            }
        }
        match GameLog::open_local(Learning::log_path(&path)) {
            Ok(log) => learning.log = log,
            Err(error) => learning.log_damaged = !matches!(error, LearningFileError::Missing),
        }
        match Evenings::open_local(Learning::evenings_path(&path)) {
            Ok(evenings) => learning.evenings = evenings,
            Err(error) => learning.evenings_damaged = !matches!(error, LearningFileError::Missing),
        }
        learning.path = Some(path);
        self.learning = learning;
    }

    /// What "Mein Skat" shows about real games (#867), as JSON: the
    /// `Progress` of the game log and whether its file is damaged.
    pub fn progress_json(&self) -> String {
        let progress = Progress::of(&self.learning.log, &self.learning.history);
        serde_json::json!({"progress": progress, "damaged": self.learning.log_damaged}).to_string()
    }

    /// The evenings "Mein Skat" lists (#869), latest first, and the entered
    /// club games apart.
    pub fn evenings_json(&self) -> String {
        let evenings: Vec<_> = self
            .learning
            .evenings
            .evenings()
            .into_iter()
            .map(|e| {
                let totals = e.sheet.totals();
                let own = totals[PlayerId::HUMAN.index()];
                serde_json::json!({
                    "id": e.id,
                    "date": e.date,
                    "games": e.sheet.records.len(),
                    "place": 1 + totals.iter().filter(|&&t| t > own).count(),
                    "totals": totals,
                    "cast": SeriesCast::for_seed(e.seed),
                })
            })
            .collect();
        let club: Vec<_> = self
            .learning
            .evenings
            .club()
            .map(|c| {
                serde_json::json!({
                    "id": c.id,
                    "game": c.game,
                    "kept": c.recording.is_some(),
                })
            })
            .collect();
        serde_json::json!({"evenings": evenings, "club": club,
            "damaged": self.learning.evenings_damaged})
        .to_string()
    }

    /// The score sheet of one evening and which of its games can be opened;
    /// `null` for an unknown one.
    pub fn evening_json(&self, id: u64) -> String {
        let value = self.learning.evenings.evening(id).map(|e| {
            serde_json::json!({
                "id": e.id,
                "date": e.date,
                "sheet": e.sheet,
                "kept": e.games.iter().map(|g| g.recording.is_some()).collect::<Vec<_>>(),
                "cast": SeriesCast::for_seed(e.seed),
            })
        });
        serde_json::json!(value).to_string()
    }

    /// Opens game `index` (from 0) of the evening `id` for the review.
    pub fn open_evening_game(&mut self, id: u64, index: usize) -> Result<(), AdapterError> {
        let recording = self
            .learning
            .evenings
            .evening(id)
            .and_then(|e| e.games.get(index)?.recording.clone())
            .ok_or(AdapterError::NoRecording)?;
        self.open_replay(recording)
    }

    /// Opens the kept club game `id` for the review.
    pub fn open_club_game(&mut self, id: u64) -> Result<(), AdapterError> {
        let recording = self
            .learning
            .evenings
            .club()
            .find(|c| c.id == id)
            .and_then(|c| c.recording.clone())
            .ok_or(AdapterError::NoRecording)?;
        self.open_replay(recording)
    }

    /// Deletes one evening or club game, its figures included. Saved
    /// recordings and the drill positions stay.
    pub fn delete_evening(&mut self, id: u64) -> Result<(), AdapterError> {
        if self.learning.locked {
            return Err(AdapterError::LearningFile(LearningFileError::Io));
        }
        let mut evenings = self.learning.evenings.clone();
        let games = evenings.delete(id);
        if let Some(path) = self.learning.path.as_deref() {
            // The evenings first: nothing else changes if they cannot be
            // written.
            if !self.learning.evenings_damaged && !self.learning.damaged {
                evenings
                    .save_local(Learning::evenings_path(path))
                    .map_err(AdapterError::LearningFile)?;
            }
        }
        self.learning.evenings = evenings;
        if self.learning.log.remove(&games)
            && !self.learning.log_damaged
            && let Some(path) = self.learning.target()
        {
            self.learning
                .log
                .save_local(Learning::log_path(path))
                .map_err(AdapterError::LearningFile)?;
        }
        if self.learning.history.forget_post_game(&games) {
            self.save_focus()?;
        }
        Ok(())
    }

    /// Deletes the game log and the learning history on this computer, damaged
    /// files included. Recordings the player saved stay. Refused while another
    /// instance holds the files.
    pub fn forget_progress(&mut self) -> Result<(), AdapterError> {
        if self.learning.locked {
            return Err(AdapterError::LearningFile(LearningFileError::Io));
        }
        let mut history = LearningHistory::new();
        // Earlier exposures are unknown now.
        history.invalidate_exposure();
        if let Some(path) = self.learning.path.as_deref() {
            // A damaged history is removed, not replaced in place.
            GameLog::delete_local(path)
                .and_then(|()| GameLog::delete_local(Learning::log_path(path)))
                .and_then(|()| GameLog::delete_local(Learning::evenings_path(path)))
                .and_then(|()| history.save_local(path))
                .map_err(AdapterError::LearningFile)?;
        }
        self.stop_training();
        self.learning.history = history;
        self.learning.log = GameLog::default();
        self.learning.damaged = false;
        self.learning.log_damaged = false;
        self.learning.save_failed = false;
        self.learning.attempt = None;
        if let Some(practice) = &mut self.practice {
            practice.live_attempt = None;
        }
        let live = self.practice.as_ref().map_or(&self.session, |p| &p.live);
        self.learning.forgotten = live.logged_game(0).is_some();
        // Kept without a game, but remembering what must not come back.
        self.learning
            .evenings
            .clear(live.completed_recordings_privileged());
        self.learning.evenings_damaged = false;
        self.learning.save_evenings();
        Ok(())
    }

    /// Whether another instance holds the learning history, so this one does
    /// not save it.
    pub fn learning_locked(&self) -> bool {
        self.learning.locked
    }

    /// Selects the optional learned debriefing order (or Classic FIFO) and
    /// returns whether it is active; a missing model leaves Classic active.
    pub fn set_learned_debrief(&mut self, enabled: bool) -> bool {
        self.session.set_learned_debrief(enabled);
        self.session.debrief_model_enabled()
    }

    /// Number of recorded retrieval events (question, answer, skip, help).
    pub fn learning_events(&self) -> usize {
        self.learning.history.events().len()
    }

    /// The descriptive overview of the learning history as JSON
    /// (`LearningSummary`), computed by `skat-app` from the same history the
    /// egui frontend reads.
    pub fn learning_summary_json(&self) -> String {
        serde_json::to_string(&self.learning.history.summary()).expect("plain data serialises")
    }

    /// Enters a focused counting training of `topic_json` with the support
    /// `assistance_json`. The running game is not touched.
    pub fn start_training(
        &mut self,
        topic_json: &str,
        assistance_json: &str,
    ) -> Result<(), AdapterError> {
        let topic: TrainingTopic =
            serde_json::from_str(topic_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let assistance: AssistanceLevel = serde_json::from_str(assistance_json)
            .map_err(|e| AdapterError::Invalid(e.to_string()))?;
        self.training = Some(Training {
            session: TrainingSession::new(topic, assistance),
            attempt: None,
            presented: None,
        });
        self.record_training();
        Ok(())
    }

    /// Executes a serialised [`TrainingCommand`]; a refused one changes nothing.
    pub fn training_command_json(&mut self, command_json: &str) -> Result<(), AdapterError> {
        let command: TrainingCommand =
            serde_json::from_str(command_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let training = self.training.as_mut().ok_or(AdapterError::NoTraining)?;
        training
            .session
            .execute(command)
            .map_err(AdapterError::Training)?;
        self.record_training();
        Ok(())
    }

    /// The catalogue family a review or debriefing moment's concept
    /// (`Concept` JSON) can practise, as `PracticeFamily` JSON; `None` when
    /// there is none, so no practice is offered.
    pub fn moment_family_json(concept_json: &str) -> Result<Option<String>, AdapterError> {
        let concept: skat_app::practice_catalogue::Concept =
            serde_json::from_str(concept_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        Ok(PracticeFamily::for_concept(concept)
            .map(|f| serde_json::to_string(&f).expect("family serialises")))
    }

    /// The practice families in their fixed menu order as JSON
    /// `[{"family": <PracticeFamily>, "text": <Fluent key>}, ...]`.
    pub fn focus_families_json() -> String {
        let list: Vec<_> = skat_app::practice_catalogue::families()
            .into_iter()
            .map(|(family, text)| serde_json::json!({"family": family, "text": text}))
            .collect();
        serde_json::to_string(&list).expect("families serialise")
    }

    /// Enters the catalogue session of a moment's family exactly as the
    /// menu does; a concept without a family is refused and changes nothing.
    pub fn start_focus_from_moment(&mut self, concept_json: &str) -> Result<(), AdapterError> {
        let family = Self::moment_family_json(concept_json)?
            .ok_or_else(|| AdapterError::Invalid("no practice family".into()))?;
        self.start_focus(&family)
    }

    /// The `PracticeFamily` JSON offered after a settled live question, if any.
    pub fn live_practice_family_json(&self) -> Option<String> {
        let family = self.session.live_abstich()?.practice_family()?;
        Some(serde_json::to_string(&family).expect("family serialises"))
    }

    /// Enters the catalogue session offered by the settled live question
    /// exactly as the menu does; nothing of the live position is passed. A
    /// question that is not settled or supported is refused, changing nothing.
    pub fn start_focus_from_live(&mut self) -> Result<(), AdapterError> {
        let family = self
            .live_practice_family_json()
            .ok_or_else(|| AdapterError::Invalid("no practice family".into()))?;
        self.start_focus(&family)
    }

    /// Starts a catalogue family and records its presentation before display.
    pub fn start_focus(&mut self, family_json: &str) -> Result<(), AdapterError> {
        let family: PracticeFamily =
            serde_json::from_str(family_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let reliable = self.learning.reliable();
        let mut session = TrainingSession::catalogue(
            family,
            AssistanceLevel::AnswerBeforeReveal,
            &mut self.learning.history,
            reliable,
        )
        .map_err(AdapterError::Learning)?
        .with_observation_step();
        if let Err(error) = self.save_focus() {
            session.withhold_focus_credit(&mut self.learning.history);
            return Err(error);
        }
        self.training = Some(Training {
            session,
            attempt: None,
            presented: None,
        });
        Ok(())
    }

    /// Starts the fresh position offered after a settled catalogue session of
    /// a theme with a generator. Refused without changing anything otherwise,
    /// and when no position is found (`Learning(NoFreshPosition)`); the
    /// catalogue session then stays.
    pub fn start_fresh_position(&mut self) -> Result<(), AdapterError> {
        let training = self.training.as_ref().ok_or(AdapterError::NoTraining)?;
        let fresh = training
            .session
            .fresh_position(&mut self.learning.history)
            .map_err(AdapterError::Learning)?;
        let previous = std::mem::replace(
            &mut self.training.as_mut().expect("training exists").session,
            fresh,
        );
        if let Err(error) = self.save_focus() {
            self.training.as_mut().expect("training exists").session = previous;
            return Err(error);
        }
        Ok(())
    }

    fn save_focus(&mut self) -> Result<(), AdapterError> {
        if let Some(path) = self.learning.target() {
            if let Err(error) = self.learning.history.save_local(path) {
                self.learning.save_failed = true;
                return Err(AdapterError::LearningFile(error));
            }
            self.learning.save_failed = false;
        }
        Ok(())
    }

    /// Deliberately starts a reserved validation session (`ValidationSet`
    /// JSON). It needs a durably saved history: an unreliable file refuses it
    /// and a failed write withdraws the position before it is shown.
    pub fn start_validation(&mut self, set_json: &str) -> Result<(), AdapterError> {
        let set: ValidationSet =
            serde_json::from_str(set_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let previous = self.learning.history.clone();
        let evidence = ValidationEvidence::new(set, BUILD_COMMIT.into(), unix_time());
        let reliable = self.learning.reliable();
        let mut session =
            TrainingSession::validation(evidence, &mut self.learning.history, reliable)
                .map_err(AdapterError::Learning)?;
        let saved = self.save_focus();
        if saved.is_err() || !self.learning.reliable() {
            session.withhold_focus_credit(&mut self.learning.history);
            self.learning.history = previous;
            return Err(saved.err().unwrap_or(AdapterError::NoTraining));
        }
        self.training = Some(Training {
            session,
            attempt: None,
            presented: None,
        });
        Ok(())
    }

    /// The build identity shown on the validation confirmation.
    pub fn build_commit() -> &'static str {
        BUILD_COMMIT
    }

    /// Executes one catalogue transition using the shared learning history.
    pub fn focus_command_json(&mut self, json: &str) -> Result<(), AdapterError> {
        let wire: FocusWireCommand =
            serde_json::from_str(json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let command = match wire {
            FocusWireCommand::Answer(a) => FocusCommand::Answer(a),
            FocusWireCommand::Observe(o) => FocusCommand::Observe(o),
            FocusWireCommand::Help => FocusCommand::Help,
            FocusWireCommand::Assistance(a) => FocusCommand::Assistance(a),
            FocusWireCommand::Skip => FocusCommand::Skip,
            FocusWireCommand::Retry => FocusCommand::Retry,
            FocusWireCommand::Next => FocusCommand::Next,
            FocusWireCommand::SubmitValidation {
                response,
                exposure,
                own_words,
                clarity,
            } => FocusCommand::SubmitValidation {
                response: response.into(),
                exposure,
                own_words,
                clarity,
                submitted_at: unix_time(),
            },
        };
        let reliable = self.learning.reliable();
        let training = self.training.as_mut().ok_or(AdapterError::NoTraining)?;
        let previous = training.session.clone();
        let view = training
            .session
            .focus_view()
            .ok_or(AdapterError::NoTraining)?;
        let prior = view.entry.attempt;
        let validation = view.entry.validation.is_some();
        if validation && !reliable {
            return Err(AdapterError::NoTraining);
        }
        let previous_history = validation.then(|| self.learning.history.clone());
        training
            .session
            .execute_focus(command, &mut self.learning.history, reliable)
            .map_err(AdapterError::Learning)?;
        if let Err(error) = self.save_focus() {
            let training = self.training.as_mut().expect("training exists");
            // Never expose a new position after a failed durable write: the
            // old file could label it unseen after a restart.
            if validation
                || training
                    .session
                    .focus_view()
                    .is_some_and(|v| v.entry.attempt != prior)
            {
                training.session = previous;
                if let Some(history) = previous_history {
                    self.learning.history = history;
                }
            }
            training
                .session
                .withhold_focus_credit(&mut self.learning.history);
            return Err(error);
        }
        Ok(())
    }

    /// Permitted position and feedback only after explicit reveal.
    pub fn focus_view_json(&self) -> Option<String> {
        let view = self.training.as_ref()?.session.focus_view()?;
        let mut json = serde_json::json!({"entry": view.entry, "position": view.position,
            "family": view.family, "number": view.number, "count": view.count,
            "expected": view.feedback.as_ref().and_then(skat_app::focus_expected),
            "feedback": view.feedback, "settled": view.settled,
            "observation": view.observation});
        // Offer and source appear only when they apply; other views stay as before.
        if view.fresh_offer {
            json["fresh_offer"] = true.into();
        }
        if let Some(source) = view.fresh {
            json["fresh"] = serde_json::json!(source);
        }
        Some(json.to_string())
    }

    /// Leaves the training; the history keeps its events.
    pub fn stop_training(&mut self) {
        self.training = None;
        self.mistakes = None;
        self.themes = None;
        self.pre_themes = None;
    }

    /// How many own weak card moments the history holds to drill (#743).
    pub fn mistake_count(&self) -> usize {
        MistakeSession::available(&self.learning.history)
    }

    /// Starts the own-mistake drill and records its first presentation before
    /// display. Refused with `Learning(NoOwnMistakes)` without stored moments.
    pub fn start_mistakes(&mut self) -> Result<(), AdapterError> {
        let session =
            MistakeSession::start(&mut self.learning.history).map_err(AdapterError::Learning)?;
        self.save_focus()?;
        self.training = None;
        self.mistakes = Some(session);
        Ok(())
    }

    /// Executes one drill command; the stored response is saved before it is
    /// shown.
    pub fn mistake_command_json(&mut self, json: &str) -> Result<(), AdapterError> {
        let wire: MistakeWireCommand =
            serde_json::from_str(json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let session = self.mistakes.as_mut().ok_or(AdapterError::NoTraining)?;
        let history = &mut self.learning.history;
        match wire {
            MistakeWireCommand::Answer(card) => session.answer(history, card),
            MistakeWireCommand::Skip => session.skip(history),
            MistakeWireCommand::Next => session.next(history),
        }
        .map_err(AdapterError::Mistake)?;
        self.save_focus()
    }

    /// The drill's `MistakeView` as JSON; the better card is inside only once
    /// the position is settled.
    pub fn mistake_view_json(&self) -> Option<String> {
        self.mistakes
            .as_ref()
            .map(|s| serde_json::to_string(&s.view()).expect("plain data serialises"))
    }

    /// Starts the card-play theme drill `theme` (a theme id such as
    /// `draw-trumpf`) and records its first presentation before display.
    pub fn start_theme(&mut self, theme: &str) -> Result<(), AdapterError> {
        let theme = CardTheme::ALL
            .into_iter()
            .find(|t| t.id() == theme)
            .ok_or_else(|| AdapterError::Invalid(format!("unknown theme {theme}")))?;
        let seed = ThemeSession::next_seed(&self.learning.history, theme);
        let session = ThemeSession::start(&mut self.learning.history, theme, seed)
            .map_err(AdapterError::Theme)?;
        self.save_focus()?;
        self.training = None;
        self.mistakes = None;
        self.themes = Some(session);
        Ok(())
    }

    /// Executes one theme drill command; the stored response is saved before
    /// it is shown.
    pub fn theme_command_json(&mut self, json: &str) -> Result<(), AdapterError> {
        let wire: MistakeWireCommand =
            serde_json::from_str(json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let session = self.themes.as_mut().ok_or(AdapterError::NoTraining)?;
        let history = &mut self.learning.history;
        match wire {
            MistakeWireCommand::Answer(card) => session.answer(history, card),
            MistakeWireCommand::Skip => session.skip(history),
            MistakeWireCommand::Next => session.next(history),
        }
        .map_err(AdapterError::Theme)?;
        self.save_focus()
    }

    /// The theme drill's `ThemeView` as JSON; the better card is inside only
    /// once the position is settled.
    pub fn theme_view_json(&self) -> Option<String> {
        self.themes
            .as_ref()
            .map(|s| serde_json::to_string(&s.view()).expect("plain data serialises"))
    }

    /// Starts the pre-play theme drill `theme` (a theme id such as
    /// `bid-limit`), or with `own` the drill of the learner's own pre-play
    /// moments, and records its first presentation before display.
    pub fn start_pre_theme(&mut self, theme: &str) -> Result<(), AdapterError> {
        let history = &mut self.learning.history;
        let session = if theme == "own" {
            PreSession::start_own(history)
        } else {
            let theme = PreTheme::of_id(theme)
                .ok_or_else(|| AdapterError::Invalid(format!("unknown theme {theme}")))?;
            let seed = PreSession::next_seed(history, theme);
            PreSession::start(history, theme, seed)
        }
        .map_err(AdapterError::PreTheme)?;
        self.save_focus()?;
        self.training = None;
        self.mistakes = None;
        self.themes = None;
        self.pre_themes = Some(session);
        Ok(())
    }

    /// Executes one pre-play drill command (`{"Answer": answer}`, `"Skip"`,
    /// `"Next"`); the stored response is saved before it is shown.
    pub fn pre_theme_command_json(&mut self, json: &str) -> Result<(), AdapterError> {
        #[derive(Deserialize)]
        enum Wire {
            Answer(PreAnswer),
            Skip,
            Next,
        }
        let wire: Wire =
            serde_json::from_str(json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let session = self.pre_themes.as_mut().ok_or(AdapterError::NoTraining)?;
        let history = &mut self.learning.history;
        match wire {
            Wire::Answer(answer) => session.answer(history, answer),
            Wire::Skip => session.skip(history),
            Wire::Next => session.next(history),
        }
        .map_err(AdapterError::PreTheme)?;
        self.save_focus()
    }

    /// The pre-play drill's `PreView` as JSON; the better answer is inside
    /// only once the position is settled.
    pub fn pre_theme_view_json(&self) -> Option<String> {
        self.pre_themes
            .as_ref()
            .map(|s| serde_json::to_string(&s.view()).expect("plain data serialises"))
    }

    /// Per pre-play theme the recent matching answers, and the number of the
    /// learner's own pre-play moments, as JSON.
    pub fn pre_theme_recent_json(&self) -> String {
        let history = &self.learning.history;
        serde_json::json!({
            "recent": history.pre_recent(),
            "own": PreSession::own_available(history, None),
        })
        .to_string()
    }

    /// Per theme the recent answers that matched the coach's card, as JSON.
    pub fn theme_recent_json(&self) -> String {
        serde_json::to_string(&self.learning.history.theme_recent()).expect("plain data serialises")
    }

    /// Keeps the weak card moments the finished debrief reviews found
    /// (#743). Idempotent; ordinary games only, never same-deal practice.
    fn record_mistakes(&mut self) {
        if self.practice.is_some() || self.learning.forgotten {
            return;
        }
        let mut changed = false;
        for moment in self.session.coach_mistakes() {
            changed |= self.learning.history.record_mistake(&moment) == Ok(true);
        }
        for moment in self.session.coach_pre_moments() {
            changed |= self.learning.history.record_pre_moment(&moment) == Ok(true);
        }
        if changed && let Some(path) = self.learning.target() {
            let _ = self.learning.history.save_local(path);
        }
    }

    /// The running training's `TrainingView` as JSON, if one runs.
    pub fn training_view_json(&self) -> Option<String> {
        self.training
            .as_ref()
            .filter(|t| t.session.focus_view().is_none())
            .map(|t| serde_json::to_string(&t.session.view()).expect("plain data serialises"))
    }

    /// Records the events of the current presentation, one attempt each.
    fn record_training(&mut self) {
        let Some(training) = self.training.as_mut() else {
            return;
        };
        let presented = training.session.presentation();
        if training.presented != Some(presented) {
            training.presented = Some(presented);
            training.attempt = None;
        }
        let events = training.session.take_events();
        let kind = training.session.attempt_kind();
        let mut attempt = training.attempt;
        self.learning.record_attempt(&mut attempt, kind, &events);
        if let Some(training) = self.training.as_mut() {
            training.attempt = attempt;
        }
    }

    /// Start or retry practice using the current deal without exposing its recording.
    pub fn practice(&mut self) -> Result<(), AdapterError> {
        self.start_practice(None)
    }

    /// Start practice from the opened recording.
    pub fn practice_replay(&mut self) -> Result<(), AdapterError> {
        let source = self.replay.clone().ok_or(AdapterError::NoRecording)?;
        if self.practice.is_some() {
            return Err(AdapterError::Config);
        }
        self.start_practice(Some(source))
    }

    fn start_practice(&mut self, source: Option<GameRecording>) -> Result<(), AdapterError> {
        let (source, attempt) = match &self.practice {
            Some(p) => (
                p.source.clone(),
                p.attempt.checked_add(1).ok_or(AdapterError::Config)?,
            ),
            None => (
                source
                    .or_else(|| self.session.export_current_recording_privileged())
                    .ok_or(AdapterError::Config)?,
                1,
            ),
        };
        let session = self
            .session
            .start_practice(&source)
            .map_err(|_| AdapterError::Config)?;
        if self.practice.is_none() {
            let live = self.replace_session(session);
            self.practice = Some(Practice {
                live,
                source,
                attempt,
                live_attempt: self.learning.attempt,
            });
        } else {
            self.replace_session(session);
            self.practice.as_mut().expect("practice exists").attempt = attempt;
        }
        self.learning.attempt = None;
        Ok(())
    }

    /// Finished comparison, containing only permitted decision contexts.
    pub fn comparison_json(&self) -> Option<String> {
        let source = &self.practice.as_ref()?.source;
        let attempt = self.session.finished_practice_privileged()?;
        let comparison = PracticeComparison::new(source, &attempt).ok()?;
        let rows: Vec<_> = comparison.rows.iter().map(|row| match row {
            ComparisonRow::Identical { count } => serde_json::json!({"count": count}),
            ComparisonRow::Diverged { ordinal, original, attempt } =>
                serde_json::json!({"ordinal": ordinal, "original": original, "attempt": attempt}),
        }).collect();
        Some(serde_json::to_string(&rows).expect("plain data serialises"))
    }

    /// Return to the unchanged live series.
    pub fn return_to_series(&mut self) {
        if let Some(practice) = self.practice.take() {
            self.replace_session(practice.live);
            self.learning.attempt = practice.live_attempt;
        }
    }

    fn record_learning(&mut self, events: &[AppEvent]) {
        let kind = self
            .practice
            .as_ref()
            .map_or(AttemptKind::Series, |p| AttemptKind::Practice {
                attempt: p.attempt,
            });
        if events
            .iter()
            .any(|e| matches!(e, AppEvent::GameStarted { .. }))
        {
            self.learning.forgotten = false;
        }
        self.learning.record(events, kind);
        if let Some(game) = self.session.logged_game(unix_time()) {
            self.learning.log_game(game);
        }
        self.keep_evening();
        if events.contains(&AppEvent::LiveAbstich) && self.practice.is_none() {
            self.learning
                .record_live(self.session.live_abstich_observations());
        }
    }

    /// Keeps the series on the table among the evenings once a game more is
    /// finished (#869).
    fn keep_evening(&mut self) {
        if self.practice.is_some() {
            return;
        }
        let games = self.session.completed_recordings_privileged();
        let state = (self.generation, games.len());
        if self.learning.kept == Some(state) {
            return;
        }
        self.learning.kept = Some(state);
        if self
            .learning
            .evenings
            .record_series(self.session.sheet(), games, unix_time())
        {
            self.learning.save_evenings();
        }
    }

    /// Generation of the current session; changes on every restart.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The human's permitted view as JSON (`TableView`).
    pub fn view_json(&self) -> String {
        serde_json::to_string(&self.session.view()).expect("plain data serialises")
    }

    /// The explicitly entered guided dialogue (`Option<GuidedView>`) as JSON;
    /// `null` when none is open.
    pub fn guided_json(&self) -> String {
        serde_json::to_string(&self.session.guided()).expect("plain data serialises")
    }

    /// The explicitly entered live Abstich question (`Option<LiveAbstichView>`)
    /// as JSON; `null` when none is open.
    pub fn live_abstich_json(&self) -> String {
        serde_json::to_string(&self.session.live_abstich()).expect("plain data serialises")
    }

    /// The optional look back at a played, settled live question
    /// (`Option<LiveCompareView>`) as JSON; `null` when none is offered.
    pub fn live_compare_json(&self) -> String {
        serde_json::to_string(&self.session.live_compare()).expect("plain data serialises")
    }

    /// Resource keys of the figure catalogue, indexed by `FigureId`, so a
    /// frontend resolves the view's cast to names and portraits (D-72).
    pub fn figure_keys_json() -> String {
        let keys: Vec<&str> = skat_app::FIGURES.iter().map(|f| f.key).collect();
        serde_json::to_string(&keys).expect("plain data serialises")
    }

    /// Executes a serialised [`Command`]; returns the events as JSON.
    pub fn execute_json(&mut self, command_json: &str) -> Result<String, AdapterError> {
        let command: Command =
            serde_json::from_str(command_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let events = self.session.execute(command).map_err(AdapterError::App)?;
        self.record_learning(&events);
        self.save_series();
        Ok(serde_json::to_string(&events).expect("plain data serialises"))
    }

    /// Saves the current completed game without overwriting an existing file.
    pub fn save_recording(&self, path: &std::path::Path) -> Result<(), AdapterError> {
        let recording = self
            .session
            .export_current_recording_privileged()
            .filter(|r| r.end != RecordingEnd::InProgress)
            .ok_or(AdapterError::NoRecording)?;
        recording
            .save_local_new(path)
            .map_err(AdapterError::Recording)
    }

    /// Starts entering a real-table game (#794): `learner_json` is the own
    /// seat, `hand_json` the own ten cards. Replaces an earlier entry.
    pub fn entry_start(
        &mut self,
        learner_json: &str,
        hand_json: &str,
        kontra_re: bool,
    ) -> Result<String, AdapterError> {
        let learner: skat_app::Seat =
            serde_json::from_str(learner_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let hand: Vec<Card> =
            serde_json::from_str(hand_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let entry = EntryGame::new(learner, &hand, kontra_re).map_err(AdapterError::Entry)?;
        self.entry = Some(entry);
        self.entry_view_json()
    }

    fn entering(&mut self) -> Result<&mut EntryGame, AdapterError> {
        self.entry.as_mut().ok_or(AdapterError::NoEntry)
    }

    /// Sets the series standing of the entered game (#913): JSON
    /// `EntrySeries`, or `null` to clear it.
    pub fn entry_series(&mut self, series_json: &str) -> Result<String, AdapterError> {
        let series: Option<skat_app::EntrySeries> =
            serde_json::from_str(series_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        self.entering()?
            .set_series(series)
            .map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Enters the bidding by its result: the declarer's seat (JSON) and the
    /// final bid value. The bids are synthesised and marked.
    pub fn entry_bid_result(
        &mut self,
        declarer_json: &str,
        value: u16,
    ) -> Result<String, AdapterError> {
        let declarer: skat_app::Seat = serde_json::from_str(declarer_json)
            .map_err(|e| AdapterError::Invalid(e.to_string()))?;
        self.entering()?
            .enter_bid_result(declarer, value)
            .map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Enters one step (JSON `EntryStep`); returns the new entry view.
    pub fn entry_step(&mut self, step_json: &str) -> Result<String, AdapterError> {
        let step: EntryStep =
            serde_json::from_str(step_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        self.entering()?.enter(step).map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Takes back the last change: a step, a bidding result or a correction.
    pub fn entry_undo(&mut self) -> Result<String, AdapterError> {
        self.entering()?.undo().map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Replaces the step at `index` with the `EntryAction` (JSON) (#829).
    pub fn entry_replace(
        &mut self,
        index: usize,
        action_json: &str,
    ) -> Result<String, AdapterError> {
        let action: EntryAction =
            serde_json::from_str(action_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        self.entering()?
            .replace(index, action)
            .map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Takes the step at `index` out.
    pub fn entry_remove(&mut self, index: usize) -> Result<String, AdapterError> {
        self.entering()?
            .remove(index)
            .map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Discards the kept steps that do not fit.
    pub fn entry_drop_kept(&mut self) -> Result<String, AdapterError> {
        self.entering()?.drop_kept();
        self.entry_view_json()
    }

    /// Exchanges the card `old` of the own hand for `new`.
    pub fn entry_replace_hand(&mut self, old: u8, new: u8) -> Result<String, AdapterError> {
        let card =
            |i: u8| Card::from_index(i).ok_or_else(|| AdapterError::Invalid(format!("card {i}")));
        let (old, new) = (card(old)?, card(new)?);
        self.entering()?
            .replace_hand(old, new)
            .map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Replaces the bidding by its result.
    pub fn entry_replace_bid_result(
        &mut self,
        declarer_json: &str,
        value: u16,
    ) -> Result<String, AdapterError> {
        let declarer: skat_app::Seat = serde_json::from_str(declarer_json)
            .map_err(|e| AdapterError::Invalid(e.to_string()))?;
        self.entering()?
            .replace_bid_result(declarer, value)
            .map_err(AdapterError::Entry)?;
        self.entry_view_json()
    }

    /// Takes the bidding out to enter its sequence; later steps are kept.
    pub fn entry_reopen_bidding(&mut self) -> Result<String, AdapterError> {
        self.entering()?.reopen_bidding();
        self.entry_view_json()
    }

    /// The entry view before the step at `index`: what can replace it.
    pub fn entry_view_before(&self, index: usize) -> Result<String, AdapterError> {
        let entry = self.entry.as_ref().ok_or(AdapterError::NoEntry)?;
        let view = entry.view_before(index);
        Ok(serde_json::to_string(&view).expect("plain data serialises"))
    }

    /// The entry as JSON `EntryView`: whose step is next, the legal
    /// non-card actions, the cards that can be played, the derived hidden
    /// cards once every trick is in.
    pub fn entry_view_json(&self) -> Result<String, AdapterError> {
        let entry = self.entry.as_ref().ok_or(AdapterError::NoEntry)?;
        Ok(serde_json::to_string(&entry.view()).expect("plain data serialises"))
    }

    /// Leaves the entry without saving.
    pub fn entry_discard(&mut self) {
        self.entry = None;
    }

    /// Saves the entered game as a new local recording with the "entered"
    /// marker, never replacing a file.
    pub fn entry_save(&mut self, path: &std::path::Path) -> Result<(), AdapterError> {
        let recording = self.entry_recording()?;
        recording
            .save_local_new(path)
            .map_err(AdapterError::Recording)?;
        self.log_entered(&recording);
        Ok(())
    }

    fn entry_recording(&self) -> Result<GameRecording, AdapterError> {
        self.entry
            .as_ref()
            .ok_or(AdapterError::NoEntry)?
            .recording()
            .map_err(AdapterError::Entry)
    }

    /// Counts a completely entered club game, once per recording (#867).
    fn log_entered(&mut self, recording: &GameRecording) {
        if self.learning.evenings.record_club(recording, unix_time()) {
            self.learning.save_evenings();
        }
        if let Some(game) = skat_app::LoggedGame::of(recording, unix_time()) {
            self.learning.forgotten = false;
            self.learning.log_game(game);
        }
    }

    /// Opens the entered game in the recording window for the review. Nothing
    /// is written to a file.
    pub fn entry_open_review(&mut self) -> Result<(), AdapterError> {
        let recording = self.entry_recording()?;
        self.log_entered(&recording);
        self.open_replay(recording)
    }

    /// Opens and validates a recording before replacing the current replay.
    pub fn open_recording(&mut self, path: &std::path::Path) -> Result<(), AdapterError> {
        let recording = GameRecording::open_local(path).map_err(AdapterError::Recording)?;
        self.open_replay(recording)
    }

    /// Opens the finished game just played as a recording, with the own
    /// decision before action `actions` selected (the link of the post-game
    /// review, #735). Nothing is written to a file.
    pub fn open_current_recording_at(&mut self, actions: usize) -> Result<(), AdapterError> {
        let recording = self
            .session
            .export_current_recording_privileged()
            .filter(|r| r.end != RecordingEnd::InProgress)
            .ok_or(AdapterError::NoRecording)?;
        self.open_replay(recording)?;
        let r = self.replaying()?;
        let index = r.coach.decisions().iter().position(|d| d.prefix == actions);
        r.coach.select(index);
        Ok(())
    }

    /// Opens game `game` (from 1) of the running series as a recording at the
    /// own decision before action `actions` (the links of the series summary,
    /// #745). Nothing is written to a file.
    pub fn open_series_recording_at(
        &mut self,
        game: usize,
        actions: usize,
    ) -> Result<(), AdapterError> {
        let recording = game
            .checked_sub(1)
            .and_then(|i| self.session.completed_recordings_privileged().get(i))
            .cloned()
            .ok_or(AdapterError::NoRecording)?;
        self.open_replay(recording)?;
        let r = self.replaying()?;
        let index = r.coach.decisions().iter().position(|d| d.prefix == actions);
        r.coach.select(index);
        Ok(())
    }

    /// The recurring mistakes of the series as JSON (#745).
    pub fn series_mistakes_json(&self) -> String {
        serde_json::to_string(&self.session.series_mistakes(&self.learning.history))
            .expect("plain data serialises")
    }

    /// The score sheet's series standing as JSON, `null` outside a fixed-length
    /// series (#796).
    pub fn series_standing_json(&self) -> String {
        serde_json::to_string(&self.session.series_standing()).expect("plain data serialises")
    }

    /// Starts the own-mistake drill narrowed to the pattern `filter_json`
    /// (#745); without matching stored moments it covers all of them.
    pub fn start_mistakes_for(&mut self, filter_json: &str) -> Result<(), AdapterError> {
        let filter: skat_app::MistakeFilter =
            serde_json::from_str(filter_json).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        let session = MistakeSession::start_for(&mut self.learning.history, Some(&filter))
            .map_err(AdapterError::Learning)?;
        self.save_focus()?;
        self.training = None;
        self.mistakes = Some(session);
        Ok(())
    }

    /// How many stored own moments are instances of the pattern.
    pub fn mistake_count_for(&self, filter_json: &str) -> usize {
        serde_json::from_str::<skat_app::MistakeFilter>(filter_json).map_or(0, |f| {
            MistakeSession::available_for(&self.learning.history, &f)
        })
    }

    fn open_replay(&mut self, recording: GameRecording) -> Result<(), AdapterError> {
        self.replay_stop();
        let coach = ReplayCoach::open(&recording, self.replay_budget)
            .map_err(|e| AdapterError::Recording(RecordingFileError::InvalidRecording(e)))?;
        let (sender, receiver) = channel();
        self.replaying = Some(Replaying {
            coach,
            sender,
            receiver,
            comment: None,
            review: None,
            review_started: None,
        });
        self.replay = Some(recording);
        Ok(())
    }

    /// Work budget of replay analyses opened from now on (tests).
    pub fn set_replay_budget(&mut self, budget: Budget) {
        self.replay_budget = budget;
    }

    fn replaying(&mut self) -> Result<&mut Replaying, AdapterError> {
        self.replaying.as_mut().ok_or(AdapterError::NoRecording)
    }

    /// The replay coach of the opened recording as plain data: the human's
    /// recorded decisions with their permitted tables, the selected comment
    /// and the review. Only a requested hindsight comment is computed with
    /// concealed cards, and it is labelled by its perspective.
    pub fn replay_coach_json(&self) -> Result<String, AdapterError> {
        let r = self.replaying.as_ref().ok_or(AdapterError::NoRecording)?;
        Ok(serde_json::json!({
            "coach": r.coach.view(),
            "busy": r.coach.computing() || r.coach.review_running(),
            "limits": {"total": REPLAY_REVIEW_TIME_LIMIT.as_secs(),
                "each": REPLAY_REVIEW_DECISION_LIMIT.as_secs()},
        })
        .to_string())
    }

    /// Selects a recorded decision (or none). Drops a running comment;
    /// a running review continues.
    pub fn replay_select(&mut self, index: Option<usize>) -> Result<(), AdapterError> {
        let r = self.replaying()?;
        r.stop_comment();
        r.coach.select(index);
        Ok(())
    }

    /// Switches between the historical and the hindsight perspective and
    /// requests the comment in it. `false` while the review runs.
    pub fn replay_perspective(&mut self, hindsight: bool) -> Result<bool, AdapterError> {
        let r = self.replaying.as_mut().ok_or(AdapterError::NoRecording)?;
        if r.coach.review_running() {
            return Ok(false);
        }
        r.stop_comment();
        r.coach.set_perspective(if hindsight {
            ReplayPerspective::Hindsight
        } else {
            ReplayPerspective::Historical
        });
        r.start_comment(&mut self.workers);
        Ok(r.coach.computing())
    }

    /// Requests the comment on the selected decision in the current
    /// perspective (also a retry). `false` if nothing was started.
    pub fn replay_request(&mut self) -> Result<bool, AdapterError> {
        let r = self.replaying.as_mut().ok_or(AdapterError::NoRecording)?;
        r.stop_comment();
        r.start_comment(&mut self.workers);
        Ok(r.coach.computing())
    }

    /// Opens the question the selected decision supports (#576). `false` if
    /// it supports none. Nothing is stored; no answer is shown yet.
    pub fn replay_question_open(&mut self) -> Result<bool, AdapterError> {
        Ok(self.replaying()?.coach.open_question())
    }

    /// Answers, helps, skips or closes the open replayed question; `action`
    /// is a JSON `LiveAbstichAction`. The answer is neither stored in the
    /// learning history nor counted. `false` if it does not apply.
    pub fn replay_question_respond(&mut self, action: &str) -> Result<bool, AdapterError> {
        let action =
            serde_json::from_str(action).map_err(|e| AdapterError::Invalid(e.to_string()))?;
        Ok(self.replaying()?.coach.respond_question(action))
    }

    /// Cancels the running comment.
    pub fn replay_cancel(&mut self) -> Result<(), AdapterError> {
        let r = self.replaying()?;
        r.stop_comment();
        r.coach.cancel();
        Ok(())
    }

    /// Starts or continues the recording review. `false` if unavailable or
    /// a single comment is being computed.
    pub fn replay_review(&mut self) -> Result<bool, AdapterError> {
        let r = self.replaying.as_mut().ok_or(AdapterError::NoRecording)?;
        if r.coach.computing() || !r.coach.request_review() {
            return Ok(false);
        }
        r.review_started = Some(Instant::now());
        r.start_review(&mut self.workers);
        self.record_replay_review();
        Ok(true)
    }

    /// Cancels the running review; analysed decisions are kept.
    pub fn replay_review_cancel(&mut self) -> Result<(), AdapterError> {
        self.replaying()?.stop_review();
        self.record_replay_review();
        Ok(())
    }

    fn record_replay_review(&mut self) {
        let record = self
            .replaying
            .as_mut()
            .and_then(|r| r.coach.take_review_record());
        if let Some(record) = record
            && self.learning.history.record_strategic(&record) == Ok(true)
            && let Some(path) = self.learning.target()
        {
            let _ = self.learning.history.save_local(path);
        }
        self.record_club_moments();
    }

    /// The moments of a finished review of an entered game go to the drill
    /// and the series summary (#794). They never enter app statistics.
    fn record_club_moments(&mut self) {
        let Some(club) = self.replaying.as_ref().and_then(|r| r.coach.club_record()) else {
            return;
        };
        let history = &mut self.learning.history;
        let mut changed = club
            .post_game
            .is_some_and(|record| history.record_post_game(&record) == Ok(true));
        for mistake in &club.mistakes {
            changed |= history.record_mistake(mistake) == Ok(true);
        }
        for moment in club.pre_moments {
            changed |= history.record_pre_moment(&moment) == Ok(true);
        }
        if changed && let Some(path) = self.learning.target() {
            let _ = self.learning.history.save_local(path);
        }
    }

    /// Stops all replay work (the window was closed); the opened recording
    /// and what was computed stay.
    pub fn replay_stop(&mut self) {
        if let Some(r) = &mut self.replaying {
            r.stop_comment();
            r.coach.cancel();
            r.stop_review();
        }
        self.record_replay_review();
    }

    /// Applies finished replay analyses. `true` if the coach view changed.
    pub fn replay_poll(&mut self) -> bool {
        let Some(r) = &mut self.replaying else {
            return false;
        };
        let mut changed = false;
        while let Ok(done) = r.receiver.try_recv() {
            changed = true;
            match done {
                ReplayDone::Comment(result) => {
                    if r.coach.finish(result).is_ok() {
                        r.comment = None;
                    }
                }
                ReplayDone::Review(result) => {
                    if r.coach.finish_review(result).is_ok() {
                        r.review = None;
                        if r.review_started
                            .is_some_and(|t| t.elapsed() >= REPLAY_REVIEW_TIME_LIMIT)
                        {
                            r.coach.review_time_limit();
                        } else {
                            r.start_review(&mut self.workers);
                        }
                    }
                }
            }
        }
        self.record_replay_review();
        changed
    }

    /// Historical view of the human at an action boundary; no concealed deal crosses the wire.
    pub fn replay_json(&self, index: usize) -> Result<String, AdapterError> {
        let recording = self.replay.as_ref().ok_or(AdapterError::NoRecording)?;
        let position = recording
            .reconstruct_privileged(index)
            .map_err(|e| AdapterError::Recording(RecordingFileError::InvalidRecording(e)))?;
        let view = &position.state.seats[PlayerId::HUMAN.seat(recording.context.dealer).index()];
        Ok(
            serde_json::json!({"index": index, "total": recording.actions.len(), "view": view,
            "practicable": recording.entered.is_none_or(|e| e.complete),
            "hand": view.hand.iter().collect::<Vec<_>>()})
            .to_string(),
        )
    }

    /// Starts computing the pending opponent move on a worker thread.
    /// Returns `false` if no opponent is to move or work is already running.
    pub fn start_opponent(&mut self) -> bool {
        if self.in_flight {
            return false;
        }
        if self.offer.is_some() {
            return false;
        }
        let Some(job) = self.session.opponent_job() else {
            return false;
        };
        let (generation, cancel, sender) =
            (self.generation, self.cancel.clone(), self.sender.clone());
        self.in_flight = true;
        self.workers.spawn(move || {
            let mv = job.run(Some(&cancel));
            // The receiver is gone after a restart or drop: nothing to do.
            let _ = sender.send(Computed { generation, mv });
        });
        true
    }

    /// Applies a finished opponent move, if any. Stale results are dropped.
    /// Returns the events as JSON, or `None` if nothing was applied.
    pub fn poll_opponent(&mut self) -> Result<Option<String>, AdapterError> {
        let Ok(done) = self.receiver.try_recv() else {
            return Ok(None);
        };
        self.in_flight = false;
        if done.generation != self.generation {
            return Ok(None);
        }
        match self.session.finish_opponent(done.mv) {
            Ok(events) => {
                self.record_learning(&events);
                self.record_post_game();
                self.save_series();
                Ok(Some(
                    serde_json::to_string(&events).expect("plain data serialises"),
                ))
            }
            Err(AppError::StaleOpponentMove | AppError::NoOpponentToMove) => Ok(None),
            Err(e) => Err(AdapterError::App(e)),
        }
    }

    /// Starts the coach analysis due for the human's current decision on a
    /// worker thread (permitted view only, D-23). Review analyses of past
    /// moves are not run. Returns `false` if none is due or one is running.
    pub fn start_coach(&mut self) -> bool {
        if self.coach_in_flight {
            return false;
        }
        let Some(job) = self.session.coach_job().filter(|j| !j.is_review()) else {
            return false;
        };
        self.coach_in_flight = true;
        self.spawn_coach(job, false);
        true
    }

    /// Starts the oldest analysis of an already played own decision (it backs
    /// the note and the debriefing) in its own slot, so it never delays the
    /// analysis of the current decision. Returns `false` if none is due or
    /// one is running.
    pub fn start_review(&mut self) -> bool {
        if self.review_in_flight {
            return false;
        }
        let Some(job) = self
            .session
            .coach_review_job()
            .or_else(|| self.session.coach_pre_play_job())
        else {
            return false;
        };
        self.review_in_flight = true;
        self.spawn_coach(job, true);
        true
    }

    fn spawn_coach(&mut self, job: skat_app::CoachJob, review: bool) {
        let (generation, cancel, sender) = (
            self.generation,
            self.cancel.clone(),
            self.coach_sender.clone(),
        );
        self.workers.spawn(move || {
            let result = job.run(Some(&cancel));
            let _ = sender.send(CoachDone {
                generation,
                review,
                result,
            });
        });
    }

    /// Applies a finished coach analysis, if any; the action a warning held
    /// back is then played or held with its warning. Stale results are
    /// dropped. Returns the events as JSON, or `None` if nothing was applied.
    pub fn poll_coach(&mut self) -> Result<Option<String>, AdapterError> {
        let Ok(done) = self.coach_receiver.try_recv() else {
            return Ok(None);
        };
        if done.generation != self.generation {
            return Ok(None);
        }
        if done.review {
            self.review_in_flight = false;
        } else {
            self.coach_in_flight = false;
        }
        match self.session.finish_coach(done.result) {
            Ok(events) => {
                self.record_learning(&events);
                self.record_post_game();
                if done.review {
                    self.record_mistakes();
                } else {
                    self.save_series();
                }
                Ok(Some(
                    serde_json::to_string(&events).expect("plain data serialises"),
                ))
            }
            Err(AppError::StaleCoachResult) => Ok(None),
            Err(e) => Err(AdapterError::App(e)),
        }
    }

    /// Stores the labelled moments of the finished game's post-game review
    /// once (#735); the same game never adds a second entry.
    fn record_post_game(&mut self) {
        if self.learning.forgotten {
            return;
        }
        if let Some(record) = self.session.post_game_record()
            && !self.learning.evenings.is_deleted(record.recording)
            && self.learning.history.record_post_game(&record) == Ok(true)
        {
            let _ = self.save_focus();
        }
    }

    /// Starts the bidding-advice analysis the player asked for (#731) on a
    /// worker thread (permitted view only). Returns `false` if none is due or
    /// one is running.
    pub fn start_bidding_advice(&mut self) -> bool {
        if self.bidding_in_flight {
            return false;
        }
        let Some(job) = self.session.bidding_advice_job() else {
            return false;
        };
        self.bidding_in_flight = true;
        let (generation, cancel, sender) = (
            self.generation,
            self.cancel.clone(),
            self.bidding_sender.clone(),
        );
        self.workers.spawn(move || {
            let result = job.run(Some(&cancel));
            let _ = sender.send(BiddingDone { generation, result });
        });
        true
    }

    /// Applies a finished bidding-advice analysis; stale results are dropped.
    /// Returns `true` if the view changed.
    pub fn poll_bidding_advice(&mut self) -> Result<bool, AdapterError> {
        let Ok(done) = self.bidding_receiver.try_recv() else {
            return Ok(false);
        };
        if done.generation != self.generation {
            return Ok(false);
        }
        self.bidding_in_flight = false;
        match self.session.finish_bidding_advice(done.result) {
            Ok(_) => Ok(true),
            Err(AppError::StaleCoachResult) => Ok(false),
            Err(e) => Err(AdapterError::App(e)),
        }
    }

    /// Analysis threads that are still computing, cancelled ones included.
    pub fn workers_running(&self) -> usize {
        self.workers.running()
    }

    /// `true` while a coach analysis has not been collected.
    pub fn coach_busy(&self) -> bool {
        self.coach_in_flight || self.review_in_flight
    }

    /// `true` while an opponent computation has not been collected.
    pub fn busy(&self) -> bool {
        self.in_flight
    }
}

#[cfg(test)]
mod replay_race_tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    fn adapter() -> Adapter {
        let recording: GameRecording = serde_json::from_str(include_str!(
            "../../skat-app/tests/fixtures/recordings/herz.json"
        ))
        .unwrap();
        let mut adapter =
            Adapter::new(&serde_json::to_string(&SessionConfig::default()).unwrap()).unwrap();
        let (sender, receiver) = channel();
        adapter.replaying = Some(Replaying {
            coach: ReplayCoach::open(
                &recording,
                Budget {
                    samples: 2,
                    nodes_per_task: 200_000,
                },
            )
            .unwrap(),
            sender,
            receiver,
            comment: None,
            review: None,
            review_started: None,
        });
        adapter
    }

    #[test]
    fn learned_debrief_switch_reports_the_active_state_and_can_be_reset() {
        let mut adapter = adapter();
        assert!(!adapter.session.debrief_model_enabled());
        assert_eq!(
            adapter.set_learned_debrief(true),
            adapter.session.debrief_model_enabled()
        );
        assert!(!adapter.set_learned_debrief(false));
    }

    #[test]
    fn stale_comment_does_not_clear_new_cancellation_handle() {
        let mut adapter = adapter();
        let r = adapter.replaying.as_mut().unwrap();
        r.coach.select(Some(0));
        let old = r.coach.request().unwrap();
        let cancelled = Cancel::new();
        cancelled.cancel();
        let old_result = old.run(Some(&cancelled));
        r.coach.cancel();
        r.coach.select(Some(1));
        let _new_job = r.coach.request().unwrap();
        let current = Cancel::new();
        r.comment = Some(current.clone());
        r.sender.send(ReplayDone::Comment(old_result)).unwrap();
        adapter.replay_poll();
        adapter.replay_cancel().unwrap();
        assert!(current.is_cancelled());
    }

    #[test]
    fn stale_review_does_not_clear_new_cancellation_handle_on_close() {
        let mut adapter = adapter();
        let r = adapter.replaying.as_mut().unwrap();
        assert!(r.coach.request_review());
        let old = r.coach.review_job().unwrap();
        let cancelled = Cancel::new();
        cancelled.cancel();
        let old_result = old.run(Some(&cancelled));
        r.coach.cancel_review();
        assert!(r.coach.request_review());
        let _new_job = r.coach.review_job().unwrap();
        let current = Cancel::new();
        r.review = Some(current.clone());
        r.sender.send(ReplayDone::Review(old_result)).unwrap();
        adapter.replay_poll();
        adapter.replay_stop();
        assert!(current.is_cancelled());
    }

    #[test]
    fn dropping_adapter_cancels_replay_workers() {
        let mut adapter = adapter();
        let current = Cancel::new();
        adapter.replaying.as_mut().unwrap().comment = Some(current.clone());
        drop(adapter);
        assert!(current.is_cancelled());
    }

    #[test]
    fn dropping_adapter_waits_for_cancelled_workers() {
        let mut adapter = adapter();
        let finished = Arc::new(AtomicBool::new(false));
        let (cancel, seen) = (adapter.cancel.clone(), finished.clone());
        adapter.workers.spawn(move || {
            while !cancel.is_cancelled() {
                thread::yield_now();
            }
            // Still busy after noticing the cancellation, like a real job.
            thread::sleep(Duration::from_millis(100));
            seen.store(true, Ordering::Release);
        });
        drop(adapter);
        assert!(finished.load(Ordering::Acquire));
    }
}
