// SPDX-License-Identifier: EUPL-1.2

//! Catalogue mode of the existing training session. Reconstruction and all
//! answers come from the accepted catalogue, never from a second evaluator.

use serde::{Deserialize, Serialize};

use super::fresh::has_fresh;
use super::{
    FreshEntry, FreshSource, ObservationEntry, ObservationResponse, ObservationView, PriorExposure,
    TrainingMode, TrainingSession, ValidationEvidence, ValidationResponse,
};
use crate::AssistanceLevel;
use crate::learning::{AttemptId, AttemptKind, LearningError, LearningHistory};
use crate::practice_catalogue::RESERVED_CASES;
use crate::practice_catalogue::{
    CaseRole, Certainty, DiscardFact, Facet, HandFact, Mechanism, Observation, PRACTICE_CASES,
    PracticeCase, PracticeFamily, PracticeFeedback, PracticePosition, PracticeQuestion,
};
use crate::practice_deals::ATTEMPTS;
use skat_analysis::following::Following;
use skat_analysis::mechanism::{NextLead, Overtaking, Staying};
use skat_analysis::null_exposure::Exposure;
use skat_analysis::partner_takes::PartnerTakes;
use skat_analysis::preplay::Reach;

/// An immutable catalogue reference, resolved without upgrading revisions.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FocusTask {
    /// Catalogue ID, not learner-facing prompt text.
    pub id: String,
    /// Position and question revision.
    pub version: u16,
}

impl FocusTask {
    fn of(case: PracticeCase) -> Self {
        Self {
            id: case.id().into(),
            version: case.version(),
        }
    }

    /// Unknown identities and revisions are unsupported, never substituted.
    pub fn resolve(&self) -> Option<PracticeCase> {
        PracticeCase::find(&self.id, self.version)
    }
}

/// A supported response; mechanisms are not numeric counting deviations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusAnswer {
    /// Exact integer count.
    Count(u8),
    /// Exact game value (can exceed a count's range).
    Value(u16),
    /// Next leader and the declarer's position in the following trick.
    NextLead(NextLead),
    /// The fewest and the most (inclusive bounds, `min <= max`) of a count;
    /// only live questions ask for both.
    Bounds {
        /// Smallest count that can occur.
        min: u8,
        /// Largest count that can occur.
        max: u8,
    },
    /// Spitzen ("mit" or "ohne" `spitzen`) and the lowest game value of a
    /// named game; only the live Reizen question asks for it.
    HandValue {
        /// Played "with" (the Kreuz Bube is held) or "without".
        mit: bool,
        /// Length of the unbroken run held or missing.
        spitzen: u8,
        /// Lowest game value without Hand, Schneider, Schwarz or Ouvert.
        value: u16,
    },
    /// Augen of two discarded cards and the side suits of a named game left
    /// without a card; only the live Drücken question asks for it.
    Discard {
        /// Augen of the two cards.
        augen: u8,
        /// Number of side suits without a non-Bube card among the other ten.
        open_suits: u8,
    },
    /// At least one permitted hidden distribution, but not every one.
    Possible,
    /// Every permitted hidden distribution has this narrow mechanism.
    Certain,
    /// This narrow mechanism is absent; no safety/optimality assertion.
    Absent,
}

/// One immutable transition of a catalogue opportunity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusAction {
    /// Exposure is recorded even if the learner leaves without answering.
    Presented,
    /// Deliberate reveal, sticky even when support is lowered afterwards.
    Help,
    /// Scored supported question, with shared-analysis provenance.
    Answer {
        /// Actual submitted answer.
        given: FocusAnswer,
        /// Expected answer; None explicitly means insufficient analysis.
        expected: Option<FocusAnswer>,
        /// Analysis used for scoring, distinct from choice optimality.
        feedback: PracticeFeedback,
    },
    /// Skipped tasks reveal feedback and remain practice on subsequent visits.
    Skip(PracticeFeedback),
    /// Explicit learner report, distinct from skip and unsupported.
    Unclear,
    /// Explicit session end without an answer.
    Stopped,
}

/// One history entry. The opportunity is (attempt, task ID, task version).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusEntry {
    /// Globally persisted attempt identity, never reused after reset.
    pub attempt: AttemptId,
    /// Immutable task identity and revision.
    pub task: FocusTask,
    /// Question without its answer.
    pub question: PracticeQuestion,
    /// Transition and, only after a response or reveal, scoring provenance.
    pub action: FocusAction,
    /// Explicit support at this transition.
    pub assistance: AssistanceLevel,
    /// Assistance was visible during this opportunity (sticky).
    pub assisted: bool,
    /// Eligibility checked before recording this presentation's exposure.
    /// This is only app-local unseen eligibility, never learning efficacy.
    pub eligible: bool,
    /// Preregistered private evidence; absent for ordinary practice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation: Option<ValidationEvidence>,
}

impl FocusEntry {
    fn tag(&self) -> u8 {
        match self.action {
            FocusAction::Presented => 0,
            FocusAction::Help => 1,
            _ => 2,
        }
    }

    /// Supported question correctness; skips and unsupported results are None.
    pub fn correct(&self) -> Option<bool> {
        match self.action {
            FocusAction::Answer {
                given,
                expected: Some(expected),
                ..
            } => Some(given == expected),
            _ => None,
        }
    }

    /// Correct, unaided response to an app-local previously unseen changed task.
    pub fn unseen_correct(&self) -> bool {
        self.eligible
            && !self.assisted
            && self.correct() == Some(true)
            && self
                .validation
                .as_ref()
                .is_none_or(|v| v.prior_exposure == PriorExposure::None)
    }
}

/// Commands for catalogue mode, reusing the training's lifecycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FocusCommand {
    /// Reserved submission with explicit private learner evidence.
    SubmitValidation {
        /// Answer, skip, unclear or stop, kept distinct.
        response: ValidationResponse,
        /// Learner's external exposure report.
        exposure: PriorExposure,
        /// Own words, verbatim, not scored as strategy.
        own_words: String,
        /// Clarity, verbatim and separate from correctness.
        clarity: String,
        /// Actual response time, UTC Unix seconds.
        submitted_at: u64,
    },
    /// Submit a count or mechanism judgement.
    Answer(FocusAnswer),
    /// Reveal shared-analysis help.
    Help,
    /// Deliberately choose support; visible help is sticky.
    Assistance(AssistanceLevel),
    /// Skip and reveal feedback.
    Skip,
    /// Repeat the settled task as practice.
    Retry,
    /// Next task, cycling through intro/changed/boundary.
    Next,
    /// Name the observation that supported the answer. Only in the open
    /// observation step; Help and Skip then apply to that step.
    Observe(Observation),
}

/// The task model contains only the permitted view until explicit feedback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusView {
    /// Persisted transition provenance of the current presentation.
    pub entry: FocusEntry,
    /// Permitted position, without metadata or feedback.
    pub position: crate::PlayerView,
    /// Family chosen by the learner.
    pub family: PracticeFamily,
    /// One-based position in this family's cases.
    pub number: usize,
    /// Number of catalogue cases in this family.
    pub count: usize,
    /// Feedback is inaccessible until answer/help/skip.
    pub feedback: Option<PracticeFeedback>,
    /// A response or skip has settled this presentation, including an open
    /// observation step.
    pub settled: bool,
    /// The observation step, when this session offers it for the answer.
    pub observation: Option<ObservationView>,
    /// A fresh position of the generator, not a catalogue case.
    pub fresh: Option<FreshSource>,
    /// A fresh position of this family may be offered now.
    pub fresh_offer: bool,
}

#[derive(Clone, Debug)]
pub(super) struct FocusSession {
    family: PracticeFamily,
    index: usize,
    entry: FocusEntry,
    position: PracticePosition,
    revealed: bool,
    settled: bool,
    /// This session offers the observation step (#534).
    observation: bool,
    /// The step is open: answered, feedback withheld.
    observing: bool,
    /// Help was used during the step.
    observation_help: bool,
    observed: Option<(ObservationResponse, bool)>,
    /// A fresh position; its transitions go to the fresh history (#587).
    fresh: Option<FreshSource>,
}

/// Shared scoring over the exact bounded catalogue question, not a card ranking.
/// Empty results are absent only for validated, supported catalogue positions.
pub fn focus_expected(feedback: &PracticeFeedback) -> Option<FocusAnswer> {
    match feedback {
        PracticeFeedback::Count(d) => d.map(|d| FocusAnswer::Count(d.expected())),
        PracticeFeedback::Structure { fact, structure } => structure.map(|s| {
            FocusAnswer::Count(match fact {
                HandFact::Trumpf => s.trumpf.len() as u8,
                HandFact::Spitzen => s.spitzen.count,
            })
        }),
        PracticeFeedback::Value(contracts) => contracts
            .iter()
            .filter(|c| c.reach == Reach::Reached)
            .map(|c| c.range.low)
            .min()
            .map(FocusAnswer::Value),
        PracticeFeedback::NextLead(lead) => lead.map(FocusAnswer::NextLead),
        PracticeFeedback::Discard { fact, effect } => effect.as_ref().map(|e| {
            FocusAnswer::Count(match fact {
                DiscardFact::Augen => e.augen,
                DiscardFact::OpenSuits => e.open_suits.len() as u8,
            })
        }),
        PracticeFeedback::TrumpfRange {
            bound, evidence, ..
        } => evidence
            .as_ref()
            .map(|e| FocusAnswer::Count(bound.count(e))),
        PracticeFeedback::Balance { target, balance } => balance
            .as_ref()
            .and_then(|b| target.count(b))
            .map(FocusAnswer::Count),
        PracticeFeedback::PartnerLead(t) => t.map(|t| match t {
            PartnerTakes::Absent => FocusAnswer::Absent,
            PartnerTakes::Possible => FocusAnswer::Possible,
            PartnerTakes::Certain => FocusAnswer::Certain,
        }),
        // The most higher Trumpf that can still be out in the other two hands.
        PracticeFeedback::TrumpfStanding(s) => s.as_ref().map(|s| FocusAnswer::Count(s.max)),
        // The named seat's status from public cards alone.
        PracticeFeedback::PublicReading(e) => e.as_ref().map(|e| match e.answer() {
            Following::Absent => FocusAnswer::Absent,
            Following::Possible => FocusAnswer::Possible,
            Following::Certain => FocusAnswer::Certain,
        }),
        PracticeFeedback::NullExposure(e) => e.as_ref().map(|e| match e.exposure {
            Exposure::Absent => FocusAnswer::Absent,
            Exposure::Possible => FocusAnswer::Possible,
            Exposure::Certain => FocusAnswer::Certain,
        }),
        // The number of other seats the completed trick newly proved something about.
        PracticeFeedback::TrickNews(n) => n
            .as_ref()
            .map(|n| FocusAnswer::Count(crate::practice_catalogue::trick_news::seats_with_news(n))),
        // The named seat's exact status from the leader's whole view.
        PracticeFeedback::FollowSuit(e) => e.as_ref().map(|e| match e.answer() {
            Following::Absent => FocusAnswer::Absent,
            Following::Possible => FocusAnswer::Possible,
            Following::Certain => FocusAnswer::Certain,
        }),
        PracticeFeedback::TrickSafety { aspect, facts } => {
            facts.as_ref().map(|f| match f.of(*aspect) {
                Facet::Absent => FocusAnswer::Absent,
                Facet::Possible => FocusAnswer::Possible,
                Facet::Certain => FocusAnswer::Certain,
            })
        }
        // Reached, open or missed, as certain, possible or absent.
        PracticeFeedback::AugenTarget {
            threshold, range, ..
        } => range.as_ref().and_then(|r| {
            let at = skat_analysis::augen_target::THRESHOLDS
                .iter()
                .position(|t| t == threshold)?;
            Some(match r.settled[at] {
                skat_analysis::augen_target::Settled::Reached => FocusAnswer::Certain,
                skat_analysis::augen_target::Settled::Open => FocusAnswer::Possible,
                skat_analysis::augen_target::Settled::Missed => FocusAnswer::Absent,
            })
        }),
        PracticeFeedback::Opposing { bound, left } => {
            left.as_ref().map(|t| FocusAnswer::Count(bound.count(t)))
        }
        PracticeFeedback::NullStay(o) => o.as_ref().map(|o| match o.outcome {
            Staying::Never => FocusAnswer::Absent,
            Staying::Possible => FocusAnswer::Possible,
            Staying::Certain => FocusAnswer::Certain,
        }),
        PracticeFeedback::NullOvertake(o) => o.as_ref().map(|o| match o.outcome {
            Overtaking::Never => FocusAnswer::Absent,
            Overtaking::Possible => FocusAnswer::Possible,
            Overtaking::Certain => FocusAnswer::Certain,
        }),
        PracticeFeedback::Consequences(ms) => {
            let certainty = |m: &Mechanism| match m {
                Mechanism::Abstich(m) => m.certainty,
                Mechanism::Overtake(m) => m.certainty,
            };
            Some(if ms.iter().any(|m| certainty(m) == Certainty::Certain) {
                FocusAnswer::Certain
            } else if ms.is_empty() {
                FocusAnswer::Absent
            } else {
                FocusAnswer::Possible
            })
        }
    }
}

impl LearningHistory {
    /// Catalogue observations in persisted order, separate from numeric summaries.
    pub fn focus_entries(&self) -> &[FocusEntry] {
        &self.focus
    }

    /// Incomplete, migrated or deliberately reset history cannot prove novelty.
    pub fn invalidate_exposure(&mut self) {
        self.exposure_complete = false;
    }

    /// Eligibility uses actual exposure, never seed or role alone.
    pub fn focus_unseen(&self, task: &FocusTask) -> bool {
        task.resolve().is_some()
            && self.exposure_complete
            && !self.refused
            && !self.focus.iter().any(|e| e.task.id == task.id)
    }

    /// Append one transition, deduplicating by opportunity and action tag.
    pub fn record_focus(&mut self, entry: &FocusEntry) -> Result<(), LearningError> {
        self.check_focus(entry)?;
        if self
            .focus
            .iter()
            .any(|e| e.attempt == entry.attempt && e.task == entry.task && e.tag() == entry.tag())
        {
            return Ok(());
        }
        if self.focus.len() + self.events.len() + self.live_abstich.len()
            >= crate::MAX_LEARNING_EVENTS
        {
            self.refused = true;
            self.invalidate_exposure();
            return Err(LearningError::Full);
        }
        self.focus.push(entry.clone());
        if let Err(error) = self.validate_focus() {
            self.focus.pop();
            return Err(error);
        }
        Ok(())
    }

    fn check_focus(&self, entry: &FocusEntry) -> Result<(), LearningError> {
        if !self
            .attempts
            .iter()
            .any(|a| a.id == entry.attempt && matches!(a.kind, AttemptKind::Training { .. }))
        {
            return Err(LearningError::UnknownAttempt);
        }
        let case = entry
            .task
            .resolve()
            .ok_or(LearningError::InvalidProvenance)?;
        let position = case
            .position()
            .map_err(|_| LearningError::InvalidProvenance)?;
        if position.question() != entry.question {
            return Err(LearningError::InvalidProvenance);
        }
        let reserved = RESERVED_CASES.contains(&case);
        if reserved != entry.validation.is_some() {
            return Err(LearningError::InvalidProvenance);
        }
        if let Some(evidence) = &entry.validation
            && (!evidence.valid()
                || (evidence.external_aid
                    && (!entry.assisted || !matches!(entry.action, FocusAction::Stopped)))
                || !evidence.set.cases().contains(&case)
                || (entry.tag() == 2) != evidence.submitted_at.is_some()
                || (entry.tag() != 2
                    && (evidence.prior_exposure != PriorExposure::Unknown
                        || !evidence.own_words.is_empty()
                        || !evidence.clarity.is_empty())))
        {
            return Err(LearningError::InvalidProvenance);
        }
        if !action_fits(entry, &position, reserved) {
            return Err(LearningError::InvalidProvenance);
        }
        Ok(())
    }

    pub(crate) fn validate_focus(&self) -> Result<(), LearningError> {
        use std::collections::HashSet;
        if self.events.len() + self.focus.len() + self.live_abstich.len()
            > crate::MAX_LEARNING_EVENTS
        {
            return Err(LearningError::TooLarge);
        }
        let mut keys = HashSet::new();
        let mut exposed = HashSet::new();
        let mut presented = std::collections::HashMap::new();
        let mut tasks = std::collections::HashMap::new();
        let mut validation = std::collections::HashMap::new();
        for e in &self.focus {
            self.check_focus(e)?;
            if let Some(v) = &e.validation {
                let prior = validation.entry(e.attempt).or_insert(v);
                if prior.set != v.set || prior.build != v.build || prior.started_at != v.started_at
                {
                    return Err(LearningError::InvalidProvenance);
                }
            }
            if tasks
                .insert(e.attempt, &e.task)
                .is_some_and(|task| task != &e.task)
                || self.events.iter().any(|old| old.attempt == e.attempt)
            {
                return Err(LearningError::InvalidContext);
            }
            if !keys.insert((e.attempt, e.task.clone(), e.tag())) {
                return Err(LearningError::DuplicateEvent);
            }
            let key = (e.attempt, e.task.clone());
            if e.tag() == 0 {
                let case = e.task.resolve().ok_or(LearningError::InvalidProvenance)?;
                if e.eligible && (case.role() != CaseRole::Changed || exposed.contains(&e.task.id))
                {
                    return Err(LearningError::InvalidProvenance);
                }
                exposed.insert(e.task.id.clone());
                presented.insert(key, (e.eligible, e.assisted, false));
            } else {
                let state = presented
                    .get_mut(&key)
                    .ok_or(LearningError::InvalidProvenance)?;
                if state.0 != e.eligible || (state.1 && !e.assisted) || state.2 {
                    return Err(LearningError::InvalidProvenance);
                }
                state.1 |= e.assisted;
                state.2 = e.tag() == 2;
            }
        }
        Ok(())
    }
}

/// Whether the recorded transition and its provenance fit the position.
pub(super) fn action_fits(entry: &FocusEntry, position: &PracticePosition, reserved: bool) -> bool {
    let valid = match &entry.action {
        FocusAction::Answer {
            given,
            expected,
            feedback,
        } => {
            answer_fits(&entry.question, *given)
                && *feedback == position.feedback()
                && *expected == focus_expected(feedback)
        }
        FocusAction::Skip(feedback) => entry.assisted && *feedback == position.feedback(),
        FocusAction::Help => entry.assisted,
        FocusAction::Presented => true,
        FocusAction::Unclear | FocusAction::Stopped => reserved,
    };
    valid && !(entry.assistance == AssistanceLevel::VisibleAid && !entry.assisted)
}

/// Whether a response has the shape the question asks for.
fn answer_fits(question: &PracticeQuestion, given: FocusAnswer) -> bool {
    match question {
        PracticeQuestion::Count(_)
        | PracticeQuestion::Structure { .. }
        | PracticeQuestion::Discard { .. }
        | PracticeQuestion::Balance { .. }
        | PracticeQuestion::TrumpfStanding { .. }
        | PracticeQuestion::Opposing { .. }
        | PracticeQuestion::TrickNews { .. }
        | PracticeQuestion::TrumpfRange { .. } => {
            matches!(given, FocusAnswer::Count(_))
        }
        PracticeQuestion::LowestValue { .. } => matches!(given, FocusAnswer::Value(_)),
        PracticeQuestion::NextLead { .. } => matches!(given, FocusAnswer::NextLead(_)),
        PracticeQuestion::Consequence { .. }
        | PracticeQuestion::NullOvertake { .. }
        | PracticeQuestion::NullStay { .. }
        | PracticeQuestion::NullExposure { .. }
        | PracticeQuestion::PublicReading { .. }
        | PracticeQuestion::FollowSuit { .. }
        | PracticeQuestion::PartnerLead { .. }
        | PracticeQuestion::TrickSafety { .. }
        | PracticeQuestion::AugenTarget { .. } => !matches!(
            given,
            FocusAnswer::Count(_)
                | FocusAnswer::Value(_)
                | FocusAnswer::NextLead(_)
                | FocusAnswer::Bounds { .. }
                | FocusAnswer::HandValue { .. }
                | FocusAnswer::Discard { .. }
        ),
    }
}

fn family_len(family: PracticeFamily) -> usize {
    PRACTICE_CASES
        .into_iter()
        .filter(|c| c.family() == Some(family))
        .count()
}

impl FocusSession {
    fn present(
        family: PracticeFamily,
        index: usize,
        assistance: AssistanceLevel,
        history: &mut LearningHistory,
        reliable: bool,
        validation: Option<ValidationEvidence>,
        observation: bool,
    ) -> Result<Self, LearningError> {
        let case = if let Some(evidence) = &validation {
            *evidence
                .set
                .cases()
                .get(index)
                .ok_or(LearningError::InvalidProvenance)?
        } else {
            PRACTICE_CASES
                .into_iter()
                .filter(|c| c.family() == Some(family))
                .nth(index)
                .ok_or(LearningError::InvalidProvenance)?
        };
        let task = FocusTask::of(case);
        let eligible = reliable && case.role() == CaseRole::Changed && history.focus_unseen(&task);
        let position = case
            .position()
            .map_err(|_| LearningError::InvalidProvenance)?;
        let presentation = 1 + history
            .focus
            .iter()
            .filter(|e| e.task == task && matches!(e.action, FocusAction::Presented))
            .count() as u32;
        let attempt = history.begin_attempt(AttemptKind::Training {
            attempt: presentation,
        })?;
        let entry = FocusEntry {
            attempt,
            task,
            question: position.question(),
            action: FocusAction::Presented,
            assistance,
            assisted: assistance == AssistanceLevel::VisibleAid
                || (validation.is_some() && presentation > 1),
            eligible,
            validation,
        };
        history.record_focus(&entry)?;
        Ok(Self {
            family,
            index,
            revealed: assistance == AssistanceLevel::VisibleAid,
            entry,
            position,
            settled: false,
            observation,
            observing: false,
            observation_help: false,
            observed: None,
            fresh: None,
        })
    }

    /// Present a fresh position of `source`, recorded apart from the catalogue.
    fn present_fresh(
        source: FreshSource,
        assistance: AssistanceLevel,
        history: &mut LearningHistory,
    ) -> Result<Self, LearningError> {
        let fresh = source.reopen().ok_or(LearningError::NoFreshPosition)?;
        let position = fresh.position().clone();
        let presentation = 1 + history
            .fresh
            .iter()
            .filter(|e| e.source == source && matches!(e.entry.action, FocusAction::Presented))
            .count() as u32;
        let attempt = history.begin_attempt(AttemptKind::Training {
            attempt: presentation,
        })?;
        let entry = FocusEntry {
            attempt,
            task: source.task(),
            question: position.question(),
            action: FocusAction::Presented,
            assistance,
            assisted: assistance == AssistanceLevel::VisibleAid,
            eligible: false,
            validation: None,
        };
        history.record_fresh(&FreshEntry {
            source,
            entry: entry.clone(),
        })?;
        Ok(Self {
            family: fresh.family(),
            index: 0,
            revealed: assistance == AssistanceLevel::VisibleAid,
            entry,
            position,
            settled: false,
            observation: false,
            observing: false,
            observation_help: false,
            observed: None,
            fresh: Some(source),
        })
    }

    /// Record a transition where this session's position lives.
    fn record(
        &self,
        entry: &FocusEntry,
        history: &mut LearningHistory,
    ) -> Result<(), LearningError> {
        match self.fresh {
            Some(source) => history.record_fresh(&FreshEntry {
                source,
                entry: entry.clone(),
            }),
            None => history.record_focus(entry),
        }
    }

    /// The source of the next fresh position of `family`: a deal window after
    /// every one this family has presented, and for the side-Ass theme a
    /// trump suit no catalogue case of it uses; `None` when no deal gives one.
    fn next_source(family: PracticeFamily, history: &LearningHistory) -> Option<FreshSource> {
        let presented: Vec<_> = history
            .fresh
            .iter()
            .filter(|e| {
                e.source.family == family && matches!(e.entry.action, FocusAction::Presented)
            })
            .map(|e| e.source.seed)
            .collect();
        let seed = presented
            .iter()
            .max()
            .map_or(FRESH_SEED_BASE, |s| s.wrapping_add(ATTEMPTS));
        let trumps: Vec<_> = if family == PracticeFamily::SideCardVulnerability {
            let used: Vec<_> = PRACTICE_CASES
                .into_iter()
                .filter(|c| c.family() == Some(family))
                .filter_map(|c| c.position().ok()?.view().contract)
                .filter_map(|c| match c.game {
                    skat_core::GameType::Farbe(s) => Some(s),
                    _ => None,
                })
                .collect();
            skat_core::Suit::ALL
                .into_iter()
                .filter(|s| !used.contains(s))
                .map(Some)
                .collect()
        } else {
            vec![None]
        };
        (0..trumps.len()).find_map(|i| {
            let source =
                FreshSource::new(family, seed, trumps[(presented.len() + i) % trumps.len()]);
            source.reopen().map(|_| source)
        })
    }

    /// Whether a fresh position may be offered after this presentation.
    fn offers_fresh(&self) -> bool {
        self.fresh.is_none()
            && has_fresh(self.family)
            && self.entry.validation.is_none()
            && self.settled
            && !self.observing
    }
}

/// First seed of the fresh positions; each presentation moves on by one window.
const FRESH_SEED_BASE: u64 = 7000;

impl TrainingSession {
    /// Deliberate validation entry. Same reconstruction, session and history;
    /// reserved positions never enter the ordinary family chooser.
    pub fn validation(
        evidence: ValidationEvidence,
        history: &mut LearningHistory,
        reliable: bool,
    ) -> Result<Self, LearningError> {
        if !reliable || !evidence.valid() || evidence.submitted_at.is_some() {
            return Err(LearningError::InvalidProvenance);
        }
        let focus = FocusSession::present(
            crate::practice_catalogue::PracticeFamily::RemainingTrumpf,
            0,
            AssistanceLevel::AnswerBeforeReveal,
            history,
            reliable,
            Some(evidence),
            false,
        )?;
        Ok(Self {
            mode: TrainingMode::Catalogue(focus),
        })
    }

    /// Enter catalogue mode. Record exposure before giving any task to a frontend.
    /// `reliable` requires a working persistent history, not an in-memory fallback.
    pub fn catalogue(
        family: PracticeFamily,
        assistance: AssistanceLevel,
        history: &mut LearningHistory,
        reliable: bool,
    ) -> Result<Self, LearningError> {
        let focus = FocusSession::present(family, 0, assistance, history, reliable, None, false)?;
        Ok(Self {
            mode: TrainingMode::Catalogue(focus),
        })
    }

    /// The fresh position offered after a settled catalogue session of a
    /// theme with a generator (side Ass: in a trump suit the catalogue did not
    /// use). Never forced; refused without changing anything otherwise.
    pub fn fresh_position(&self, history: &mut LearningHistory) -> Result<Self, LearningError> {
        let TrainingMode::Catalogue(s) = &self.mode else {
            return Err(LearningError::InvalidContext);
        };
        if !s.offers_fresh() {
            return Err(LearningError::InvalidContext);
        }
        let source =
            FocusSession::next_source(s.family, history).ok_or(LearningError::NoFreshPosition)?;
        let mut focus = FocusSession::present_fresh(source, s.entry.assistance, history)?;
        // Only the suit-reading (#691) and Augen (#693) families carry the step
        // into fresh deals.
        focus.observation = s.observation
            && matches!(
                s.family,
                PracticeFamily::FollowSuit
                    | PracticeFamily::PublicReading
                    | PracticeFamily::TrickNews
                    | PracticeFamily::AugenBalance
                    | PracticeFamily::AugenTarget
            );
        Ok(Self {
            mode: TrainingMode::Catalogue(focus),
        })
    }

    /// Offer the observation step after mechanism and proven-void answers of
    /// this catalogue session (not of reserved validation). Off by default.
    pub fn with_observation_step(mut self) -> Self {
        if let TrainingMode::Catalogue(s) = &mut self.mode {
            s.observation = s.entry.validation.is_none();
        }
        self
    }

    /// Catalogue view, or None for a legacy four-fixture training.
    pub fn focus_view(&self) -> Option<FocusView> {
        let TrainingMode::Catalogue(s) = &self.mode else {
            return None;
        };
        let mut entry = s.entry.clone();
        let observation = if s.observing {
            // The answer and its analysis stay hidden until the step is settled.
            entry.action = FocusAction::Presented;
            Some(ObservationView {
                options: s.position.observation_options(),
                pending: true,
                response: None,
                matching: false,
            })
        } else {
            s.observed.map(|(response, matching)| ObservationView {
                options: Vec::new(),
                pending: false,
                response: Some(response),
                matching,
            })
        };
        Some(FocusView {
            entry,
            observation,
            position: s.position.view().clone(),
            family: s
                .entry
                .task
                .resolve()
                .and_then(|c| c.family())
                .unwrap_or(s.family),
            number: s.index + 1,
            count: if s.fresh.is_some() {
                1
            } else {
                family_len(s.family)
            },
            feedback: s.revealed.then(|| s.position.feedback()),
            settled: s.settled && !s.observing,
            fresh: s.fresh,
            fresh_offer: s.offers_fresh(),
        })
    }

    /// Disable credit if saving the exposure failed before the screen was drawn.
    pub fn withhold_focus_credit(&mut self, history: &mut LearningHistory) {
        history.invalidate_exposure();
        if let TrainingMode::Catalogue(s) = &mut self.mode {
            s.entry.eligible = false;
            for e in history
                .focus
                .iter_mut()
                .filter(|e| e.attempt == s.entry.attempt)
            {
                e.eligible = false;
            }
        }
    }

    /// Transition catalogue mode and record in the same history used by games.
    pub fn execute_focus(
        &mut self,
        command: FocusCommand,
        history: &mut LearningHistory,
        reliable: bool,
    ) -> Result<(), LearningError> {
        let TrainingMode::Catalogue(s) = &mut self.mode else {
            return Err(LearningError::InvalidContext);
        };
        let mut report = None;
        let command = if let FocusCommand::SubmitValidation {
            response,
            exposure,
            own_words,
            clarity,
            submitted_at,
        } = command
        {
            let mut evidence = s
                .entry
                .validation
                .clone()
                .ok_or(LearningError::InvalidContext)?;
            evidence.prior_exposure = exposure;
            evidence.external_aid = response == ValidationResponse::UnexpectedAid;
            evidence.own_words = own_words;
            evidence.clarity = clarity;
            evidence.submitted_at = Some(submitted_at);
            if !evidence.valid() {
                return Err(LearningError::InvalidProvenance);
            }
            report = Some(evidence);
            match response {
                ValidationResponse::Answer(answer) => FocusCommand::Answer(answer),
                ValidationResponse::Skip => FocusCommand::Skip,
                ValidationResponse::Unclear
                | ValidationResponse::Stop
                | ValidationResponse::UnexpectedAid => {
                    if s.settled {
                        return Err(LearningError::InvalidContext);
                    }
                    let mut entry = s.entry.clone();
                    entry.assisted |= report.as_ref().is_some_and(|v| v.external_aid);
                    entry.validation = report;
                    entry.action = if response == ValidationResponse::Unclear {
                        FocusAction::Unclear
                    } else {
                        FocusAction::Stopped
                    };
                    s.record(&entry, history)?;
                    s.entry = entry;
                    s.settled = true;
                    return Ok(());
                }
            }
        } else {
            if s.entry.validation.is_some()
                && matches!(command, FocusCommand::Answer(_) | FocusCommand::Skip)
            {
                return Err(LearningError::InvalidContext);
            }
            command
        };
        if s.observing {
            return s.observe(command, history);
        }
        match command {
            FocusCommand::Observe(_) => return Err(LearningError::InvalidContext),
            FocusCommand::Retry | FocusCommand::Next => {
                if !s.settled
                    || (s.entry.validation.is_some()
                        && matches!(s.entry.action, FocusAction::Stopped))
                {
                    return Err(LearningError::InvalidContext);
                }
                if let Some(source) = s.fresh {
                    let source = if command == FocusCommand::Next {
                        FocusSession::next_source(source.family, history)
                            .ok_or(LearningError::NoFreshPosition)?
                    } else {
                        source
                    };
                    let observation = s.observation;
                    *s = FocusSession::present_fresh(source, s.entry.assistance, history)?;
                    s.observation = observation;
                    return Ok(());
                }
                let index = if command == FocusCommand::Next {
                    if s.entry.validation.is_some() {
                        s.index + 1
                    } else {
                        (s.index + 1) % family_len(s.family)
                    }
                } else {
                    s.index
                };
                let validation = s.entry.validation.as_ref().map(ValidationEvidence::next);
                if validation.is_some() && index >= 4 {
                    return Err(LearningError::InvalidContext);
                }
                *s = FocusSession::present(
                    s.family,
                    index,
                    s.entry.assistance,
                    history,
                    reliable,
                    validation,
                    s.observation,
                )?;
                return Ok(());
            }
            FocusCommand::Assistance(level) => {
                s.entry.assistance = level;
                if level != AssistanceLevel::VisibleAid || s.settled {
                    return Ok(());
                }
            }
            _ if s.settled => return Err(LearningError::InvalidContext),
            _ => {}
        }
        let mut entry = s.entry.clone();
        if let Some(report) = report {
            entry.validation = Some(report);
        }
        match command {
            FocusCommand::Help | FocusCommand::Assistance(_) => {
                if s.revealed {
                    return Ok(());
                }
                entry.assisted = true;
                entry.action = FocusAction::Help;
            }
            FocusCommand::Answer(given) => {
                if !answer_fits(&entry.question, given) {
                    return Err(LearningError::InvalidProvenance);
                }
                let feedback = s.position.feedback();
                entry.action = FocusAction::Answer {
                    given,
                    expected: focus_expected(&feedback),
                    feedback,
                };
            }
            FocusCommand::Skip => {
                entry.assisted = true;
                entry.action = FocusAction::Skip(s.position.feedback());
            }
            _ => unreachable!(),
        }
        s.record(&entry, history)?;
        let offer = s.observation
            && matches!(entry.action, FocusAction::Answer { .. })
            && !s.position.accepted_observations().is_empty();
        s.revealed |= !offer;
        s.observing = offer;
        s.observation_help = false;
        s.observed = None;
        s.settled = !matches!(entry.action, FocusAction::Help);
        s.entry = entry;
        Ok(())
    }
}

impl FocusSession {
    /// A command during the open observation step. The answer is already
    /// recorded; nothing here touches it.
    fn observe(
        &mut self,
        command: FocusCommand,
        history: &mut LearningHistory,
    ) -> Result<(), LearningError> {
        let response = match command {
            FocusCommand::Observe(o) => {
                if !self.position.observation_options().contains(&o) {
                    return Err(LearningError::InvalidProvenance);
                }
                ObservationResponse::Chosen(o)
            }
            FocusCommand::Skip => ObservationResponse::Skipped,
            FocusCommand::Help | FocusCommand::Assistance(AssistanceLevel::VisibleAid) => {
                self.revealed = true;
                self.observation_help = true;
                return Ok(());
            }
            FocusCommand::Assistance(level) => {
                self.entry.assistance = level;
                return Ok(());
            }
            _ => return Err(LearningError::InvalidContext),
        };
        let matching = matches!(response, ObservationResponse::Chosen(o)
            if self.position.accepted_observations().contains(&o));
        // The history lists observations of catalogue answers only; a fresh
        // position shows the response and stores nothing.
        if self.fresh.is_none() {
            history.record_observation(&ObservationEntry {
                attempt: self.entry.attempt,
                task: self.entry.task.clone(),
                response,
                matching,
                assistance: self.entry.assistance,
                assisted: self.entry.assisted || self.observation_help,
            })?;
        }
        self.observing = false;
        self.revealed = true;
        self.observed = Some((response, matching));
        Ok(())
    }
}
