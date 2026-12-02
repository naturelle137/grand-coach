// SPDX-License-Identifier: EUPL-1.2

//! Fresh-position answers of the side-Ass theme (#587). A fresh position is
//! not a catalogue case: its answers are stored apart from the catalogue
//! entries, so they never count as catalogue exposure or as an unseen
//! changed case. Seed, trump suit and generator revision reopen an entry.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use skat_core::Suit;

use super::focus::action_fits;
use super::{FocusAction, FocusEntry, FocusTask};
use crate::learning::{AttemptKind, LearningError, LearningHistory};
use crate::practice_catalogue::PracticeFamily;
use crate::practice_deals::{FRESH_REVISION, FreshPosition, side_ass_position};

/// Task ID of every fresh side-Ass entry; the revision is the generator's.
pub const FRESH_TASK_ID: &str = "fresh-side-ass";

/// What reopens a fresh position: the generator's arguments and revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FreshSource {
    /// Seed of `practice_deals::side_ass_position`.
    pub seed: u64,
    /// The Farbspiel it was limited to.
    pub trump: Option<Suit>,
    /// Generator revision; an unknown one is unsupported, never substituted.
    pub revision: u16,
}

impl FreshSource {
    /// A source of the current generator revision.
    pub fn new(seed: u64, trump: Option<Suit>) -> Self {
        Self {
            seed,
            trump,
            revision: FRESH_REVISION,
        }
    }

    /// The position again; `None` for another revision or no position.
    pub fn reopen(&self) -> Option<FreshPosition> {
        (self.revision == FRESH_REVISION)
            .then(|| side_ass_position(self.seed, self.trump))
            .flatten()
    }

    /// The task identity of this source's entries.
    pub fn task(&self) -> FocusTask {
        FocusTask {
            id: FRESH_TASK_ID.into(),
            version: self.revision,
        }
    }
}

/// One transition of a fresh position: its source and the entry shared with
/// the catalogue's session (question, action, assistance).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreshEntry {
    /// How to reopen the position.
    pub source: FreshSource,
    /// Attempt, question, action and assistance; never eligible or reserved.
    pub entry: FocusEntry,
}

impl FreshEntry {
    fn tag(&self) -> u8 {
        match self.entry.action {
            FocusAction::Presented => 0,
            FocusAction::Help => 1,
            _ => 2,
        }
    }
}

impl LearningHistory {
    /// Fresh answers in persisted order, separate from the catalogue's.
    pub fn fresh_entries(&self) -> &[FreshEntry] {
        &self.fresh
    }

    /// Append one transition, deduplicating by attempt and action tag.
    pub fn record_fresh(&mut self, entry: &FreshEntry) -> Result<(), LearningError> {
        self.check_fresh(entry, &mut HashMap::new())?;
        if self
            .fresh
            .iter()
            .any(|e| e.entry.attempt == entry.entry.attempt && e.tag() == entry.tag())
        {
            return Ok(());
        }
        if self.total_stored() >= crate::MAX_LEARNING_EVENTS {
            self.refused = true;
            return Err(LearningError::Full);
        }
        self.fresh.push(entry.clone());
        Ok(())
    }

    /// Checks one entry against its reopened position; `cache` holds the
    /// positions already reopened for the same source.
    fn check_fresh(
        &self,
        e: &FreshEntry,
        cache: &mut HashMap<FreshSource, Option<FreshPosition>>,
    ) -> Result<(), LearningError> {
        let entry = &e.entry;
        if !self
            .attempts
            .iter()
            .any(|a| a.id == entry.attempt && matches!(a.kind, AttemptKind::Training { .. }))
        {
            return Err(LearningError::UnknownAttempt);
        }
        let fresh = cache
            .entry(e.source)
            .or_insert_with(|| e.source.reopen())
            .as_ref()
            .ok_or(LearningError::InvalidProvenance)?;
        if fresh.family() != PracticeFamily::SideCardVulnerability
            || fresh.position().question() != entry.question
            || entry.task != e.source.task()
            || entry.eligible
            || entry.validation.is_some()
            || !action_fits(entry, fresh.position(), false)
        {
            return Err(LearningError::InvalidProvenance);
        }
        Ok(())
    }

    pub(crate) fn validate_fresh(&self) -> Result<(), LearningError> {
        let mut cache = HashMap::new();
        let mut keys = HashSet::new();
        let mut sources: HashMap<_, FreshSource> = HashMap::new();
        let mut settled = HashSet::new();
        for e in &self.fresh {
            self.check_fresh(e, &mut cache)?;
            let attempt = e.entry.attempt;
            if sources
                .insert(attempt, e.source)
                .is_some_and(|s| s != e.source)
                || self.events.iter().any(|old| old.attempt == attempt)
                || self.focus.iter().any(|old| old.attempt == attempt)
            {
                return Err(LearningError::InvalidContext);
            }
            if !keys.insert((attempt, e.tag())) {
                return Err(LearningError::DuplicateEvent);
            }
            if e.tag() != 0 && !keys.contains(&(attempt, 0)) || settled.contains(&attempt) {
                return Err(LearningError::InvalidProvenance);
            }
            if e.tag() == 2 {
                settled.insert(attempt);
            }
        }
        Ok(())
    }
}
