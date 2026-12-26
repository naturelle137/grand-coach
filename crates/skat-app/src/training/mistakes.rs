// SPDX-License-Identifier: EUPL-1.2

//! "Meine Fehler" (#743): the learner replays positions where the card debrief
//! (#724) found a better card than the one played. The learning history keeps
//! the permitted view of each such decision ([`StoredMistake`]); a drill
//! presents that exact view, asks for a card, and only then names the better
//! card with the detector reason. Nothing is recomputed: card, reason and view
//! are what the shared debrief stored.
//!
//! Answers are stored apart from the stored positions ([`MistakeEntry`]), one
//! training attempt per presentation. They count what was answered, never
//! mastery, and "the better card" is only the card the debrief preferred over
//! the originally played one, not a proven best move.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use skat_analysis::debrief::Reason;
use skat_core::{Action, Card, Phase, PlayerView};

use super::{CardTheme, Continuation, continuation};
use crate::learning::{AttemptId, AttemptKind, LearningError, LearningHistory};
use crate::series_summary::MistakeFilter;
use crate::sort::sort_hand;

/// Most stored weak moments; the oldest are dropped first.
pub const MAX_STORED_MISTAKES: usize = 200;

/// One weaker card play with the permitted view it was played from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredMistake {
    /// Deterministic fingerprint of view and cards, so the same moment stored
    /// again changes nothing.
    pub id: u64,
    /// The player's view before the card was played (never other hands).
    pub view: PlayerView,
    /// The card actually played.
    pub chosen: Card,
    /// The legal card the debrief found better.
    pub better: Card,
    /// The supported model pattern, or none when the cause was unclear.
    pub reason: Option<Reason>,
}

/// FNV-1a over canonical JSON: stable across runs and platforms.
fn fingerprint(view: &PlayerView, chosen: Card, better: Card) -> u64 {
    let bytes = serde_json::to_vec(&(view, chosen, better)).unwrap_or_default();
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
    })
}

impl StoredMistake {
    /// The moment of `view`, or `None` unless it is a card decision of its
    /// own seat in which both cards were legal and different.
    pub fn new(
        view: &PlayerView,
        chosen: Card,
        better: Card,
        reason: Option<Reason>,
    ) -> Option<StoredMistake> {
        let moment = StoredMistake {
            id: fingerprint(view, chosen, better),
            view: view.clone(),
            chosen,
            better,
            reason,
        };
        moment.consistent().then_some(moment)
    }

    fn consistent(&self) -> bool {
        let legal = |card: Card| self.view.legal_actions.contains(&Action::Play(card));
        self.view.phase == Phase::Spiel
            && self.view.current_seat == Some(self.view.seat)
            && self.chosen != self.better
            && legal(self.chosen)
            && legal(self.better)
            && self.id == fingerprint(&self.view, self.chosen, self.better)
    }

    /// The cards the learner may answer with.
    pub fn legal_cards(&self) -> Vec<Card> {
        self.view
            .legal_actions
            .iter()
            .filter_map(|a| match a {
                Action::Play(card) => Some(*card),
                _ => None,
            })
            .collect()
    }
}

/// One transition of a drill position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MistakeAction {
    /// The position was shown.
    Presented,
    /// The learner named a card; `correct` is `given == better`.
    Answer {
        /// The card named.
        given: Card,
        /// The card the debrief preferred.
        better: Card,
        /// `given` is `better`.
        correct: bool,
    },
    /// The learner answered a pre-play question (#797); `correct` is that the
    /// answer equals the coach's.
    PreAnswer {
        /// The answer equals the coach's.
        correct: bool,
    },
    /// The learner asked for the answer without naming a card.
    Skipped,
}

/// One stored response of a drill: attempt, moment and transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MistakeEntry {
    /// The training attempt of this presentation.
    pub attempt: AttemptId,
    /// The [`StoredMistake::id`] presented (the moment may be dropped later).
    pub moment: u64,
    /// The transition.
    pub action: MistakeAction,
    /// The card-play theme drill this response belongs to (#776); absent in
    /// the general own-mistake drill and in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<CardTheme>,
    /// The pre-play theme drill this response belongs to (#797); absent in
    /// older files and card drills.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre: Option<super::PreTheme>,
}

impl MistakeEntry {
    fn tag(&self) -> u8 {
        u8::from(self.action != MistakeAction::Presented)
    }
}

impl LearningHistory {
    /// The stored weak moments, oldest first.
    pub fn mistakes(&self) -> &[StoredMistake] {
        &self.mistakes
    }

    /// The stored drill responses in persisted order.
    pub fn mistake_entries(&self) -> &[MistakeEntry] {
        &self.mistake_entries
    }

    /// Stores one weak moment; idempotent per [`StoredMistake::id`]. Beyond
    /// [`MAX_STORED_MISTAKES`] the oldest moment is dropped. Returns whether
    /// anything changed.
    pub fn record_mistake(&mut self, moment: &StoredMistake) -> Result<bool, LearningError> {
        if !moment.consistent() {
            return Err(LearningError::InvalidProvenance);
        }
        if self.mistakes.iter().any(|m| m.id == moment.id) {
            return Ok(false);
        }
        if self.mistakes.len() >= MAX_STORED_MISTAKES {
            self.mistakes.remove(0);
        }
        if self.total_stored() >= crate::MAX_LEARNING_EVENTS {
            self.refused = true;
            return Err(LearningError::Full);
        }
        self.mistakes.push(moment.clone());
        Ok(true)
    }

    fn check_mistake_entry(&self, e: &MistakeEntry) -> Result<(), LearningError> {
        if !self
            .attempts
            .iter()
            .any(|a| a.id == e.attempt && matches!(a.kind, AttemptKind::Training { .. }))
        {
            return Err(LearningError::UnknownAttempt);
        }
        if let MistakeAction::Answer {
            given,
            better,
            correct,
        } = e.action
            && correct != (given == better)
        {
            return Err(LearningError::InvalidProvenance);
        }
        Ok(())
    }

    /// Appends one drill transition, deduplicating by attempt and tag.
    pub fn record_mistake_entry(&mut self, entry: &MistakeEntry) -> Result<(), LearningError> {
        self.check_mistake_entry(entry)?;
        if self
            .mistake_entries
            .iter()
            .any(|e| e.attempt == entry.attempt && e.tag() == entry.tag())
        {
            return Ok(());
        }
        if self.total_stored() >= crate::MAX_LEARNING_EVENTS {
            self.refused = true;
            return Err(LearningError::Full);
        }
        self.mistake_entries.push(*entry);
        Ok(())
    }

    pub(crate) fn validate_mistakes(&self) -> Result<(), LearningError> {
        if self.mistakes.len() > MAX_STORED_MISTAKES {
            return Err(LearningError::TooLarge);
        }
        let mut ids = HashSet::new();
        if self
            .mistakes
            .iter()
            .any(|m| !m.consistent() || !ids.insert(m.id))
        {
            return Err(LearningError::InvalidProvenance);
        }
        let mut keys = HashSet::new();
        let mut moments: HashMap<AttemptId, u64> = HashMap::new();
        let mut settled = HashSet::new();
        for e in &self.mistake_entries {
            self.check_mistake_entry(e)?;
            if moments
                .insert(e.attempt, e.moment)
                .is_some_and(|m| m != e.moment)
                || self.events.iter().any(|old| old.attempt == e.attempt)
                || self.focus.iter().any(|old| old.attempt == e.attempt)
                || self.fresh.iter().any(|old| old.entry.attempt == e.attempt)
            {
                return Err(LearningError::InvalidContext);
            }
            if !keys.insert((e.attempt, e.tag())) {
                return Err(LearningError::DuplicateEvent);
            }
            if e.tag() == 1 && !keys.contains(&(e.attempt, 0)) || settled.contains(&e.attempt) {
                return Err(LearningError::InvalidProvenance);
            }
            if e.tag() == 1 {
                settled.insert(e.attempt);
            }
        }
        Ok(())
    }
}

/// Why a drill command was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MistakeError {
    /// The card is not a legal card of the position.
    IllegalCard,
    /// The position is already settled (answered or skipped).
    Settled,
    /// Next is only possible after the position is settled.
    NotSettled,
    /// The history refused the entry.
    Learning(LearningError),
}

/// What a settled position reveals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MistakeFeedback {
    /// The card played in the original game.
    pub chosen: Card,
    /// The card the debrief found better.
    pub better: Card,
    /// The supported model pattern, if any.
    pub reason: Option<Reason>,
    /// The learner's card; none after a skip.
    pub given: Option<Card>,
    /// `given` is `better`.
    pub correct: bool,
    /// The running trick played to its end, as an example.
    pub continuation: Option<Continuation>,
}

/// The drill as the frontend sees it. The position carries no hint; chosen
/// and better card appear only in `feedback`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MistakeView {
    /// The exact stored permitted view.
    pub position: PlayerView,
    /// The legal cards to answer with.
    pub legal: Vec<Card>,
    /// The own hand in the order it is held at the table.
    pub hand: Vec<Card>,
    /// One-based position in the drill.
    pub number: usize,
    /// Positions in the drill.
    pub count: usize,
    /// Present once the position is settled.
    pub feedback: Option<MistakeFeedback>,
}

/// A running drill over a snapshot of the stored moments.
#[derive(Clone, Debug)]
pub struct MistakeSession {
    moments: Vec<StoredMistake>,
    index: usize,
    attempt: AttemptId,
    presentations: u32,
    settled: Option<MistakeFeedback>,
}

impl MistakeSession {
    /// Number of positions a drill over `history` would have.
    pub fn available(history: &LearningHistory) -> usize {
        history.mistakes().len()
    }

    /// Positions a drill narrowed to `filter` would have; none if no stored
    /// moment is an instance of the pattern.
    pub fn available_for(history: &LearningHistory, filter: &MistakeFilter) -> usize {
        history
            .mistakes()
            .iter()
            .filter(|m| filter.matches(m))
            .count()
    }

    /// Starts a drill at the first stored moment and records its presentation.
    /// With no stored moment nothing is started or recorded.
    pub fn start(history: &mut LearningHistory) -> Result<MistakeSession, LearningError> {
        Self::start_for(history, None)
    }

    /// Like [`MistakeSession::start`], narrowed to the instances of the
    /// pattern `filter`; with none stored (a bidding or discard pattern, or
    /// moments dropped) the drill covers all own moments instead.
    pub fn start_for(
        history: &mut LearningHistory,
        filter: Option<&MistakeFilter>,
    ) -> Result<MistakeSession, LearningError> {
        let mut moments = history.mistakes().to_vec();
        if let Some(filter) = filter
            && moments.iter().any(|m| filter.matches(m))
        {
            moments.retain(|m| filter.matches(m));
        }
        if moments.is_empty() {
            return Err(LearningError::NoOwnMistakes);
        }
        let mut session = MistakeSession {
            moments,
            index: 0,
            attempt: AttemptId(0),
            presentations: 0,
            settled: None,
        };
        session.present(history)?;
        Ok(session)
    }

    fn present(&mut self, history: &mut LearningHistory) -> Result<(), LearningError> {
        let attempt = history.begin_attempt(AttemptKind::Training {
            attempt: self.presentations + 1,
        })?;
        history.record_mistake_entry(&MistakeEntry {
            attempt,
            moment: self.moments[self.index].id,
            action: MistakeAction::Presented,
            theme: None,
            pre: None,
        })?;
        self.attempt = attempt;
        self.presentations += 1;
        self.settled = None;
        Ok(())
    }

    fn settle(
        &mut self,
        history: &mut LearningHistory,
        given: Option<Card>,
    ) -> Result<(), MistakeError> {
        if self.settled.is_some() {
            return Err(MistakeError::Settled);
        }
        let m = &self.moments[self.index];
        let correct = given == Some(m.better);
        let action = match given {
            Some(given) => MistakeAction::Answer {
                given,
                better: m.better,
                correct,
            },
            None => MistakeAction::Skipped,
        };
        history
            .record_mistake_entry(&MistakeEntry {
                attempt: self.attempt,
                moment: m.id,
                action,
                theme: None,
                pre: None,
            })
            .map_err(MistakeError::Learning)?;
        self.settled = Some(MistakeFeedback {
            chosen: m.chosen,
            better: m.better,
            reason: m.reason,
            given,
            correct,
            continuation: continuation(&m.view, m.better, given, m.id),
        });
        Ok(())
    }

    /// Answers with `card`: stored, then compared and explained.
    pub fn answer(
        &mut self,
        history: &mut LearningHistory,
        card: Card,
    ) -> Result<(), MistakeError> {
        if self.settled.is_some() {
            return Err(MistakeError::Settled);
        }
        if !self.moments[self.index].legal_cards().contains(&card) {
            return Err(MistakeError::IllegalCard);
        }
        self.settle(history, Some(card))
    }

    /// Reveals the better card without an answer.
    pub fn skip(&mut self, history: &mut LearningHistory) -> Result<(), MistakeError> {
        self.settle(history, None)
    }

    /// The next position (cycling; a single position is repeated as practice).
    pub fn next(&mut self, history: &mut LearningHistory) -> Result<(), MistakeError> {
        if self.settled.is_none() {
            return Err(MistakeError::NotSettled);
        }
        self.index = (self.index + 1) % self.moments.len();
        self.present(history).map_err(MistakeError::Learning)
    }

    /// The current position.
    pub fn view(&self) -> MistakeView {
        let m = &self.moments[self.index];
        MistakeView {
            position: m.view.clone(),
            legal: m.legal_cards(),
            hand: sort_hand(m.view.hand, m.view.contract.map(|c| c.game)),
            number: self.index + 1,
            count: self.moments.len(),
            feedback: self.settled,
        }
    }
}
