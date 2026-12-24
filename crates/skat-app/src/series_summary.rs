// SPDX-License-Identifier: EUPL-1.2

//! The series summary of recurring mistakes (#745): the labelled moments of the
//! post-game reviews (#735) of the games of one series, grouped by detector
//! and the learner's role. A pattern is shown only from
//! [`MIN_PATTERN_INSTANCES`] instances. Counts say how often the review
//! listed such a decision; they never claim mastery, a cause or a trend.
//! Nothing is analysed here: the moments come from the learning history and
//! each links to a recording of the series.

use serde::{Deserialize, Serialize};
use skat_core::Phase;

use crate::post_game::{DETECTOR_GAP, MomentRole};
use crate::recording::GameRecording;
use crate::series_decision::SeriesDecision;
use crate::strategic::recording_fingerprint;
use crate::training::StoredMistake;

/// Fewest instances a pattern needs to be shown.
pub const MIN_PATTERN_INSTANCES: u32 = 2;

/// One listed decision of a pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatternInstance {
    /// Game number in the series, from 1; the recording the link opens.
    pub game: u32,
    /// Actions applied before the decision: the position in that recording.
    pub actions: u32,
    /// Sampled cost in tenths of a point.
    pub cost_tenths: u32,
}

/// One recurring pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesPattern {
    /// Detector id of the pattern.
    pub detector: String,
    /// The learner's role; none for decisions before the game was played.
    pub role: Option<MomentRole>,
    /// Number of instances (at least [`MIN_PATTERN_INSTANCES`]).
    pub count: u32,
    /// The instances in game order.
    pub instances: Vec<PatternInstance>,
}

/// The recurring patterns of a series.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesMistakes {
    /// Games of the series so far.
    pub games: u32,
    /// Patterns, most frequent first (ties by detector and role).
    pub patterns: Vec<SeriesPattern>,
    /// Bids, Hand or pickup and declarations that were clearly wrong for the
    /// standings (#796), in game order; the recording opens at the decision.
    #[serde(default)]
    pub decisions: Vec<SeriesDecisionItem>,
}

/// One series decision of the summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesDecisionItem {
    /// Game number in the series, from 1; the recording the link opens.
    pub game: u32,
    /// The decision; `actions` is the position in that recording.
    pub decision: SeriesDecision,
}

impl SeriesMistakes {
    /// Groups the labelled moments of `recordings` (the series, in game
    /// order). Moments of other games in the history are ignored.
    pub fn of(history: &crate::LearningHistory, recordings: &[GameRecording]) -> SeriesMistakes {
        let mut patterns: Vec<SeriesPattern> = Vec::new();
        let mut decisions = Vec::new();
        for (index, recording) in recordings.iter().enumerate() {
            let fingerprint = recording_fingerprint(recording);
            let Some(record) = history
                .post_game_records()
                .iter()
                .find(|r| r.recording == fingerprint)
            else {
                continue;
            };
            decisions.extend(record.series.iter().map(|&decision| SeriesDecisionItem {
                game: index as u32 + 1,
                decision,
            }));
            for m in &record.moments {
                let instance = PatternInstance {
                    game: index as u32 + 1,
                    actions: m.actions,
                    cost_tenths: m.cost_tenths,
                };
                match patterns
                    .iter_mut()
                    .find(|p| p.detector == m.detector && p.role == m.role)
                {
                    Some(p) => {
                        p.count += 1;
                        p.instances.push(instance);
                    }
                    None => patterns.push(SeriesPattern {
                        detector: m.detector.clone(),
                        role: m.role,
                        count: 1,
                        instances: vec![instance],
                    }),
                }
            }
        }
        patterns.retain(|p| p.count >= MIN_PATTERN_INSTANCES);
        patterns.sort_by(|a, b| {
            b.count
                .cmp(&a.count)
                .then_with(|| a.detector.cmp(&b.detector))
                .then_with(|| a.role.cmp(&b.role))
        });
        SeriesMistakes {
            games: recordings.len() as u32,
            patterns,
            decisions,
        }
    }
}

/// Narrows the own-mistake drill to one pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MistakeFilter {
    /// Detector id of the pattern.
    pub detector: String,
    /// The learner's role, if the pattern has one.
    pub role: Option<MomentRole>,
}

impl MistakeFilter {
    /// Whether the stored card moment is an instance of the pattern: same
    /// supported model pattern (or none) and same role.
    pub fn matches(&self, m: &StoredMistake) -> bool {
        let detector = m.reason.map_or(DETECTOR_GAP, |r| r.detector_id());
        let role = (m.view.phase == Phase::Spiel)
            .then(|| m.view.declarer.map(|d| d == m.view.seat))
            .flatten()
            .map(|d| {
                if d {
                    MomentRole::Declarer
                } else {
                    MomentRole::Defender
                }
            });
        self.detector == detector && self.role.is_none_or(|r| Some(r) == role)
    }
}
