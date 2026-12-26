// SPDX-License-Identifier: EUPL-1.2

//! The running series survives closing the app (#868, D-86).
//!
//! The file holds the recordings (D-65) of the finished games and of the game
//! in progress. Resuming replays their actions through a new [`Session`], so
//! the score sheet, the dealer, the deals and the opponents' seeds come out as
//! in the uninterrupted series. A file that does not replay exactly (damaged,
//! another version, another model) is refused as a whole.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::thread::{self, JoinHandle};

use serde::{Deserialize, Serialize};

use crate::recording::GameRecording;
use crate::session::{AppError, Command, PlayerId, Session};

/// File name of the running series beside the learning history.
pub const SERIES_FILE: &str = "running-series.json";

/// Schema of the running-series file.
const SERIES_FORMAT: u16 = 1;
/// Read bound; a long free series stays far below it.
const MAX_SERIES_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedSeries {
    format: u16,
    /// Package version of the writer; another version is not resumed.
    version: String,
    /// Finished games in order, then the game in progress.
    games: Vec<GameRecording>,
}

/// Why a stored series cannot be resumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unreadable;

/// What [`SeriesStore::open`] found.
#[derive(Debug)]
pub enum Stored {
    /// No running series.
    Nothing,
    /// A series at the stored decision, ready to continue.
    Series(Box<Session>),
    /// A file that cannot be resumed; it was moved aside.
    Unreadable,
}

/// What a session means for the file.
enum Snapshot {
    /// Practice, or nothing has happened yet: the file is left as it is.
    Keep,
    /// The series is over or is not one to store.
    Remove,
    Write(SavedSeries),
}

impl Session {
    fn snapshot(&self) -> Snapshot {
        if self.is_practice() {
            return Snapshot::Keep;
        }
        // God Mode shows and uses every card: it is not stored (#868).
        if self.series_result().is_some() || self.config().opponents.god_mode() {
            return Snapshot::Remove;
        }
        let mut games = self.completed_recordings_privileged().to_vec();
        if self.game.current_seat().is_some() {
            let Some(current) = self.export_current_recording_privileged() else {
                return Snapshot::Keep;
            };
            if games.is_empty() && current.actions.is_empty() {
                return Snapshot::Keep;
            }
            games.push(current);
        }
        if games.is_empty() {
            return Snapshot::Keep;
        }
        Snapshot::Write(SavedSeries {
            format: SERIES_FORMAT,
            version: env!("CARGO_PKG_VERSION").into(),
            games,
        })
    }

    /// Rebuilds a series from its stored games.
    fn resume(saved: &SavedSeries) -> Result<Session, Unreadable> {
        if saved.format != SERIES_FORMAT || saved.version != env!("CARGO_PKG_VERSION") {
            return Err(Unreadable);
        }
        let first = saved.games.first().ok_or(Unreadable)?;
        let config = first.context.session;
        if config.opponents.god_mode() {
            return Err(Unreadable);
        }
        let mut session = Session::try_new(config).map_err(|_| Unreadable)?;
        for (index, game) in saved.games.iter().enumerate() {
            if index > 0 {
                session.execute(Command::NextGame).map_err(|_| Unreadable)?;
            }
            session.replay(game).map_err(|_| Unreadable)?;
        }
        if session.series_result().is_some() {
            return Err(Unreadable);
        }
        Ok(session)
    }

    /// Applies the stored actions of the game just dealt. Own actions are
    /// taken as played, so the notes and the debriefing cover them again.
    fn replay(&mut self, stored: &GameRecording) -> Result<(), Option<AppError>> {
        let dealt = self.export_current_recording_privileged().ok_or(None)?;
        if (dealt.format, &dealt.engine, &dealt.context)
            != (stored.format, &stored.engine, &stored.context)
            || (dealt.seed, dealt.rules, dealt.deal) != (stored.seed, stored.rules, stored.deal)
        {
            return Err(None);
        }
        for &action in &stored.actions {
            let seat = self.game.current_seat().ok_or(None)?;
            if PlayerId::on_seat(seat, self.dealer) == PlayerId::HUMAN {
                let key = self.human_decision().ok_or(None)?;
                self.play_own(key, action)?;
            } else {
                self.apply(action)?;
            }
        }
        if self.export_current_recording_privileged().as_ref() != Some(stored) {
            return Err(None);
        }
        Ok(())
    }
}

enum Pending {
    Save(Box<SavedSeries>),
    Remove,
}

/// The file of the running series. Writing happens on its own thread, so a
/// move never waits for the disk; dropping the store finishes pending writes.
#[derive(Debug)]
pub struct SeriesStore {
    path: PathBuf,
    sender: Option<Sender<Pending>>,
    writer: Option<JoinHandle<()>>,
    /// Position of the last snapshot; unchanged positions are not rewritten.
    stored: Option<(u32, usize, bool)>,
}

impl SeriesStore {
    /// The store at `path` and what it holds.
    pub fn open(path: impl Into<PathBuf>) -> (SeriesStore, Stored) {
        let path = path.into();
        let stored = match read(&path) {
            Ok(None) => Stored::Nothing,
            Ok(Some(saved)) => match Session::resume(&saved) {
                Ok(session) => Stored::Series(Box::new(session)),
                Err(Unreadable) => Stored::Unreadable,
            },
            Err(Unreadable) => Stored::Unreadable,
        };
        if matches!(stored, Stored::Unreadable) {
            // Kept for inspection; a failure only means the notice comes again.
            let _ = std::fs::rename(&path, sibling(&path, ".unreadable"));
        }
        let (sender, receiver) = channel::<Pending>();
        let target = path.clone();
        let writer = thread::spawn(move || {
            while let Ok(mut next) = receiver.recv() {
                // Only the newest state matters.
                while let Ok(newer) = receiver.try_recv() {
                    next = newer;
                }
                // A failed write keeps the previous file; the next one retries.
                let _ = match next {
                    Pending::Save(saved) => write(&target, &saved),
                    Pending::Remove => std::fs::remove_file(&target),
                };
            }
        });
        (
            SeriesStore {
                path,
                sender: Some(sender),
                writer: Some(writer),
                stored: None,
            },
            stored,
        )
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Stores the state of `session` if it changed; returns at once.
    pub fn save(&mut self, session: &Session) {
        let position = session.position();
        if self.stored == Some(position) {
            return;
        }
        let message = match session.snapshot() {
            Snapshot::Keep => return,
            Snapshot::Remove => Pending::Remove,
            Snapshot::Write(saved) => Pending::Save(Box::new(saved)),
        };
        self.stored = Some(position);
        self.send(message);
    }

    /// Forgets the stored series: it was finished or abandoned.
    pub fn remove(&mut self) {
        self.stored = None;
        self.send(Pending::Remove);
    }

    fn send(&self, message: Pending) {
        if let Some(sender) = &self.sender {
            // The writer only ends when the sender is dropped.
            let _ = sender.send(message);
        }
    }
}

impl Drop for SeriesStore {
    fn drop(&mut self) {
        self.sender = None;
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn read(path: &Path) -> Result<Option<SavedSeries>, Unreadable> {
    match std::fs::metadata(path) {
        Ok(data) if data.is_file() => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        _ => return Err(Unreadable),
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_SERIES_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| Unreadable)?;
    if bytes.len() as u64 > MAX_SERIES_BYTES {
        return Err(Unreadable);
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| Unreadable)
}

/// Writes beside the file and renames over it, so a reader always finds a
/// whole series.
fn write(path: &Path, saved: &SavedSeries) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(saved)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = sibling(path, ".tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temporary, path)
}
