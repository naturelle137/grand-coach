// SPDX-License-Identifier: EUPL-1.2

//! The observation step of catalogue sessions (#534, `docs/practice-catalogue.md`):
//! after a mechanism or proven-void answer and before feedback, the learner
//! may name which observation supported it. The response is stored apart from
//! the answer; it never changes the answer's score or eligibility.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{FocusAction, FocusEntry, FocusTask};
use crate::AssistanceLevel;
use crate::learning::{AttemptId, AttemptKind, LearningError, LearningHistory};
use crate::practice_catalogue::Observation;

/// The learner's response to the observation step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObservationResponse {
    /// The chosen observation.
    Chosen(Observation),
    /// Explicit skip; no observation named.
    Skipped,
}

/// One observation response of one answered catalogue opportunity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationEntry {
    /// The attempt of the answered opportunity.
    pub attempt: AttemptId,
    /// Its immutable task.
    pub task: FocusTask,
    /// Choice or skip.
    pub response: ObservationResponse,
    /// The choice is among the observations supported by the shared analysis
    /// provenance. Descriptive only; never part of the answer's score.
    pub matching: bool,
    /// Explicit support at this response.
    pub assistance: AssistanceLevel,
    /// Help was visible during the opportunity (sticky, also from the answer).
    pub assisted: bool,
}

/// Counts of observation responses; no percentages, no mastery claim.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationCounts {
    /// Recorded responses (choices and skips).
    pub responses: u32,
    /// Observations chosen.
    pub chosen: u32,
    /// Of those, supported by the provenance.
    pub matching: u32,
    /// Of those chosen without any help.
    pub unaided_chosen: u32,
    /// Of those unaided, supported by the provenance.
    pub unaided_matching: u32,
    /// Explicit skips.
    pub skipped: u32,
}

impl ObservationCounts {
    /// Counts of `(response, matching, assisted)` triples; shared by the
    /// catalogue and the live questions (#546).
    pub(crate) fn tally(items: impl Iterator<Item = (ObservationResponse, bool, bool)>) -> Self {
        let mut c = Self::default();
        for (response, matching, assisted) in items {
            c.responses += 1;
            match response {
                ObservationResponse::Skipped => c.skipped += 1,
                ObservationResponse::Chosen(_) => {
                    c.chosen += 1;
                    c.matching += u32::from(matching);
                    if !assisted {
                        c.unaided_chosen += 1;
                        c.unaided_matching += u32::from(matching);
                    }
                }
            }
        }
        c
    }
}

/// The step of the current presentation, without the accepted set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationView {
    /// Typed options; identical in kind for every answer.
    pub options: Vec<Observation>,
    /// The step is still open: feedback stays hidden until it is settled.
    pub pending: bool,
    /// The recorded response, once settled.
    pub response: Option<ObservationResponse>,
    /// The settled choice is among the observations the analysis names.
    /// Shown only after the feedback; never part of the answer's score.
    pub matching: bool,
}

impl LearningHistory {
    /// Observation responses in persisted order.
    pub fn observation_entries(&self) -> &[ObservationEntry] {
        &self.observations
    }

    /// Descriptive counts of all observation responses.
    pub fn observation_counts(&self) -> ObservationCounts {
        ObservationCounts::tally(
            self.observations
                .iter()
                .map(|e| (e.response, e.matching, e.assisted)),
        )
    }

    /// Append one response; recording the same opportunity again changes nothing.
    pub fn record_observation(&mut self, entry: &ObservationEntry) -> Result<(), LearningError> {
        if self
            .observations
            .iter()
            .any(|e| e.attempt == entry.attempt && e.task == entry.task)
        {
            return Ok(());
        }
        if self.total_stored() >= crate::MAX_LEARNING_EVENTS {
            self.refused = true;
            self.invalidate_exposure();
            return Err(LearningError::Full);
        }
        self.observations.push(entry.clone());
        if let Err(error) = self.validate_observations() {
            self.observations.pop();
            return Err(error);
        }
        Ok(())
    }

    pub(crate) fn validate_observations(&self) -> Result<(), LearningError> {
        if self.total_stored() > crate::MAX_LEARNING_EVENTS {
            return Err(LearningError::TooLarge);
        }
        let mut sets: HashMap<&FocusTask, (Vec<Observation>, Vec<Observation>)> = HashMap::new();
        let mut seen = std::collections::HashSet::new();
        for e in &self.observations {
            let invalid = LearningError::InvalidProvenance;
            if !self
                .attempts
                .iter()
                .any(|a| a.id == e.attempt && matches!(a.kind, AttemptKind::Training { .. }))
            {
                return Err(LearningError::UnknownAttempt);
            }
            if !seen.insert((e.attempt, &e.task)) {
                return Err(LearningError::DuplicateEvent);
            }
            let answer: &FocusEntry = self
                .focus
                .iter()
                .find(|f| {
                    f.attempt == e.attempt
                        && f.task == e.task
                        && matches!(f.action, FocusAction::Answer { .. })
                })
                .ok_or(invalid)?;
            if answer.validation.is_some() || (answer.assisted && !e.assisted) {
                return Err(invalid);
            }
            if !sets.contains_key(&e.task) {
                let position = e
                    .task
                    .resolve()
                    .and_then(|c| c.position().ok())
                    .ok_or(invalid)?;
                sets.insert(
                    &e.task,
                    (
                        position.observation_options(),
                        position.accepted_observations(),
                    ),
                );
            }
            let (options, accepted) = &sets[&e.task];
            let ok = match e.response {
                ObservationResponse::Skipped => !e.matching,
                ObservationResponse::Chosen(o) => {
                    options.contains(&o) && e.matching == accepted.contains(&o)
                }
            };
            if !ok
                || accepted.is_empty()
                || (e.assistance == AssistanceLevel::VisibleAid && !e.assisted)
            {
                return Err(invalid);
            }
        }
        Ok(())
    }
}
