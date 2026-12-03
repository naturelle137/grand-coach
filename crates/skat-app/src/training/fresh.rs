// SPDX-License-Identifier: EUPL-1.2

//! Answers to fresh positions (#587, #642): the side-Ass, Null declarer,
//! partner overtaking, Augen balance, next lead and Drücken themes. A fresh
//! position is not a catalogue case: its answers are stored apart from the
//! catalogue entries, so they never count as catalogue exposure or as an
//! unseen changed case. Family, seed, trump suit and generator revision
//! reopen an entry.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use skat_core::Suit;

use super::focus::action_fits;
use super::{FocusAction, FocusEntry, FocusTask};
use crate::learning::{AttemptKind, LearningError, LearningHistory};
use crate::practice_catalogue::{PracticeFamily, fresh_generator};
use crate::practice_deals::{FRESH_REVISION, FreshPosition, side_ass_position};
use crate::practice_deals_more::{augen_balance_position, druecken_position, next_lead_position};
use crate::practice_deals_null::null_declarer_position;
use crate::practice_deals_partner::partner_overtaking_position;

const SIDE_ASS: PracticeFamily = PracticeFamily::SideCardVulnerability;

/// The families with a fresh position, and the task ID of their entries (the
/// task version is the generator revision).
const FRESH_TASKS: [(PracticeFamily, &str); 6] = [
    (SIDE_ASS, "fresh-side-ass"),
    (PracticeFamily::NullOvertaking, "fresh-null-overtaking"),
    (
        PracticeFamily::PartnerOvertaking,
        "fresh-partner-overtaking",
    ),
    (PracticeFamily::AugenBalance, "fresh-augen-balance"),
    (PracticeFamily::NextLead, "fresh-next-lead"),
    (PracticeFamily::Druecken, "fresh-druecken"),
];

/// Whether a fresh position of `family` can be offered.
pub(super) fn has_fresh(family: PracticeFamily) -> bool {
    FRESH_TASKS.iter().any(|(f, _)| *f == family) || fresh_generator(family).is_some()
}

fn side_ass() -> PracticeFamily {
    SIDE_ASS
}

fn is_side_ass(family: &PracticeFamily) -> bool {
    *family == SIDE_ASS
}

/// What reopens a fresh position: the generator's arguments and revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FreshSource {
    /// Theme, naming the generator. Not stored for the side-Ass theme, the
    /// only one before format 16, so its entries stay as written.
    #[serde(default = "side_ass", skip_serializing_if = "is_side_ass")]
    pub family: PracticeFamily,
    /// Seed of the family's generator.
    pub seed: u64,
    /// The Farbspiel it was limited to; only the side-Ass and partner
    /// overtaking generators take one.
    pub trump: Option<Suit>,
    /// Generator revision; an unknown one is unsupported, never substituted.
    pub revision: u16,
}

impl FreshSource {
    /// A source of the current generator revision.
    pub fn new(family: PracticeFamily, seed: u64, trump: Option<Suit>) -> Self {
        Self {
            family,
            seed,
            trump,
            revision: FRESH_REVISION,
        }
    }

    /// The position again; `None` for another revision or no position.
    pub fn reopen(&self) -> Option<FreshPosition> {
        if self.revision != FRESH_REVISION {
            return None;
        }
        let seed = self.seed;
        match (self.family, self.trump) {
            (SIDE_ASS, trump) => side_ass_position(seed, trump),
            (PracticeFamily::PartnerOvertaking, trump) => partner_overtaking_position(seed, trump),
            (PracticeFamily::NullOvertaking, None) => null_declarer_position(seed),
            (PracticeFamily::AugenBalance, None) => augen_balance_position(seed),
            (PracticeFamily::NextLead, None) => next_lead_position(seed),
            (PracticeFamily::Druecken, None) => druecken_position(seed),
            (family, None) => fresh_generator(family).and_then(|(_, generate)| generate(seed)),
            _ => None,
        }
    }

    /// The task identity of this source's entries.
    pub fn task(&self) -> FocusTask {
        let id = FRESH_TASKS
            .iter()
            .find(|(f, _)| *f == self.family)
            .map(|(_, id)| *id)
            .or_else(|| fresh_generator(self.family).map(|(id, _)| id))
            .unwrap_or("fresh-unsupported");
        FocusTask {
            id: id.into(),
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
        if fresh.position().question() != entry.question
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
