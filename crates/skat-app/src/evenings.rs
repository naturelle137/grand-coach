// SPDX-License-Identifier: EUPL-1.2

//! The learner's evenings (#869): per series its score sheet and the
//! recordings of its finished games, and the entered club games apart. A
//! local, versioned and bounded file beside the game log. Recordings are
//! privileged (D-65); nothing here reaches a live analysis.
//!
//! A series is recognised by the recordings of its games, never by its seed:
//! the learner may keep one seed for many evenings.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::LearningFileError;
use crate::game_log::LoggedGame;
use crate::learning_io::{read_bounded, write_atomic};
use crate::recording::GameRecording;
use crate::series::ScoreSheet;
use crate::strategic::recording_fingerprint;

/// Version of the evenings file.
pub const EVENINGS_FORMAT: u32 = 1;
/// Most games whose recording is kept; the oldest recordings are dropped
/// first, their score-sheet line stays.
pub const MAX_KEPT_RECORDINGS: usize = 2_000;
/// Maximum file size.
pub const MAX_EVENINGS_BYTES: usize = 16 * 1024 * 1024;
/// Deleted games remembered, so that a running series does not bring them
/// back.
const MAX_DELETED: usize = 2_000;

/// One game of an evening, at the index of its score-sheet line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EveningGame {
    /// Fingerprint of the recording.
    pub fingerprint: u64,
    /// The recording, until the size limit or a deletion removed it.
    pub recording: Option<GameRecording>,
}

/// One series.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evening {
    /// Stable within this file.
    pub id: u64,
    /// When the first stored game finished (Unix seconds).
    pub date: u64,
    /// When the latest game finished; the list is ordered by it.
    pub updated: u64,
    /// Seed of the series: the figures at the table.
    pub seed: u64,
    /// The score sheet as it stands after the last finished game.
    pub sheet: ScoreSheet,
    /// The games of the sheet, in order.
    pub games: Vec<EveningGame>,
}

/// One game entered from a real table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubGame {
    /// Stable within this file; shares the numbering of the evenings.
    pub id: u64,
    /// The result as the game log counts it.
    pub game: LoggedGame,
    /// The recording, until the size limit removed it.
    pub recording: Option<GameRecording>,
}

/// Everything kept of the learner's evenings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evenings {
    format: u32,
    next_id: u64,
    evenings: Vec<Evening>,
    club: Vec<ClubGame>,
    deleted: Vec<u64>,
}

impl Default for Evenings {
    fn default() -> Evenings {
        Evenings {
            format: EVENINGS_FORMAT,
            next_id: 1,
            evenings: Vec::new(),
            club: Vec::new(),
            deleted: Vec::new(),
        }
    }
}

impl Evenings {
    /// The series, latest first.
    pub fn evenings(&self) -> Vec<&Evening> {
        let mut list: Vec<&Evening> = self.evenings.iter().collect();
        list.sort_by_key(|e| core::cmp::Reverse((e.updated, e.id)));
        list
    }

    /// The series `id`.
    pub fn evening(&self, id: u64) -> Option<&Evening> {
        self.evenings.iter().find(|e| e.id == id)
    }

    /// The entered club games, latest first.
    pub fn club(&self) -> impl Iterator<Item = &ClubGame> {
        self.club.iter().rev()
    }

    /// Whether the learner deleted this game.
    pub fn is_deleted(&self, fingerprint: u64) -> bool {
        self.deleted.contains(&fingerprint)
    }

    /// Keeps the running series: its score sheet and the recordings of its
    /// finished games, in order. A table that showed every card is not kept.
    /// Returns whether anything changed.
    pub fn record_series(
        &mut self,
        sheet: &ScoreSheet,
        recordings: &[GameRecording],
        date: u64,
    ) -> bool {
        let Some(first) = recordings.first() else {
            return false;
        };
        if recordings.len() != sheet.records.len()
            || recordings
                .iter()
                .any(|r| r.entered.is_some() || r.context.session.shows_all_cards())
        {
            return false;
        }
        let prints: Vec<u64> = recordings.iter().map(recording_fingerprint).collect();
        // The stored series these games start with, or are the start of.
        let known = self
            .evenings
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                e.games
                    .iter()
                    .zip(&prints)
                    .all(|(g, p)| g.fingerprint == *p)
            })
            .max_by_key(|(_, e)| e.games.len().min(prints.len()))
            .map(|(i, _)| i);
        let stored = known.map_or(0, |i| self.evenings[i].games.len());
        // Nothing new: the same state, an exact replay, or a deleted game.
        if prints.len() <= stored || prints.last().is_some_and(|p| self.is_deleted(*p)) {
            return false;
        }
        let added: Vec<EveningGame> = recordings
            .iter()
            .zip(&prints)
            .skip(stored)
            .map(|(recording, &fingerprint)| EveningGame {
                fingerprint,
                recording: (!self.is_deleted(fingerprint)).then(|| recording.clone()),
            })
            .collect();
        match known {
            Some(i) => {
                let evening = &mut self.evenings[i];
                evening.updated = date;
                evening.sheet = sheet.clone();
                evening.games.extend(added);
            }
            None => {
                let id = self.take_id();
                self.evenings.push(Evening {
                    id,
                    date,
                    updated: date,
                    seed: first.context.session.seed,
                    sheet: sheet.clone(),
                    games: added,
                });
            }
        }
        self.drop_old_recordings(MAX_KEPT_RECORDINGS);
        true
    }

    /// Keeps a finished game entered from a real table, once per recording.
    pub fn record_club(&mut self, recording: &GameRecording, date: u64) -> bool {
        let Some(game) = LoggedGame::of(recording, date).filter(|g| g.entered) else {
            return false;
        };
        if self.club.iter().any(|c| c.game.recording == game.recording) {
            return false;
        }
        // Entering it again after deleting it is a new wish to keep it.
        self.deleted.retain(|&d| d != game.recording);
        let id = self.take_id();
        self.club.push(ClubGame {
            id,
            game,
            recording: Some(recording.clone()),
        });
        self.drop_old_recordings(MAX_KEPT_RECORDINGS);
        true
    }

    /// Deletes a series or a club game and returns the fingerprints of its
    /// games.
    pub fn delete(&mut self, id: u64) -> Vec<u64> {
        let mut prints = Vec::new();
        if let Some(i) = self.evenings.iter().position(|e| e.id == id) {
            prints.extend(self.evenings.remove(i).games.iter().map(|g| g.fingerprint));
        } else if let Some(i) = self.club.iter().position(|c| c.id == id) {
            prints.push(self.club.remove(i).game.recording);
        }
        self.remember_deleted(&prints);
        prints
    }

    /// Deletes everything. `running` are the games of the series on the
    /// table, which must not come back with its next game.
    pub fn clear(&mut self, running: &[GameRecording]) {
        let prints: Vec<u64> = running.iter().map(recording_fingerprint).collect();
        self.evenings.clear();
        self.club.clear();
        self.remember_deleted(&prints);
    }

    fn remember_deleted(&mut self, prints: &[u64]) {
        self.deleted.extend_from_slice(prints);
        let excess = self.deleted.len().saturating_sub(MAX_DELETED);
        self.deleted.drain(..excess);
    }

    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Removes the oldest recordings until at most `keep` are left.
    fn drop_old_recordings(&mut self, keep: usize) {
        let kept = self.kept_recordings();
        let Some(mut excess) = kept.checked_sub(keep).filter(|&n| n > 0) else {
            return;
        };
        // (date, slot): series games age with their series' last game.
        let mut slots: Vec<(u64, u64, &mut Option<GameRecording>)> = Vec::new();
        for e in &mut self.evenings {
            let (date, id) = (e.updated, e.id);
            slots.extend(e.games.iter_mut().map(|g| (date, id, &mut g.recording)));
        }
        for c in &mut self.club {
            slots.push((c.game.date, c.id, &mut c.recording));
        }
        // Stable: within a series the earlier game goes first.
        slots.sort_by_key(|s| (s.0, s.1));
        for slot in slots {
            if excess == 0 {
                break;
            }
            if slot.2.take().is_some() {
                excess -= 1;
            }
        }
    }

    fn kept_recordings(&self) -> usize {
        let series = self.evenings.iter().flat_map(|e| &e.games);
        series.filter(|g| g.recording.is_some()).count()
            + self.club.iter().filter(|c| c.recording.is_some()).count()
    }

    /// Opens the file at `path`; [`LearningFileError::Missing`] if there is
    /// none yet.
    pub fn open_local(path: impl AsRef<Path>) -> Result<Evenings, LearningFileError> {
        let bytes = read_bounded(path.as_ref(), MAX_EVENINGS_BYTES)?;
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| LearningFileError::InvalidJson)?;
        if value.get("format").and_then(serde_json::Value::as_u64) != Some(EVENINGS_FORMAT.into()) {
            return Err(LearningFileError::UnsupportedFormat);
        }
        serde_json::from_value(value).map_err(|_| LearningFileError::InvalidJson)
    }

    /// Replaces the file at `path`. A file over the size limit first loses
    /// more old recordings.
    pub fn save_local(&mut self, path: impl AsRef<Path>) -> Result<(), LearningFileError> {
        self.save_bounded(path.as_ref(), MAX_EVENINGS_BYTES)
    }

    fn save_bounded(&mut self, path: &Path, limit: usize) -> Result<(), LearningFileError> {
        loop {
            let bytes = serde_json::to_vec(self).map_err(|_| LearningFileError::InvalidJson)?;
            if bytes.len() <= limit {
                return write_atomic(path, &bytes);
            }
            let kept = self.kept_recordings();
            if kept == 0 {
                return Err(LearningFileError::TooLarge);
            }
            self.drop_old_recordings(kept - kept.div_ceil(10));
        }
    }
}

#[cfg(test)]
#[path = "evenings_tests.rs"]
mod tests;
