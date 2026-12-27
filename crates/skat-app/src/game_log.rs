// SPDX-License-Identifier: EUPL-1.2

//! The game log (#867): one entry per finished game, and the progress read
//! from it. It is a local, versioned and bounded file beside the learning
//! history; nothing is analysed here, the mistakes are those of the post-game
//! review (#735). Practice, God Mode and the open display are not logged;
//! games entered from a real table are counted apart.

use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};
use skat_core::Contract;

use crate::learning_io::{read_bounded, write_atomic};
use crate::post_game::{DETECTOR_GAP, MomentRole};
use crate::recording::{GameRecording, RecordingEnd};
use crate::series_summary::MistakeFilter;
use crate::session::PlayerId;
use crate::strategic::recording_fingerprint;
use crate::training::{CardTheme, MistakeSession, PreTheme, pre_theme_of_detector};
use crate::{LearningFileError, LearningHistory};

/// Version of the game log file.
pub const GAME_LOG_FORMAT: u32 = 1;
/// Version of the detectors behind the logged mistakes. Raise it when a
/// detector, its threshold or what counts as a judged decision changes:
/// mistakes are only compared within one version.
pub const DETECTOR_VERSION: u32 = 1;
/// Most games kept; the oldest is dropped first.
pub const MAX_LOGGED_GAMES: usize = 5_000;
/// Maximum file size.
pub const MAX_GAME_LOG_BYTES: usize = 8 * 1024 * 1024;
/// Games in each of the two compared windows.
pub const COMPARISON_GAMES: usize = 20;
/// Detector id of a clear Kontra or Re mistake.
pub const DETECTOR_KONTRA: &str = "kontra-gap";
/// Fewest instances of a mistake that is called a habit.
const MIN_REPEATS: u32 = 2;

/// One clear mistake of a logged game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedMistake {
    /// Detector id (the theme of the mistake).
    pub detector: String,
    /// Declarer or defender; none before the game was played.
    pub role: Option<MomentRole>,
    /// Sampled cost in tenths of a point.
    pub cost_tenths: u32,
}

/// The finished post-game review of a logged game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedReview {
    /// [`DETECTOR_VERSION`] of the build that reviewed it.
    pub detector_version: u32,
    /// Own decisions compared with enough evidence to judge them.
    pub judged: u32,
    /// Every clear mistake.
    pub mistakes: Vec<LoggedMistake>,
}

/// One finished game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedGame {
    /// Fingerprint of the game's recording; a game is logged once.
    pub recording: u64,
    /// When it finished (Unix seconds).
    pub date: u64,
    /// Seed of its series.
    pub series: u64,
    /// Entered from a real table.
    pub entered: bool,
    /// The learner's role; none for a thrown-in deal.
    pub role: Option<MomentRole>,
    /// The played contract; none for a thrown-in deal.
    pub contract: Option<Contract>,
    /// Whether the learner's side won; none for a thrown-in deal.
    pub won: Option<bool>,
    /// The learner's Seeger-Fabian points of the game.
    pub points: i32,
    /// The post-game review; none while or if it was never completed.
    pub review: Option<LoggedReview>,
}

impl LoggedGame {
    /// The entry of a finished game. `None` for an unfinished one and for a
    /// table that showed every card (God Mode, open display).
    pub fn of(recording: &GameRecording, date: u64) -> Option<LoggedGame> {
        if recording.context.session.shows_all_cards() {
            return None;
        }
        let human = PlayerId::HUMAN.seat(recording.context.dealer);
        let (role, contract, won, points) = match recording.end {
            RecordingEnd::InProgress => return None,
            RecordingEnd::Eingepasst => (None, None, None, 0),
            RecordingEnd::Finished(result) => {
                let declarer = result.outcome.declarer == human;
                (
                    Some(if declarer {
                        MomentRole::Declarer
                    } else {
                        MomentRole::Defender
                    }),
                    Some(result.outcome.contract),
                    Some(result.won == declarer),
                    result.seeger_fabian()[human.index()],
                )
            }
        };
        Some(LoggedGame {
            recording: recording_fingerprint(recording),
            date,
            series: recording.context.session.seed,
            entered: recording.entered.is_some(),
            role,
            contract,
            won,
            points,
            review: None,
        })
    }
}

/// The logged games in the order they finished.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLog {
    format: u32,
    games: Vec<LoggedGame>,
}

impl Default for GameLog {
    fn default() -> GameLog {
        GameLog {
            format: GAME_LOG_FORMAT,
            games: Vec::new(),
        }
    }
}

impl GameLog {
    /// The games, oldest first.
    pub fn games(&self) -> &[LoggedGame] {
        &self.games
    }

    /// Adds `game`, or adds its review to the already logged entry of the same
    /// recording. Returns whether anything changed.
    pub fn record(&mut self, game: LoggedGame) -> bool {
        if let Some(old) = self
            .games
            .iter_mut()
            .rev()
            .find(|g| g.recording == game.recording)
        {
            if game.review.is_none() || game.review == old.review {
                return false;
            }
            old.review = game.review;
            return true;
        }
        self.games.push(game);
        if self.games.len() > MAX_LOGGED_GAMES {
            self.games.remove(0);
        }
        true
    }

    /// Removes the games of deleted evenings (#869). Returns whether anything
    /// changed.
    pub fn remove(&mut self, recordings: &[u64]) -> bool {
        let before = self.games.len();
        self.games.retain(|g| !recordings.contains(&g.recording));
        self.games.len() != before
    }

    /// Opens the log at `path`; [`LearningFileError::Missing`] if there is
    /// none yet.
    pub fn open_local(path: impl AsRef<Path>) -> Result<GameLog, LearningFileError> {
        let bytes = read_bounded(path.as_ref(), MAX_GAME_LOG_BYTES)?;
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| LearningFileError::InvalidJson)?;
        if value.get("format").and_then(serde_json::Value::as_u64) != Some(GAME_LOG_FORMAT.into()) {
            return Err(LearningFileError::UnsupportedFormat);
        }
        let log: GameLog =
            serde_json::from_value(value).map_err(|_| LearningFileError::InvalidJson)?;
        if log.games.len() > MAX_LOGGED_GAMES {
            return Err(LearningFileError::TooLarge);
        }
        Ok(log)
    }

    /// Replaces the file at `path` with this log.
    pub fn save_local(&self, path: impl AsRef<Path>) -> Result<(), LearningFileError> {
        let bytes = serde_json::to_vec(self).map_err(|_| LearningFileError::InvalidJson)?;
        if bytes.len() > MAX_GAME_LOG_BYTES {
            return Err(LearningFileError::TooLarge);
        }
        write_atomic(path.as_ref(), &bytes)
    }

    /// Deletes the file at `path`; a missing one is fine.
    pub fn delete_local(path: impl AsRef<Path>) -> Result<(), LearningFileError> {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(LearningFileError::Io),
            _ => Ok(()),
        }
    }
}

/// The drill that practises a mistake.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Drill {
    /// A card-play theme drill (theme id).
    Theme(String),
    /// A pre-play theme drill (theme id).
    PreTheme(String),
    /// The own stored moments of this mistake.
    Own(MistakeFilter),
}

/// What the page opens with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Headline {
    /// No finished game yet.
    Empty,
    /// None of the last games has a post-game review.
    Unjudged,
    /// No clear mistake happened twice in the last reviewed games.
    NoRepeat {
        /// Reviewed games looked at.
        games: u32,
    },
    /// The repeated mistake that cost the most.
    Costliest {
        /// Detector id.
        detector: String,
        /// The learner's role.
        role: Option<MomentRole>,
        /// Instances.
        count: u32,
        /// Reviewed games looked at.
        games: u32,
        /// How to practise it, if there is a drill.
        drill: Option<Drill>,
    },
}

/// Results over a number of games, in whole numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Results {
    /// Games, thrown-in deals included.
    pub games: u32,
    /// Games as declarer.
    pub declared: u32,
    /// Of these won.
    pub declared_won: u32,
    /// Games as defender.
    pub defended: u32,
    /// Of these won.
    pub defended_won: u32,
    /// Seeger-Fabian points per game, rounded.
    pub points_per_game: i32,
}

impl Results {
    fn of<'a>(games: impl Iterator<Item = &'a LoggedGame>) -> Results {
        let mut r = Results::default();
        let mut points = 0i64;
        for g in games {
            r.games += 1;
            points += i64::from(g.points);
            let won = u32::from(g.won == Some(true));
            match g.role {
                Some(MomentRole::Declarer) => {
                    r.declared += 1;
                    r.declared_won += won;
                }
                Some(MomentRole::Defender) => {
                    r.defended += 1;
                    r.defended_won += won;
                }
                None => {}
            }
        }
        if r.games > 0 {
            r.points_per_game = (points as f64 / f64::from(r.games)).round() as i32;
        }
        r
    }
}

/// A difference large enough to be called one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trend {
    /// Clearly better than before.
    Better,
    /// Clearly worse than before.
    Worse,
    /// No clear difference.
    Same,
}

/// One kind of mistake in both windows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeProgress {
    /// Detector id.
    pub detector: String,
    /// The learner's role.
    pub role: Option<MomentRole>,
    /// Instances in the last games.
    pub now: u32,
    /// Instances in the games before; none without a comparison.
    pub before: Option<u32>,
    /// None without a comparison.
    pub trend: Option<Trend>,
}

/// Everything "Mein Skat" shows about real games.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// The opening sentence.
    pub headline: Headline,
    /// The last [`COMPARISON_GAMES`] app games (or all, if fewer).
    pub now: Results,
    /// The games before them; only with two full windows.
    pub before: Option<Results>,
    /// Declarer win share against before.
    pub declarer_trend: Option<Trend>,
    /// Defender win share against before.
    pub defender_trend: Option<Trend>,
    /// Points per game against before.
    pub points_trend: Option<Trend>,
    /// Mistakes per kind, most frequent first.
    pub themes: Vec<ThemeProgress>,
    /// All entered club games; none without one.
    pub club: Option<Results>,
}

/// Fewest games in a role, in each window, before its win share is compared.
const MIN_ROLE_GAMES: u32 = 5;
/// Smallest change of a win share that counts, in percent.
const CLEAR_SHARE: i64 = 30;
/// Smallest change of the points per game that counts.
const CLEAR_POINTS: i32 = 20;
/// Smallest difference from the expected number of mistakes that counts.
const CLEAR_MISTAKES: f64 = 3.0;

fn share_trend(won: u32, of: u32, won_before: u32, of_before: u32) -> Trend {
    if of < MIN_ROLE_GAMES || of_before < MIN_ROLE_GAMES {
        return Trend::Same;
    }
    // Difference of the shares in percent, compared without rounding.
    let diff =
        100 * (i64::from(won) * i64::from(of_before) - i64::from(won_before) * i64::from(of));
    let limit = CLEAR_SHARE * i64::from(of) * i64::from(of_before);
    if diff >= limit {
        Trend::Better
    } else if diff <= -limit {
        Trend::Worse
    } else {
        Trend::Same
    }
}

fn points_trend(now: i32, before: i32) -> Trend {
    match now.saturating_sub(before) {
        d if d >= CLEAR_POINTS => Trend::Better,
        d if d <= -CLEAR_POINTS => Trend::Worse,
        _ => Trend::Same,
    }
}

/// Mistakes per judged decision: clear only if the count differs from the one
/// expected at the earlier rate by [`CLEAR_MISTAKES`] and by half.
fn mistake_trend(now: u32, judged: u32, before: u32, judged_before: u32) -> Option<Trend> {
    if judged == 0 || judged_before == 0 {
        return None;
    }
    let expected = f64::from(before) * f64::from(judged) / f64::from(judged_before);
    let now = f64::from(now);
    Some(
        if expected - now >= CLEAR_MISTAKES && now <= expected / 2.0 {
            Trend::Better
        } else if now - expected >= CLEAR_MISTAKES && now >= expected * 2.0 {
            Trend::Worse
        } else {
            Trend::Same
        },
    )
}

/// The reviews of `games` made with the current detectors.
fn reviews<'a>(games: &'a [&LoggedGame]) -> impl Iterator<Item = &'a LoggedReview> {
    games
        .iter()
        .filter_map(|g| g.review.as_ref())
        .filter(|r| r.detector_version == DETECTOR_VERSION)
}

/// Instances and total cost per detector and role.
type Tally = Vec<(String, Option<MomentRole>, u32, u64)>;

fn tally(games: &[&LoggedGame]) -> Tally {
    let mut tally = Tally::new();
    for m in reviews(games).flat_map(|r| &r.mistakes) {
        match tally
            .iter_mut()
            .find(|t| t.0 == m.detector && t.1 == m.role)
        {
            Some(t) => {
                t.2 += 1;
                t.3 += u64::from(m.cost_tenths);
            }
            None => tally.push((m.detector.clone(), m.role, 1, u64::from(m.cost_tenths))),
        }
    }
    tally
}

fn drill(detector: &str, role: Option<MomentRole>, history: &LearningHistory) -> Option<Drill> {
    if let Some(theme) = CardTheme::ALL
        .into_iter()
        .find(|t| t.detectors().contains(&detector))
    {
        return Some(Drill::Theme(theme.id().to_owned()));
    }
    let pre = pre_theme_of_detector(detector).or(match detector {
        "bidding-gap" => Some(PreTheme::BidLimit),
        DETECTOR_KONTRA => Some(PreTheme::Kontra),
        _ => None,
    });
    if let Some(theme) = pre {
        return Some(Drill::PreTheme(theme.id().to_owned()));
    }
    let filter = MistakeFilter {
        detector: detector.to_owned(),
        role,
    };
    (MistakeSession::available_for(history, &filter) > 0).then_some(Drill::Own(filter))
}

impl Progress {
    /// Reads the progress from `log`; `history` says which own positions a
    /// drill can use.
    pub fn of(log: &GameLog, history: &LearningHistory) -> Progress {
        let app: Vec<&LoggedGame> = log.games.iter().filter(|g| !g.entered).collect();
        let split = app.len().saturating_sub(COMPARISON_GAMES);
        let (earlier, latest) = app.split_at(split);
        let compare = earlier.len() >= COMPARISON_GAMES;
        let earlier = if compare {
            &earlier[earlier.len() - COMPARISON_GAMES..]
        } else {
            &[]
        };
        let now = Results::of(latest.iter().copied());
        let before = compare.then(|| Results::of(earlier.iter().copied()));

        let current = tally(latest);
        let previous = tally(earlier);
        let judged: u32 = reviews(latest).map(|r| r.judged).sum();
        let judged_before: u32 = reviews(earlier).map(|r| r.judged).sum();
        let count = |t: &Tally, d: &str, role| {
            t.iter()
                .find(|x| x.0 == d && x.1 == role)
                .map_or(0, |x| x.2)
        };
        let mut themes: Vec<ThemeProgress> = current
            .iter()
            .chain(previous.iter().filter(|p| count(&current, &p.0, p.1) == 0))
            .map(|(detector, role, ..)| {
                let n = count(&current, detector, *role);
                let b = count(&previous, detector, *role);
                let trend = compare
                    .then(|| mistake_trend(n, judged, b, judged_before))
                    .flatten();
                ThemeProgress {
                    detector: detector.clone(),
                    role: *role,
                    now: n,
                    before: trend.map(|_| b),
                    trend,
                }
            })
            .collect();
        themes.sort_by(|a, b| {
            (b.now, b.before)
                .cmp(&(a.now, a.before))
                .then_with(|| a.detector.cmp(&b.detector))
                .then_with(|| a.role.cmp(&b.role))
        });

        let reviewed = reviews(latest).count() as u32;
        let mut repeated: Vec<_> = current.iter().filter(|t| t.2 >= MIN_REPEATS).collect();
        // A named pattern before "a better card", then what cost the most.
        repeated.sort_by(|a, b| {
            (a.0 == DETECTOR_GAP)
                .cmp(&(b.0 == DETECTOR_GAP))
                .then_with(|| b.3.cmp(&a.3))
                .then_with(|| b.2.cmp(&a.2))
                .then_with(|| a.0.cmp(&b.0))
                .then_with(|| a.1.cmp(&b.1))
        });
        let drilled = repeated
            .iter()
            .find_map(|t| drill(&t.0, t.1, history).map(|d| (*t, Some(d))))
            .or_else(|| repeated.first().map(|t| (*t, None)));
        let headline = match drilled {
            _ if app.is_empty() => Headline::Empty,
            _ if reviewed == 0 => Headline::Unjudged,
            None => Headline::NoRepeat { games: reviewed },
            Some(((detector, role, n, _), drill)) => Headline::Costliest {
                detector: detector.clone(),
                role: *role,
                count: *n,
                games: reviewed,
                drill,
            },
        };

        let trends = before.map(|b| {
            (
                share_trend(now.declared_won, now.declared, b.declared_won, b.declared),
                share_trend(now.defended_won, now.defended, b.defended_won, b.defended),
                points_trend(now.points_per_game, b.points_per_game),
            )
        });
        let club = Results::of(log.games.iter().filter(|g| g.entered));
        Progress {
            headline,
            now,
            before,
            declarer_trend: trends.map(|t| t.0),
            defender_trend: trends.map(|t| t.1),
            points_trend: trends.map(|t| t.2),
            themes,
            club: (club.games > 0).then_some(club),
        }
    }
}

#[cfg(test)]
#[path = "game_log_tests.rs"]
mod tests;
