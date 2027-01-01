// SPDX-License-Identifier: EUPL-1.2

//! The live coach in the session (M5, D-48, D-49): settings, staged hints,
//! the pre-move warning, the note after each own move, the end-of-game
//! debriefing and the lifecycle of coach analyses.
//!
//! The coach analyses only the human's [`PlayerView`] with
//! `skat-analysis` and explains it with `skat-coach`; in God Mode it also
//! receives the real deal as an [`OmniscientView`] and evaluates the
//! options in it, like Mephisto (D-62). Like opponent moves,
//! the analysis runs wherever the frontend wants ([`CoachJob::run`]); the
//! result is accepted only for the position it was computed for. Before
//! the move the view carries [`Hints`]; discard advice is revealed only
//! after an explicit request (D-49).

use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use skat_ai::{Budget, Cancel};
use skat_analysis::null_declarer::{Declarer, Judged, Ranking};
use skat_coach::{
    CardDebrief, Concept, Explanation, Hints, Judgement, LessonContent, Moment, MoveReview, Note,
    Stage, Status, Teaching, Warning, advise_in_series, advise_known, card_debrief, decision_seed,
    hints_for, moments, review,
};
use skat_core::{Action, CardSet, GameResult, OmniscientView, Phase, PlayerView, Seat};

use crate::PrePlayAdvice;
use crate::post_game::{
    BidStep, DETECTOR_GAP, HandFacts, OverbidReview, PostGameItem, PostGameReview,
};

use crate::context::DecisionContext;
use crate::replay_coach::{REPLAY_COACH_SEED, review_budget};

/// How much the coach says on its own (D-08).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoachLevel {
    /// No live explanations, no notes, no debriefing.
    Off,
    /// Hints only when asked for ([`crate::Command::RequestAdvice`]).
    #[default]
    OnRequest,
    /// Shows the situation of important decisions on its own (D-48) when a
    /// supported lesson applies; asking works too.
    Important,
    /// Shows what to think about on its own at every decision with a
    /// supported lesson, and a compact status ([`Advice::NoLesson`]) at
    /// the others.
    EveryMove,
}

impl CoachLevel {
    /// All levels, from silent to talkative.
    pub const ALL: [CoachLevel; 4] = [
        CoachLevel::Off,
        CoachLevel::OnRequest,
        CoachLevel::Important,
        CoachLevel::EveryMove,
    ];
}

/// Coach settings. Changing them never changes the game or the opponents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CoachSettings {
    /// Intervention level.
    pub level: CoachLevel,
    /// Warn before a weak action (D-09: off by default). Independent of the
    /// level; it also works with the level off.
    pub warnings: bool,
    /// Show numerical estimates; without them the frontend shows only the
    /// verbal reasoning and exact facts. Off by default (D-52).
    pub show_figures: bool,
    /// The optional learning focus, chosen by the player only (no
    /// automatic diagnosis). It decides which lesson is shown when several
    /// apply, limits automatic teaching to its lesson and comes first in
    /// the debriefing. Kept for the next game until the player changes it.
    pub focus: Option<Concept>,
}

impl Default for CoachSettings {
    fn default() -> CoachSettings {
        CoachSettings {
            level: CoachLevel::OnRequest,
            warnings: false,
            show_figures: false,
            focus: None,
        }
    }
}

/// What the coach did with a human action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoachEvent {
    /// The action is held until the analysis can check it.
    Checking {
        /// The held action.
        action: Action,
    },
    /// The action is held because it is weak.
    Warned {
        /// The held action.
        action: Action,
    },
    /// The human withdrew the held action; the game is unchanged.
    Withdrawn {
        /// The withdrawn action.
        action: Action,
    },
}

impl CoachResult {
    /// Why this analysis has no outcome, if it has none.
    pub(crate) fn is_pre_play(&self) -> bool {
        self.pre_play.is_some()
    }
    pub(crate) fn failure(&self) -> Option<Unavailable> {
        match &self.pre_play {
            Some(pre) => pre.as_ref().err().copied(),
            None => self.outcome.as_ref().err().copied(),
        }
    }
}

/// Identifies one human decision: game number and actions applied so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct DecisionKey {
    /// Session lineage: 0 for a live series, unique per practice attempt,
    /// so results never cross between sessions at equal positions.
    pub(crate) lineage: u64,
    pub(crate) number: u32,
    pub(crate) actions: usize,
}

/// A coach analysis to compute, possibly on another thread. It holds the
/// human's own view, and the whole deal only in God Mode (D-23, D-62).
#[derive(Clone, Debug)]
pub struct CoachJob {
    key: DecisionKey,
    view: Box<PlayerView>,
    /// The real deal at this decision; only in God Mode.
    all: Option<Box<OmniscientView>>,
    budget: Budget,
    seed: u64,
    review: bool,
    played: Option<Action>,
    experimental: bool,
    /// Compares a pre-play decision with the bidding or declaration advice
    /// (#760) instead of analysing it.
    pre_play: bool,
    /// The public series standing at the decision, for the bidding rating and
    /// the series check of a pre-play comparison (#796); `None` outside a
    /// fixed-length series.
    standing: Option<skat_analysis::series_odds::Standing>,
    /// In a series, the own bidding decisions of the game before a Hand or
    /// pickup decision: where that was advised (#886).
    bidding: Vec<PlayerView>,
}

impl CoachJob {
    /// Diagnostic identity of the analysed input: the permitted view (and the
    /// whole deal only in God Mode), budget, seed and mode, without the
    /// decision key. Equal identities would allow reusing a result.
    #[doc(hidden)]
    pub fn input_identity(&self) -> String {
        format!(
            "{:?}|{:?}|{:?}|{}|{}|{}|{:?}|{:?}",
            self.view,
            self.all,
            self.budget,
            self.seed,
            self.review,
            self.experimental,
            self.played,
            self.standing
        )
    }

    /// The permitted view the job analyses (oracle checks in integration
    /// tests).
    #[doc(hidden)]
    pub fn permitted_view(&self) -> &PlayerView {
        &self.view
    }

    /// Analyses and explains the decision. `cancel` stops the analysis; a
    /// cancelled result is never presented as advice.
    pub fn run(&self, cancel: Option<&Cancel>) -> CoachResult {
        self.run_with_preview(cancel, |_| {})
    }

    /// Reports progress at 200 ms and, if that snapshot was empty, again at the
    /// first completed world. Only the return value is final.
    pub fn run_with_preview(
        &self,
        cancel: Option<&Cancel>,
        mut publish: impl FnMut(CoachResult),
    ) -> CoachResult {
        if self.pre_play
            && let Some(action) = self.played
        {
            return CoachResult {
                permitted_only: true,
                key: self.key,
                budget: self.budget,
                seed: self.seed,
                card_debrief: None,
                kontra_debrief: None,
                null_advice: None,
                null_ranking: None,
                plan: None,
                null_decision: false,
                pre_play: Some(crate::pre_play::compare(
                    &self.view,
                    action,
                    self.budget,
                    self.seed,
                    self.standing.as_ref(),
                    &self.bidding,
                    cancel,
                )),
                outcome: Err(Unavailable::Failed),
            };
        }
        // The deferred review of a discard never compares on fewer deals than
        // the live advice does by default, so both name the same choice.
        let analysis_budget = if self.review {
            review_budget(&self.view, self.budget)
        } else {
            self.budget
        };
        let wrap = |e: Explanation| CoachResult {
            permitted_only: self.all.is_none(),
            key: self.key,
            budget: self.budget,
            seed: self.seed,
            card_debrief: None,
            kontra_debrief: None,
            null_advice: None,
            null_ranking: None,
            plan: None,
            null_decision: self
                .view
                .contract
                .is_some_and(|c| c.game == skat_core::GameType::Null),
            pre_play: None,
            outcome: Ok(Box::new(e)),
        };
        let mut explanation = match &self.all {
            Some(all) => advise_known(&self.view, all, analysis_budget, cancel),
            None if self.experimental => {
                let mut send = |e| publish(wrap(e));
                skat_coach::advise_experimental(
                    &self.view,
                    analysis_budget,
                    self.seed,
                    cancel,
                    if self.review { None } else { Some(&mut send) },
                )
            }
            None => advise_in_series(
                &self.view,
                analysis_budget,
                self.seed,
                self.standing.as_ref(),
                cancel,
            ),
        };
        // Live advice and the review of a played card settle the same card
        // (#881).
        let defends = self.view.declarer != Some(self.view.seat);
        let mut defence = None;
        if let Some(e) = &mut explanation {
            let all = self.all.as_deref();
            skat_coach::play::refine(&self.view, e, all, analysis_budget, self.seed, cancel);
            if defends {
                defence = skat_coach::lead_with_null_defence(
                    &self.view,
                    e,
                    all,
                    analysis_budget,
                    self.seed,
                    cancel,
                )
                .filter(|_| !self.review);
            }
        }
        let card_result = self.played.and_then(|action| {
            let explanation = explanation.as_ref()?;
            let initial = card_debrief(explanation, action, None)?;
            let (Action::Play(chosen), CardDebrief::Better { card: best, .. }) = (action, initial)
            else {
                return Some(initial);
            };
            // Trace work is deliberately bounded separately from the ordinary
            // analysis; an unfinished trace yields an honest unknown reason.
            // Early tricks need more than most: only they are traced twice
            // (#895).
            let traced = |nodes: u64| {
                let budget = Budget {
                    nodes_per_task: self.budget.nodes_per_task.min(nodes),
                    ..self.budget
                };
                let paired = skat_analysis::debrief::sampled_divergences(
                    &self.view, chosen, best, budget, self.seed, cancel,
                );
                (budget, paired)
            };
            let (mut budget, mut paired) = traced(TRACE_NODES);
            if matches!(paired, Err(skat_analysis::debrief::SampleError::Trace(_))) {
                (budget, paired) = traced(LONG_TRACE_NODES);
            }
            let paired = paired.ok();
            let mut judged = card_debrief(explanation, action, paired.as_ref());
            if let Some(CardDebrief::Better { card, reading, .. }) = &mut judged
                && self.all.is_none()
            {
                *reading = skat_analysis::reading::mistake_reading(
                    &self.view, chosen, *card, budget, self.seed, cancel,
                );
            }
            judged
        });
        let kontra_debrief = self.played.and_then(|action| {
            skat_coach::kontra::debrief(&self.view, explanation.as_ref()?, action)
        });
        let null_ranking = (!defends && explanation.is_some())
            .then(|| skat_coach::null_declarer(&self.view, self.all.as_deref(), self.seed, cancel))
            .flatten()
            .map(Box::new);
        // A Null declarer's note and review come from the ranking behind the
        // advice, so all three name the same card.
        let card_result = match (&null_ranking, self.played) {
            (Some(ranking), Some(action)) => skat_coach::null_declarer_debrief(ranking, action),
            _ => card_result,
        };
        let null_advice = defence.or_else(|| {
            let advice = null_ranking.as_ref()?.advice;
            Some(skat_coach::NullAdvice {
                card: advice.card,
                defence: None,
                declarer: Some(advice),
            })
        });
        let plan = explanation
            .as_ref()
            .filter(|e| !self.review && e.status != Status::Cancelled)
            .and_then(|e| {
                let null = null_ranking.as_ref().map(|r| r.advice);
                skat_coach::game_plan::advise(&self.view, e, null, self.seed)
            })
            .map(Box::new);
        let outcome = match explanation {
            Some(e) if e.status == Status::Cancelled => Err(Unavailable::Cancelled),
            Some(e) => Ok(Box::new(e)),
            None => Err(Unavailable::Failed),
        };
        CoachResult {
            permitted_only: self.all.is_none(),
            key: self.key,
            budget: self.budget,
            seed: self.seed,
            card_debrief: card_result,
            kontra_debrief,
            null_advice,
            null_ranking,
            plan,
            null_decision: self
                .view
                .contract
                .is_some_and(|c| c.game == skat_core::GameType::Null),
            pre_play: None,
            outcome,
        }
    }

    /// `true` if this analysis sees every card (God Mode, D-62).
    pub fn sees_all_cards(&self) -> bool {
        self.all.is_some()
    }

    /// Game number and actions of the analysed decision (crate tests only).
    #[cfg(test)]
    pub(crate) fn position(&self) -> (u32, usize) {
        (self.key.number, self.key.actions)
    }

    /// Everything the analysis depends on except the session lineage
    /// (crate tests only).
    #[cfg(test)]
    pub(crate) fn analysis_input(&self) -> String {
        format!(
            "{}|{}|{:?}|{:?}|{:?}|{}|{}|{}",
            self.key.number,
            self.key.actions,
            self.view,
            self.all,
            self.budget,
            self.seed,
            self.review,
            self.experimental
        )
    }

    /// Sampling seed of this analysis (from the coach's own seed stream and
    /// the view, never from a deal seed).
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Work budget of this analysis.
    pub fn budget(&self) -> Budget {
        self.budget
    }

    /// `true` if the decision was already played: the analysis only backs
    /// the note and the debriefing. A job for the current decision should
    /// go first.
    pub fn is_review(&self) -> bool {
        self.review
    }

    /// `true` if both jobs analyse the same decision.
    pub fn same_decision(&self, other: &CoachJob) -> bool {
        self.key == other.key
    }
}

/// A finished coach analysis, to be passed to [`crate::Session::finish_coach`].
#[derive(Clone, Debug, PartialEq)]
pub struct CoachResult {
    permitted_only: bool,
    key: DecisionKey,
    budget: Budget,
    seed: u64,
    card_debrief: Option<CardDebrief>,
    kontra_debrief: Option<skat_coach::kontra::KontraDebrief>,
    null_advice: Option<skat_coach::NullAdvice>,
    /// The ranking of a Null declarer's cards behind the advice, the
    /// warning, the note and the review.
    null_ranking: Option<Box<Ranking>>,
    null_decision: bool,
    /// The plan for the whole game (#833), of a live decision.
    plan: Option<Box<skat_coach::game_plan::PlanAdvice>>,
    /// The comparison of a pre-play decision (#760); only a pre-play job
    /// sets it.
    pre_play: Option<Result<crate::pre_play::PrePlay, Unavailable>>,
    outcome: Result<Box<Explanation>, Unavailable>,
}

impl CoachResult {
    pub(crate) fn permitted_only(&self) -> bool {
        self.permitted_only
    }
    pub(crate) fn guided_key(&self) -> DecisionKey {
        self.key
    }
    pub(crate) fn guided_budget(&self) -> Budget {
        self.budget
    }

    /// Snapshot of ongoing work. Never resolves a warning or a review.
    pub fn is_preview(&self) -> bool {
        self.explanation()
            .is_some_and(|e| e.status == Status::InProgress)
    }

    /// `true` if the analysis was cancelled or failed.
    pub fn is_unavailable(&self) -> bool {
        self.outcome.is_err()
    }

    /// The explanation, if the analysis finished (completely or within
    /// its budget).
    pub fn explanation(&self) -> Option<&Explanation> {
        self.outcome.as_deref().ok()
    }
    /// Test-only disagreeing ranking of real analysis values: guards separation
    /// between model ordering and the frozen heuristic explanation.
    #[cfg(test)]
    pub(crate) fn guided_rank_first(mut self, action: Action) -> Self {
        if let Ok(e) = &mut self.outcome {
            let index = e.options.iter().position(|o| o.action == action).unwrap();
            e.options.swap(0, index);
        }
        self
    }

    /// A failed result for the decision of `job` (crate tests only).
    #[cfg(test)]
    pub(crate) fn failed(job: &CoachJob) -> CoachResult {
        CoachResult {
            permitted_only: job.all.is_none(),
            key: job.key,
            budget: job.budget,
            seed: job.seed,
            card_debrief: None,
            kontra_debrief: None,
            null_advice: None,
            null_ranking: None,
            plan: None,
            null_decision: job
                .view
                .contract
                .is_some_and(|c| c.game == skat_core::GameType::Null),
            pre_play: None,
            outcome: Err(Unavailable::Failed),
        }
    }
}

/// Why there is no advice for the current decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Unavailable {
    /// The analysis was cancelled before it finished; ask again.
    Cancelled,
    /// The analysis could not evaluate this view.
    Failed,
}

/// What the coach shows for the current decision.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Advice {
    /// Nothing to show: no decision of the human, the level is off, or it
    /// was neither requested nor due.
    None,
    /// Requested or due, still being computed.
    Computing,
    /// The hints of the revealed stages.
    Ready(Box<Hints>),
    /// The analysis ran out of its work budget: estimates over the
    /// finished distributions only, no situation reading.
    Provisional(Box<Hints>),
    /// Level "every move", but no supported lesson (of the focus) applies
    /// here: a compact honest status instead of invented hints. Asking
    /// still shows the stages.
    NoLesson,
    /// No advice for this decision.
    Unavailable(Unavailable),
}

/// The requested opening-lead recommendation (#720).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum LeadState {
    /// Not requested for this decision.
    #[default]
    None,
    /// Requested, still being computed.
    Computing,
    /// The coach's answer, from the shared analysis.
    Ready(Box<skat_coach::play::PlayAdvice>),
    /// The analysis was cancelled or failed; ask again.
    Unavailable(Unavailable),
}

impl LeadState {
    fn is_none(&self) -> bool {
        *self == LeadState::None
    }
}

/// The requested plan for the whole game (#833).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum PlanState {
    /// Not requested for this decision.
    #[default]
    None,
    /// Requested, still being computed.
    Computing,
    /// The coach's plan, from the shared analysis.
    Ready(Box<skat_coach::game_plan::PlanAdvice>),
    /// The analysis was cancelled or failed; ask again.
    Unavailable(Unavailable),
}

impl PlanState {
    fn is_none(&self) -> bool {
        *self == PlanState::None
    }
}

/// The requested Kontra or Re advice (#754).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum KontraState {
    /// Not requested for this decision.
    #[default]
    None,
    /// Requested, still being computed.
    Computing,
    /// The coach's answer, from the shared analysis.
    Ready(Box<skat_coach::kontra::KontraAdvice>),
    /// The analysis cannot rank the two calls: no advice is invented.
    Undecided,
    /// The analysis was cancelled or failed; ask again.
    Unavailable(Unavailable),
}

impl KontraState {
    fn is_none(&self) -> bool {
        *self == KontraState::None
    }
}

/// A human action held back by the warning.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Pending {
    /// Waiting for the analysis before the action is checked.
    Checking {
        /// The held action.
        action: Action,
    },
    /// The action is weak; proceed or reconsider.
    Warning {
        /// The held action.
        action: Action,
        /// Why it is weak.
        warning: Box<Warning>,
    },
}

impl Pending {
    /// The held action.
    pub fn action(&self) -> Action {
        match self {
            Pending::Checking { action } | Pending::Warning { action, .. } => *action,
        }
    }
}

/// The human's last own move and the coach's note on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LastMove {
    /// The action played.
    pub action: Action,
    /// The bid value reached when it was played (to name "hold").
    pub bid: u16,
    /// Hand game, once decided (to name announcements).
    pub hand_game: Option<bool>,
    /// The note; `None` while the analysis is still running.
    pub note: Option<Note>,
    /// The lesson of that decision with its evidence, exception and
    /// transfer question (after the move only); `None` without one.
    pub lesson: Option<LessonContent>,
    /// The better choice behind a weaker note (#812).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub better: Option<Action>,
    /// The reason for it, tied to the cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<BetterWhy>,
    /// The clearly located card that made the better card better: the
    /// review's reading mistake, named right after the move (#834).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<skat_coach::CardReading>,
}

/// Why the better choice of a [`LastMove`] is better (#812).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BetterWhy {
    /// The card pattern of the debrief, if one is supported.
    Card(Option<skat_analysis::debrief::Reason>),
    /// The better Drücken and game.
    Discard(Box<skat_analysis::discard_advice::DiscardCandidate>),
    /// The advice of the hand (Hand or pickup, announcement).
    Advice(Box<crate::PrePlayAdvice>),
    /// The Kontra or Re comparison.
    Kontra(Box<skat_coach::kontra::KontraDebrief>),
    /// Own cards, for a bid or an announcement without that advice.
    Hand(HandFacts),
    /// The reason of a Null declarer's advised card.
    Null(Box<Declarer>),
}

/// Whether `note` calls for a better choice.
fn weaker(note: Option<Note>) -> bool {
    matches!(note, Some(Note::SomewhatWeaker | Note::ClearlyWeaker))
}

/// Whether `view` is a Null or Null Ouvert of the seat itself.
fn null_declarer(view: &PlayerView) -> bool {
    view.declarer == Some(view.seat)
        && view
            .contract
            .is_some_and(|c| c.game == skat_core::GameType::Null)
}

/// The judgement of a Null declarer's card follows the ranking behind the
/// advice, not the general comparison, whose lessons could name another card.
pub(crate) fn judge_null(r: &mut MoveReview, e: &Explanation, ranking: &Ranking) {
    let Action::Play(card) = r.chosen.action else {
        return;
    };
    if r.forced {
        return;
    }
    let Some(judged) = ranking.judge(card) else {
        return;
    };
    (r.chosen.judgement, r.chosen.gap) = match judged {
        Judged::Fine if card == ranking.advice.card => (Judgement::Best, 0.0),
        Judged::Fine => (Judgement::Equivalent, 0.0),
        Judged::Unclear => (Judgement::Screened, 0.0),
        Judged::Worse(share) => (
            Judgement::Weak,
            (share * NULL_POINTS).max(skat_coach::WEAK_POINTS),
        ),
    };
    r.chosen.margin = 0.0;
    r.status = Status::Complete;
    r.best = e.option(Action::Play(ranking.advice.card)).cloned();
    r.trap = None;
    r.taught.clear();
    r.lesson = None;
    r.teaching = Teaching::Fallback;
}

/// Search nodes per continuation of a post-play comparison, and for the
/// retry of one that did not finish.
const TRACE_NODES: u64 = 200_000;
const LONG_TRACE_NODES: u64 = 4_000_000;

/// What a lost Null costs the declarer against a won one, in game points.
const NULL_POINTS: f64 = 46.0;

/// Gives a weaker note of `last` its better choice and reason from the
/// review of that decision. Without a clear one the note says so instead.
fn explain(last: &mut LastMove, r: &Reviewed) {
    last.better = None;
    last.why = None;
    last.reading = None;
    if !weaker(last.note) {
        return;
    }
    let found = match r.context.action {
        Action::Play(_) => match r.card_debrief {
            Some(CardDebrief::Better {
                card,
                reason,
                reading,
                null,
                fact,
            }) => {
                last.reading = reading;
                let why = match null {
                    Some(null) => BetterWhy::Null(Box::new(null)),
                    None => BetterWhy::Card(fact.or(reason)),
                };
                Some((Action::Play(card), why))
            }
            _ => None,
        },
        Action::Discard(_) => r.review.discard_advice.as_ref().map(|a| {
            (
                Action::Discard(a.best.cards),
                BetterWhy::Discard(Box::new(a.best.clone())),
            )
        }),
        action @ (Action::Kontra | Action::KeinKontra | Action::Re | Action::KeinRe) => {
            r.kontra_debrief.as_ref().map(|d| {
                let other = match action {
                    Action::Kontra => Action::KeinKontra,
                    Action::KeinKontra => Action::Kontra,
                    Action::Re => Action::KeinRe,
                    _ => Action::Re,
                };
                (other, BetterWhy::Kontra(Box::new(d.clone())))
            })
        }
        action => r
            .review
            .best
            .as_ref()
            .filter(|b| b.action != action)
            .map(|b| {
                let game = match b.action {
                    Action::Announce(a) => Some(a.game),
                    _ => None,
                };
                let facts = HandFacts::of(&r.context.hand, game);
                (b.action, BetterWhy::Hand(facts))
            }),
    };
    match found {
        Some((better, why)) => {
            last.better = Some(better);
            last.why = Some(why);
        }
        None => last.note = Some(Note::Uncertain),
    }
}

/// One primary moment of the debriefing with what the human saw when
/// deciding (issue #47).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DebriefingMoment {
    /// The moment: decision, lesson and the model's reading.
    pub moment: Moment,
    /// The human's view of the table at that decision, taken before the
    /// move; never the final hand or a later fact.
    pub context: DecisionContext,
}

/// The end-of-game debriefing (D-49).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Debriefing {
    /// This many own decisions are still being analysed.
    Computing {
        /// Decisions left.
        remaining: u32,
        /// Already verified moments; selection can change as reviews finish.
        #[serde(default)]
        moments: Vec<DebriefingMoment>,
    },
    /// Zero to three primary moments with a supported lesson, one per
    /// concept, in game order, each with its decision's snapshot.
    Ready(Vec<DebriefingMoment>),
}

/// A Kontra or Re decision of the finished game whose value gap is clear.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KontraReview {
    /// Original decision snapshot.
    pub context: DecisionContext,
    /// The better choice and why.
    pub result: skat_coach::kontra::KontraDebrief,
}

/// The coach's part of the table view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CardReview {
    /// Original decision snapshot.
    pub context: DecisionContext,
    /// Comparison of the played card with the model's best option.
    pub result: CardDebrief,
    /// Actions applied before the decision (its position in the recording).
    #[serde(default)]
    pub actions: usize,
    /// Sampled expected loss of the played card in utility points.
    #[serde(default)]
    pub cost: f64,
}

/// The coach's part of the table view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CoachView {
    /// A weaker discard and the sampled alternative, once the game ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discard_review: Option<skat_coach::DiscardAdvice>,
    /// Current settings.
    pub settings: CoachSettings,
    /// The help action ([`crate::Command::RequestAdvice`]) is possible.
    pub help_available: bool,
    /// Advice is shown and can be put away with
    /// [`crate::Command::SkipAdvice`] until the next decision.
    pub skippable: bool,
    /// Any own card-play decision of a Farbspiel or Grand with a choice of
    /// cards: the card recommendation can be requested
    /// ([`crate::Command::RequestLead`], #720, #744).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lead_available: bool,
    /// The declarer's Farbspiel opening lead: the guided dialogue is not
    /// offered there, the recommendation replaces it (#720).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub opening_lead: bool,
    /// The requested opening-lead recommendation.
    #[serde(default, skip_serializing_if = "LeadState::is_none")]
    pub lead: LeadState,
    /// An own card decision with a plan for the whole game
    /// ([`crate::Command::RequestGamePlan`], #833).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plan_available: bool,
    /// The requested plan.
    #[serde(default, skip_serializing_if = "PlanState::is_none")]
    pub plan: PlanState,
    /// An own Kontra or Re decision: the advice can be requested
    /// ([`crate::Command::RequestKontraAdvice`], #754).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kontra_available: bool,
    /// The requested Kontra or Re advice.
    #[serde(default, skip_serializing_if = "KontraState::is_none")]
    pub kontra: KontraState,
    /// Post-game Kontra and Re decisions with a clear gap (#754).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kontra_reviews: Vec<KontraReview>,
    /// The stage the next [`crate::Command::RequestAdvice`] reveals; `None`
    /// if everything is shown or there is no decision.
    pub next_stage: Option<Stage>,
    /// An analysis for the shown advice is due and not finished.
    pub analysing: bool,
    /// What to show.
    pub advice: Advice,
    /// An action held back by the warning.
    pub pending: Option<Pending>,
    /// The note on the human's last move in this game; once the game is
    /// over, not if that move was forced (it adds nothing to the
    /// debriefing).
    pub last_move: Option<LastMove>,
    /// The debriefing, once the game is over.
    pub debriefing: Option<Debriefing>,
    /// Post-game card comparisons; absent while a game is in progress.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub card_reviews: Vec<CardReview>,
    /// The costliest clear card mistakes of the finished game (#735); absent
    /// while the game runs or while own decisions are still being compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_game: Option<PostGameReview>,
}

impl CoachView {
    /// The view while a quiz question is pending: the settings only. No
    /// hint, note or debriefing can reveal the answer (D-64).
    pub(crate) fn withheld(settings: CoachSettings) -> CoachView {
        CoachView {
            discard_review: None,
            settings,
            help_available: false,
            lead_available: false,
            opening_lead: false,
            lead: LeadState::None,
            plan_available: false,
            plan: PlanState::None,
            kontra_available: false,
            kontra: KontraState::None,
            kontra_reviews: Vec::new(),
            skippable: false,
            next_stage: None,
            analysing: false,
            advice: Advice::None,
            pending: None,
            last_move: None,
            debriefing: None,
            card_reviews: Vec::new(),
            post_game: None,
        }
    }
}

/// An own decision played before its analysis finished.
#[derive(Clone, Debug)]
pub(crate) struct Queued {
    priority: OnceLock<Option<f64>>,
    key: DecisionKey,
    view: Box<PlayerView>,
    all: Option<Box<OmniscientView>>,
    context: Box<DecisionContext>,
    standing: Option<skat_analysis::series_odds::Standing>,
}

/// The review of an own decision with the snapshot taken when it was
/// played.
#[derive(Clone, Debug)]
pub(crate) struct Reviewed {
    pub(crate) key: DecisionKey,
    pub(crate) review: MoveReview,
    pub(crate) context: Box<DecisionContext>,
    pub(crate) card_debrief: Option<CardDebrief>,
    pub(crate) kontra_debrief: Option<skat_coach::kontra::KontraDebrief>,
    /// Full paired discard comparison, including good choices.
    pub(crate) discard_advice: Option<skat_coach::DiscardAdvice>,
    /// The permitted view of a card decision, kept only for the own-mistake
    /// drill (#743).
    pub(crate) view: Option<Box<PlayerView>>,
}

/// The finished comparison of an own pre-play decision (#760).
#[derive(Clone, Debug)]
pub(crate) struct PreReviewed {
    pub(crate) key: DecisionKey,
    /// The permitted view of the decision, kept for the pre-play drills (#797).
    pub(crate) view: Box<PlayerView>,
    pub(crate) context: Box<DecisionContext>,
    pub(crate) pre: crate::pre_play::PrePlay,
}

/// Coach state of a session.
#[derive(Clone, Debug)]
pub(crate) struct CoachState {
    review_model: Option<Arc<skat_nn::NeuralModel>>,
    experimental: bool,
    pub(crate) settings: CoachSettings,
    pub(crate) budget: Budget,
    /// The coach's own seed, from a separate stream of the series seed.
    pub(crate) seed: u64,
    /// The last result, for its decision only.
    pub(crate) cache: Option<CoachResult>,
    preview: Option<CoachResult>,
    /// The decision the human asked about, and the stage asked for.
    pub(crate) requested: Option<(DecisionKey, Stage)>,
    /// The decision at which the human asked for the opening-lead card (#720).
    pub(crate) lead_requested: Option<DecisionKey>,
    pub(crate) plan_requested: Option<DecisionKey>,
    /// The decision at which the human asked for Kontra or Re advice (#754).
    pub(crate) kontra_requested: Option<DecisionKey>,
    /// The decision whose advice the human put away.
    pub(crate) skipped: Option<DecisionKey>,
    /// An action held back.
    pub(crate) pending: Option<Pending>,
    /// Actions the human already confirmed after a warning at this
    /// decision; they are not warned about again.
    pub(crate) acknowledged: Vec<(DecisionKey, Action)>,
    /// Own decisions of this game still to analyse, oldest first.
    pub(crate) queue: Vec<Queued>,
    /// Own bidding, Hand and declaration decisions still to compare (#760).
    pre_queue: Vec<Queued>,
    /// The own bidding decisions of a series game, for the Hand review.
    bidding_views: Vec<(DecisionKey, PlayerView)>,
    /// Reviews of this game's own decisions, each with its snapshot.
    pub(crate) reviews: Vec<Reviewed>,
    /// Finished pre-play comparisons of this game (#760).
    pre_reviews: Vec<PreReviewed>,
    /// Discard comparison the player saw at the move, kept at once so the
    /// debrief shows it before the deferred review finishes (#732).
    live_discard: Option<skat_coach::DiscardAdvice>,
    /// The last own move of this game.
    pub(crate) last_move: Option<(DecisionKey, LastMove)>,
}

impl CoachState {
    pub(crate) fn new(seed: u64, experimental: bool) -> CoachState {
        CoachState {
            review_model: None,
            experimental,
            settings: CoachSettings::default(),
            budget: Budget::INTERACTIVE,
            seed,
            cache: None,
            preview: None,
            requested: None,
            lead_requested: None,
            plan_requested: None,
            kontra_requested: None,
            skipped: None,
            pending: None,
            acknowledged: Vec::new(),
            queue: Vec::new(),
            pre_queue: Vec::new(),
            bidding_views: Vec::new(),
            reviews: Vec::new(),
            pre_reviews: Vec::new(),
            live_discard: None,
            last_move: None,
        }
    }

    /// Forgets the notes, reviews and snapshots of the finished game.
    pub(crate) fn game_changed(&mut self) {
        self.decision_changed();
        self.queue.clear();
        self.pre_queue.clear();
        self.bidding_views.clear();
        self.reviews.clear();
        self.pre_reviews.clear();
        self.live_discard = None;
        self.last_move = None;
    }

    /// Forgets everything tied to a decision (after any action).
    pub(crate) fn decision_changed(&mut self) {
        self.cache = None;
        self.preview = None;
        self.requested = None;
        self.lead_requested = None;
        self.plan_requested = None;
        self.kontra_requested = None;
        self.skipped = None;
        self.pending = None;
        self.acknowledged.clear();
    }

    /// The cached result of `key` with the current budget.
    pub(crate) fn result(&self, key: DecisionKey) -> Option<&CoachResult> {
        self.cache
            .as_ref()
            .filter(|r| r.key == key && r.budget == self.budget)
    }

    /// The finished explanation of `key`, if any.
    pub(crate) fn explanation(&self, key: DecisionKey) -> Option<&Explanation> {
        self.result(key).and_then(|r| r.outcome.as_deref().ok())
    }

    /// Whether the current decision needs an analysis: for the warning,
    /// and with the coach on always, for the note after the move.
    pub(crate) fn wanted(&self, key: DecisionKey) -> bool {
        self.visible(key) || self.settings.level != CoachLevel::Off
    }

    /// Whether the player waits for the analysis: asked for, due by the
    /// level, or needed by the warning.
    fn visible(&self, key: DecisionKey) -> bool {
        self.settings.warnings
            || self.pending.is_some()
            || self.requested.is_some_and(|(k, _)| k == key)
            || self.lead_requested == Some(key)
            || self.plan_requested == Some(key)
            || self.kontra_requested == Some(key)
            || match self.settings.level {
                CoachLevel::Off | CoachLevel::OnRequest => false,
                CoachLevel::Important | CoachLevel::EveryMove => self.skipped != Some(key),
            }
    }

    /// The highest stage the player may see: figures only if shown.
    fn top_stage(&self) -> Stage {
        if self.settings.show_figures {
            Stage::Figures
        } else {
            Stage::Situation
        }
    }

    /// Whether automatic teaching applies at `key`: a supported lesson of
    /// the focus (any, without one) applies before the move. `None` while
    /// the analysis is not there.
    fn teachable(&self, key: DecisionKey) -> Option<bool> {
        self.explanation(key)
            .map(|e| e.teachable(self.settings.focus))
    }

    /// The stage shown for `key`, if any (D-49). Automatic teaching needs a
    /// supported lesson (pedagogical eligibility), separate from the engine's
    /// important mark: with level Important the situation shows up on its
    /// own once the finished analysis marks the decision important and a
    /// lesson applies; with every move the considerations, unless the
    /// finished analysis shows that no lesson applies. Skipped advice stays
    /// away until the next decision or a request.
    fn shown(&self, key: DecisionKey) -> Option<Stage> {
        let requested = self.requested.filter(|(k, _)| *k == key).map(|(_, s)| s);
        let automatic = match self.settings.level {
            CoachLevel::Off => return None,
            _ if self.skipped == Some(key) => None,
            CoachLevel::OnRequest => None,
            CoachLevel::Important => (self.explanation(key).is_some_and(|e| e.important)
                && self.teachable(key) == Some(true))
            .then_some(Stage::Situation),
            CoachLevel::EveryMove => {
                (self.teachable(key) != Some(false)).then_some(Stage::Considerations)
            }
        };
        requested.max(automatic).map(|s| s.min(self.top_stage()))
    }

    /// The stage a request at `key` reveals next.
    pub(crate) fn next_stage(&self, key: DecisionKey) -> Option<Stage> {
        if self
            .explanation(key)
            .is_some_and(|e| e.discard_advice.is_some())
            && !self
                .requested
                .is_some_and(|(requested, _)| requested == key)
        {
            return Some(self.shown(key).unwrap_or(Stage::Considerations));
        }
        match self.shown(key) {
            None => Some(Stage::Considerations),
            Some(s) => s.next().filter(|n| *n <= self.top_stage()),
        }
    }

    /// Records the human's own action at `key` from `view` (before it is
    /// applied), with its snapshot `context`: reviewed now if the analysis
    /// is there, queued otherwise.
    pub(crate) fn record(
        &mut self,
        key: DecisionKey,
        view: &PlayerView,
        all: Option<OmniscientView>,
        context: DecisionContext,
        standing: Option<skat_analysis::series_odds::Standing>,
    ) {
        if self.settings.level == CoachLevel::Off {
            return;
        }
        let action = context.action;
        if standing.is_some()
            && view.phase == skat_core::Phase::Reizen
            && view.legal_actions.len() > 1
        {
            self.bidding_views.push((key, view.clone()));
        }
        if crate::pre_play::is_pre_play(view, action) {
            self.pre_queue.push(Queued {
                priority: OnceLock::new(),
                key,
                view: Box::new(view.clone()),
                all: None,
                context: Box::new(context.clone()),
                standing,
            });
        }
        let context = Box::new(context);
        let mut last = LastMove {
            action,
            bid: view.bid,
            hand_game: view.hand_game,
            note: None,
            lesson: None,
            better: None,
            why: None,
            reading: None,
        };
        // A post-play card comparison needs the actual card, so even a
        // cached pre-play analysis cannot stand in for its review job.
        if (matches!(action, Action::Play(_)) && view.legal_actions.len() > 1)
            || matches!(action, Action::Discard(_))
        {
            if let Some(Ok(explanation)) = self.result(key).map(|r| &r.outcome)
                && let Some(previous) = review(explanation, action)
            {
                if matches!(action, Action::Discard(_)) {
                    self.live_discard = previous.discard_advice.clone();
                }
                // A weaker move is only judged with its better choice,
                // which the review after the move finds.
                if !null_declarer(view) {
                    last.note = Some(previous.note()).filter(|n| !weaker(Some(*n)));
                    last.lesson = previous
                        .lesson_for(self.settings.focus)
                        .map(|t| t.content.clone());
                }
            }
            self.queue.push(Queued {
                priority: OnceLock::new(),
                key,
                view: Box::new(view.clone()),
                all: None,
                context,
                standing,
            });
            self.last_move = Some((key, last));
            return;
        }
        match self.result(key).map(|r| r.outcome.clone()) {
            Some(Ok(e)) => {
                if let Some((note, lesson)) = self.store_review(
                    key,
                    &e,
                    context,
                    (None, None),
                    skat_coach::kontra::debrief(view, &e, action),
                    skat_coach::kontra::is_requestable(view).then(|| Box::new(view.clone())),
                ) {
                    last.note = Some(note);
                    last.lesson = lesson;
                    if let Some(r) = self.reviews.last() {
                        explain(&mut last, r);
                    }
                }
            }
            Some(Err(Unavailable::Failed)) => last.note = Some(Note::Uncertain),
            // Cancelled or still running: analysed again after the move.
            Some(Err(Unavailable::Cancelled)) | None => self.queue.push(Queued {
                priority: OnceLock::new(),
                key,
                view: Box::new(view.clone()),
                all: all.map(Box::new),
                context,
                standing,
            }),
        }
        self.last_move = Some((key, last));
    }

    /// Stores the review of the action of `context`, with that snapshot;
    /// its note and lesson.
    fn store_review(
        &mut self,
        key: DecisionKey,
        e: &Explanation,
        context: Box<DecisionContext>,
        (card_debrief, null): (Option<CardDebrief>, Option<&Ranking>),
        kontra_debrief: Option<skat_coach::kontra::KontraDebrief>,
        view: Option<Box<PlayerView>>,
    ) -> Option<(Note, Option<LessonContent>)> {
        let mut r = review(e, context.action)?;
        if let Some(ranking) = null {
            judge_null(&mut r, e, ranking);
        }
        let lesson = r.lesson_for(self.settings.focus).map(|t| t.content.clone());
        let out = (r.note(), lesson);
        self.reviews.push(Reviewed {
            key,
            review: r,
            context,
            card_debrief,
            kontra_debrief,
            discard_advice: e.discard_advice.clone(),
            view,
        });
        Some(out)
    }

    /// The finished move reviews (crate tests only).
    #[cfg(test)]
    pub(crate) fn reviews(&self) -> &[Reviewed] {
        &self.reviews
    }

    /// The analyses still due for the decision at `actions`: its review and
    /// its pre-play comparison (recording review, #850).
    pub(crate) fn jobs_at(&self, actions: usize) -> Vec<CoachJob> {
        let review = self.queue.iter().find(|q| q.key.actions == actions);
        let review = review.map(|q| {
            let mut job = self.job(q.key, (*q.view).clone(), None, q.standing);
            job.review = true;
            job.played = Some(q.context.action);
            job
        });
        let compared = self.pre_queue.iter().find(|q| q.key.actions == actions);
        review
            .into_iter()
            .chain(compared.map(|q| self.compare_job(q)))
            .collect()
    }

    fn compare_job(&self, q: &Queued) -> CoachJob {
        let mut job = self.job(q.key, (*q.view).clone(), None, q.standing);
        job.review = true;
        job.pre_play = true;
        if q.view.phase == skat_core::Phase::SkatAufnahme {
            job.bidding = self
                .bidding_views
                .iter()
                .filter(|(key, _)| {
                    (key.lineage, key.number) == (q.key.lineage, q.key.number)
                        && key.actions < q.key.actions
                })
                .map(|(_, view)| view.clone())
                .collect();
        }
        job.played = Some(q.context.action);
        job
    }

    /// Drops the queued card reviews, so that a test of the pre-play
    /// comparisons does not analyse ten tricks first (crate tests only).
    #[cfg(test)]
    pub(crate) fn drop_card_reviews(&mut self) {
        self.queue.clear();
    }

    /// Number of own decisions still to analyse (crate tests only).
    #[cfg(test)]
    pub(crate) fn queue_len(&self) -> usize {
        self.queue.len()
    }

    /// The next queued review: FIFO by default, learned priority when selected.
    pub(crate) fn review_job(&self) -> Option<CoachJob> {
        // Off shows no note or debriefing: queued work waits, unspent, until
        // the coach is turned on again; the next game still drops it.
        if self.settings.level == CoachLevel::Off {
            return None;
        }
        let q = match &self.review_model {
            None => self.queue.first()?,
            Some(model) => {
                // Unknown/unsupported estimates go first, in FIFO order. No
                // confidence threshold may silently discard a decision.
                let priority = |q: &Queued| {
                    *q.priority.get_or_init(|| {
                        if q.all.is_some() {
                            return None;
                        }
                        model.review_priority(&q.view, q.context.action).ok()
                    })
                };
                self.queue
                    .iter()
                    .enumerate()
                    .max_by(|(ai, a), (bi, b)| {
                        let score = |q| priority(q).unwrap_or(f64::INFINITY);
                        score(a).total_cmp(&score(b)).then_with(|| bi.cmp(ai))
                    })?
                    .1
            }
        };
        let mut job = self.job(
            q.key,
            (*q.view).clone(),
            q.all.as_deref().cloned(),
            q.standing,
        );
        job.review = true;
        job.played = Some(q.context.action);
        Some(job)
    }

    /// The next own bidding, Hand or declaration decision to compare with the
    /// advice (#760): a separate lane after the card reviews, so the review
    /// queue of card, bidding and discard decisions keeps its contract.
    pub(crate) fn pre_play_job(&self) -> Option<CoachJob> {
        if self.settings.level == CoachLevel::Off || !self.queue.is_empty() {
            return None;
        }
        self.pre_queue.first().map(|q| self.compare_job(q))
    }

    /// Changing the ordering model invalidates only its priority cache. All
    /// explanations still come from ordinary analysis and remain valid.
    pub(crate) fn set_review_model(&mut self, model: Option<Arc<skat_nn::NeuralModel>>) {
        if self.review_model.as_ref().map(|m| m.sha256()) == model.as_ref().map(|m| m.sha256()) {
            return;
        }
        self.review_model = model;
        for q in &mut self.queue {
            q.priority = OnceLock::new();
        }
    }

    pub(crate) fn review_model_enabled(&self) -> bool {
        self.review_model.is_some()
    }

    /// Accepts a result for a queued decision; `false` if it belongs to
    /// none of them. A cancelled one stays queued.
    pub(crate) fn accept_review(&mut self, result: &CoachResult) -> bool {
        if result.budget != self.budget {
            return false;
        }
        if let Some(pre) = &result.pre_play {
            let Some(i) = self.pre_queue.iter().position(|q| q.key == result.key) else {
                return false;
            };
            match pre {
                Err(Unavailable::Cancelled) => {}
                Err(Unavailable::Failed) => {
                    self.pre_queue.remove(i);
                }
                Ok(pre) => {
                    let q = self.pre_queue.remove(i);
                    // The advice of the hand judges Hand and announcement in
                    // the review too: the note agrees with it.
                    if let Some((k, last)) = &mut self.last_move
                        && *k == result.key
                    {
                        match pre.comparison {
                            crate::pre_play::Comparison::Clear(_) => {
                                last.note = Some(Note::ClearlyWeaker);
                                last.better = Some(crate::pre_play::better_action(
                                    q.context.action,
                                    &pre.advice,
                                ));
                                last.why = Some(BetterWhy::Advice(Box::new(pre.advice.clone())));
                            }
                            crate::pre_play::Comparison::Fine if weaker(last.note) => {
                                last.note = Some(Note::Uncertain);
                                last.better = None;
                                last.why = None;
                            }
                            _ => {}
                        }
                    }
                    self.pre_reviews.push(PreReviewed {
                        key: q.key,
                        view: q.view,
                        context: q.context,
                        pre: pre.clone(),
                    });
                }
            }
            return true;
        }
        let Some(i) = self.queue.iter().position(|q| q.key == result.key) else {
            return false;
        };
        let (note, lesson) = match &result.outcome {
            Err(Unavailable::Cancelled) => return true,
            Err(Unavailable::Failed) => {
                self.queue.remove(i);
                (Note::Uncertain, None)
            }
            Ok(e) => {
                let q = self.queue.remove(i);
                self.store_review(
                    q.key,
                    e,
                    q.context,
                    (result.card_debrief, result.null_ranking.as_deref()),
                    result.kontra_debrief.clone(),
                    Some(q.view),
                )
                .unwrap_or((Note::Uncertain, None))
            }
        };
        if let Some((k, last)) = &mut self.last_move
            && *k == result.key
        {
            last.note = Some(note);
            last.lesson = lesson;
            match self.reviews.last().filter(|r| r.key == result.key) {
                Some(r) => explain(last, r),
                None => {
                    last.better = None;
                    last.why = None;
                }
            }
        }
        true
    }

    /// The weaker card plays of this game the debrief found a better card for,
    /// each with the permitted view it was played from (#743), in game order.
    pub(crate) fn mistakes(&self) -> Vec<crate::StoredMistake> {
        let mut found: Vec<(usize, crate::StoredMistake)> = self
            .reviews
            .iter()
            .filter_map(|r| {
                let Some(CardDebrief::Better { card, reason, .. }) = r.card_debrief else {
                    return None;
                };
                let Action::Play(chosen) = r.context.action else {
                    return None;
                };
                let view = r.view.as_deref()?;
                Some((
                    r.key.actions,
                    crate::StoredMistake::new(view, chosen, card, reason)?,
                ))
            })
            .collect();
        found.sort_by_key(|(index, _)| *index);
        found.into_iter().map(|(_, m)| m).collect()
    }

    /// The own pre-play decisions of the finished game with a clear gap, as
    /// positions for the pre-play drills (#797): the listed bidding, Hand,
    /// declaration and discard items of the post-game review and the Kontra
    /// decisions with a clear gap, each with the permitted view it was
    /// decided from. Empty while the coach is off or the review is incomplete.
    pub(crate) fn pre_moments(&self) -> Vec<crate::PreMoment> {
        if !self.post_game_ready() {
            return Vec::new();
        }
        self.reviewed_pre_moments()
    }

    /// [`Self::pre_moments`] of what was compared so far (recording review).
    pub(crate) fn reviewed_pre_moments(&self) -> Vec<crate::PreMoment> {
        use crate::training::{discard_moment, kontra_moment_of_debrief, post_game_moment};
        let mut found = Vec::new();
        for item in self.post_game().items {
            let pre = self
                .pre_reviews
                .iter()
                .find(|r| r.key.actions == item.actions);
            let review = self.reviews.iter().find(|r| r.key.actions == item.actions);
            // A choice advised for the standings teaches no single-game drill.
            let for_standings = match &item.advice {
                Some(crate::PrePlayAdvice::Bidding(a)) => a.series.is_some(),
                Some(crate::PrePlayAdvice::Declaration(a)) => a.series.is_some(),
                None => false,
            };
            if for_standings {
                continue;
            }
            let moment = match (&item.advice, item.discard.as_ref()) {
                (Some(advice), _) => pre.and_then(|r| post_game_moment(&item, advice, &r.view)),
                (None, Some(_)) => review.and_then(|r| {
                    let Action::Discard(chosen) = r.context.action else {
                        return None;
                    };
                    discard_moment(r.view.as_deref()?, r.discard_advice.as_ref()?, Some(chosen))
                }),
                _ => None,
            };
            found.extend(moment);
        }
        for r in &self.reviews {
            if let (Some(d), Some(view)) = (&r.kontra_debrief, r.view.as_deref())
                && let Some(m) = kontra_moment_of_debrief(view, d)
            {
                found.push(m);
            }
        }
        found
    }

    /// The debriefing of a finished game.
    fn debriefing(&self) -> Debriefing {
        if !self.queue.is_empty() {
            return Debriefing::Computing {
                remaining: self.queue.len() as u32,
                moments: self.reviewed_moments(),
            };
        }
        Debriefing::Ready(self.reviewed_moments())
    }

    /// Whether the post-game review is complete: the coach is on and every
    /// own decision of the finished game has been processed.
    pub(crate) fn post_game_ready(&self) -> bool {
        self.settings.level != CoachLevel::Off && self.queue.is_empty() && self.pre_queue.is_empty()
    }

    /// The Kontra and Re decisions of the game, in game order.
    pub(crate) fn kontra_reviews(&self) -> Vec<KontraReview> {
        let mut reviews: Vec<_> = self
            .reviews
            .iter()
            .filter_map(|r| {
                r.kontra_debrief.clone().map(|result| {
                    (
                        r.key.actions,
                        KontraReview {
                            context: (*r.context).clone(),
                            result,
                        },
                    )
                })
            })
            .collect();
        reviews.sort_by_key(|(index, _)| *index);
        reviews.into_iter().map(|(_, review)| review).collect()
    }

    /// The costliest clear gaps among the finished comparisons.
    pub(crate) fn post_game(&self) -> PostGameReview {
        let (clear, analysed) = self.compared();
        PostGameReview::select(clear, analysed)
    }

    /// Every clear mistake of the finished game, Kontra decisions included,
    /// for the game log (#867).
    pub(crate) fn logged_review(&self) -> crate::LoggedReview {
        let (clear, mut judged) = self.compared();
        let mut mistakes: Vec<_> = clear
            .iter()
            .map(|i| crate::LoggedMistake {
                detector: i.detector.clone(),
                role: crate::MomentRole::of(i.context.declarer),
                cost_tenths: (i.cost * 10.0).round().max(0.0) as u32,
            })
            .collect();
        for r in &self.reviews {
            if let Some(d) = &r.kontra_debrief {
                judged += 1;
                mistakes.push(crate::LoggedMistake {
                    detector: crate::DETECTOR_KONTRA.to_owned(),
                    role: crate::MomentRole::of(r.context.declarer),
                    // Game points at stake; a defender counts half (as the
                    // other items' costs).
                    cost_tenths: d.points_with.abs_diff(d.points_without)
                        * if d.declarer { 10 } else { 5 },
                });
            }
        }
        crate::LoggedReview {
            detector_version: crate::DETECTOR_VERSION,
            judged,
            mistakes,
        }
    }

    /// All clear gaps among the finished comparisons and how many own
    /// decisions were judged.
    fn compared(&self) -> (Vec<PostGameItem>, u32) {
        let mut analysed = 0;
        let mut clear = Vec::new();
        for r in &self.reviews {
            if let Action::Discard(chosen) = r.context.action
                && let Some(advice) = &r.discard_advice
                && advice.best.effective_samples >= 20.0
                && let Some((_, score)) = advice.pairs.iter().find(|(pair, _)| *pair == chosen)
                && let Some((_, Some(margin))) =
                    advice.pair_margins.iter().find(|(pair, _)| *pair == chosen)
            {
                analysed += 1;
                let cost = advice.best.mean - score;
                if cost >= skat_coach::WEAK_POINTS && cost > *margin && chosen != advice.best.cards
                {
                    let hand: CardSet = r.context.hand.iter().copied().collect();
                    clear.push(PostGameItem {
                        actions: r.key.actions,
                        context: (*r.context).clone(),
                        better: None,
                        discard: Some(advice.best.clone()),
                        alternative: None,
                        bid_reason: None,
                        facts: None,
                        advice: None,
                        reason: None,
                        fact: None,
                        reading: None,
                        null: None,
                        // Name only what the learner's pair lacks. It was
                        // made from the hand with the Skat picked up.
                        detector: advice
                            .best
                            .reasons
                            .iter()
                            .find(|reason| reason.missed_by(hand, chosen, advice.best.game))
                            .map_or("discard-gap", |r| r.detector_id())
                            .to_owned(),
                        cost,
                        theme: None,
                    });
                }
            }
            if r.context.phase == skat_core::Phase::Reizen && !r.review.forced {
                let basis = r.review.basis;
                // The bidding estimate has a fixed size (D-80): it is reliable
                // when complete; the gap still has to beat its uncertainty.
                let reliable = r.review.status == Status::Complete
                    && !basis.known
                    && basis.finished == basis.planned;
                // Where the series standing decides, no option has a value: the
                // decision was still analysed, and counts like any other.
                if reliable {
                    analysed += 1;
                    let chosen = &r.review.chosen;
                    if chosen.judgement == Judgement::Weak
                        && chosen.gap >= skat_coach::WEAK_POINTS
                        && chosen.gap > chosen.margin
                        && let Some(best) = &r.review.best
                        && best.action != r.context.action
                    {
                        clear.push(PostGameItem {
                            actions: r.key.actions,
                            context: (*r.context).clone(),
                            better: None,
                            discard: None,
                            alternative: Some(best.action),
                            bid_reason: chosen
                                .reasons
                                .iter()
                                .find(|r| {
                                    matches!(
                                        r,
                                        skat_coach::Reason::Points { .. }
                                            | skat_coach::Reason::WinChance { .. }
                                            | skat_coach::Reason::ThrownIn { .. }
                                    )
                                })
                                .copied(),
                            facts: Some(HandFacts::of(&r.context.hand, None)),
                            advice: None,
                            reason: None,
                            fact: None,
                            reading: None,
                            null: None,
                            detector: "bidding-gap".to_owned(),
                            cost: chosen.gap,
                            theme: None,
                        });
                    }
                }
            }
            // A choice of the best card has no debrief but was compared.
            if matches!(r.context.action, Action::Play(_))
                && !r.review.forced
                && r.card_debrief != Some(CardDebrief::Unclear)
            {
                analysed += 1;
            }
            let Some(CardDebrief::Better {
                card,
                reason,
                reading,
                null,
                fact,
            }) = r.card_debrief
            else {
                continue;
            };
            clear.push(PostGameItem {
                actions: r.key.actions,
                context: (*r.context).clone(),
                better: Some(card),
                discard: None,
                alternative: None,
                bid_reason: None,
                facts: None,
                advice: None,
                reason,
                fact,
                reading,
                null,
                detector: reason.map_or(DETECTOR_GAP, |r| r.detector_id()).to_owned(),
                cost: r.review.chosen.gap,
                theme: None,
            });
        }
        self.add_pre_play(&mut clear, &mut analysed);
        (clear, analysed)
    }

    /// [`Self::post_game`] of a game that ended with `result`, the player
    /// sitting at `seat`: an overbid loss names the bidding step (#889).
    pub(crate) fn post_game_of(&self, result: Option<&GameResult>, seat: Seat) -> PostGameReview {
        let mut review = self.post_game();
        let mut steps: Vec<BidStep> = self
            .pre_reviews
            .iter()
            .filter_map(|r| {
                let PrePlayAdvice::Bidding(advice) = &r.pre.advice else {
                    return None;
                };
                let value = match (r.context.phase, r.context.action) {
                    (Phase::Reizen, Action::Bid(value)) => value,
                    (Phase::Reizen, Action::Hold) => r.context.bid,
                    _ => return None,
                };
                Some(BidStep {
                    actions: r.key.actions,
                    value,
                    limit: advice.limit,
                    game: advice.game,
                })
            })
            .collect();
        steps.sort_by_key(|s| s.actions);
        review.overbid =
            result.and_then(|result| OverbidReview::of(result, seat, steps.into_iter()));
        review
    }

    /// The own decisions clearly wrong for the series standings (#796).
    pub(crate) fn series_decisions(&self) -> Vec<crate::SeriesDecision> {
        let mut found: Vec<_> = self
            .pre_reviews
            .iter()
            .filter_map(|r| r.pre.series.map(|f| f.at(r.key.actions as u32)))
            .collect();
        found.sort_by_key(|d| d.actions);
        found
    }

    /// Adds the pre-play comparisons (#760): the advice of the hand explains a
    /// clear bidding gap; a clear Hand or declaration gap is listed itself.
    fn add_pre_play(&self, clear: &mut Vec<PostGameItem>, analysed: &mut u32) {
        use crate::pre_play::{Comparison, PrePlayAdvice, better_action, bid_detector, detector};
        for r in &self.pre_reviews {
            let ctx = &r.context;
            match (&r.pre.comparison, &r.pre.advice) {
                (Comparison::Fine, _) => *analysed += 1,
                (Comparison::Clear(cost), advice) => {
                    *analysed += 1;
                    clear.push(PostGameItem {
                        actions: r.key.actions,
                        context: (**ctx).clone(),
                        better: None,
                        discard: None,
                        alternative: Some(better_action(ctx.action, advice)),
                        bid_reason: None,
                        facts: None,
                        advice: Some(advice.clone()),
                        reason: None,
                        fact: None,
                        reading: None,
                        null: None,
                        detector: detector(ctx.action, advice).to_owned(),
                        cost: *cost,
                        theme: None,
                    });
                }
                (Comparison::Deferred, PrePlayAdvice::Bidding(advice)) => {
                    if let Some(item) = clear.iter_mut().find(|i| {
                        i.actions == r.key.actions
                            && i.detector == "bidding-gap"
                            && i.alternative.is_some()
                    }) && let Some(id) = bid_detector(
                        ctx.action,
                        ctx.bid,
                        item.alternative.unwrap_or(ctx.action),
                        advice,
                    ) {
                        item.detector = id.to_owned();
                        item.advice = Some(r.pre.advice.clone());
                    }
                }
                _ => {}
            }
        }
    }

    fn reviewed_moments(&self) -> Vec<DebriefingMoment> {
        let mut reviewed: Vec<&Reviewed> = self.reviews.iter().collect();
        reviewed.sort_by_key(|r| r.key.actions);
        let reviews: Vec<MoveReview> = reviewed.iter().map(|r| r.review.clone()).collect();
        // Each moment keeps the snapshot of its own decision, matched by
        // its position in `reviews`.
        moments(&reviews, self.settings.focus)
            .into_iter()
            .map(|moment| DebriefingMoment {
                context: (*reviewed[moment.index].context).clone(),
                moment,
            })
            .collect()
    }

    pub(crate) fn job(
        &self,
        key: DecisionKey,
        view: PlayerView,
        all: Option<OmniscientView>,
        standing: Option<skat_analysis::series_odds::Standing>,
    ) -> CoachJob {
        CoachJob {
            key,
            // From the permitted view alone, so live advice, the post-game
            // review and the review of a recording or an entered game of the
            // same decision agree (#850).
            seed: decision_seed(REPLAY_COACH_SEED, &view),
            experimental: self.experimental && view.phase == skat_core::Phase::Spiel,
            view: Box::new(view),
            all: all.map(Box::new),
            budget: self.budget,
            review: false,
            played: None,
            pre_play: false,
            standing,
            bidding: Vec::new(),
        }
    }

    pub(crate) fn accept_preview(&mut self, key: DecisionKey, result: CoachResult) -> bool {
        if result.key != key || result.budget != self.budget || self.result(key).is_some() {
            return false;
        }
        self.preview = Some(result);
        true
    }

    /// Accepts `result` if it belongs to `key` and the current budget.
    pub(crate) fn accept(&mut self, key: DecisionKey, result: CoachResult) -> bool {
        if result.key != key || result.budget != self.budget {
            return false;
        }
        self.cache = Some(result);
        true
    }

    /// The coach part of the view: `key` is the human's current decision
    /// (`None`: none); `game_over` adds the debriefing.
    pub(crate) fn view(
        &self,
        key: Option<DecisionKey>,
        game_over: bool,
        player: &PlayerView,
    ) -> CoachView {
        let on = self.settings.level != CoachLevel::Off;
        let mut view = CoachView {
            discard_review: (on && game_over)
                .then(|| {
                    self.reviews
                        .iter()
                        .find_map(|r| r.review.discard_advice.clone())
                        .or_else(|| self.live_discard.clone())
                })
                .flatten(),
            settings: self.settings,
            help_available: false,
            skippable: false,
            next_stage: None,
            analysing: false,
            advice: Advice::None,
            pending: None,
            lead_available: false,
            opening_lead: false,
            lead: LeadState::None,
            plan_available: false,
            plan: PlanState::None,
            kontra_available: false,
            kontra: KontraState::None,
            kontra_reviews: if on && game_over {
                self.kontra_reviews()
            } else {
                Vec::new()
            },
            last_move: self
                .last_move
                .as_ref()
                .filter(|(_, m)| on && !(game_over && m.note == Some(Note::Forced)))
                .map(|(_, m)| m.clone()),
            debriefing: (on && game_over).then(|| self.debriefing()),
            card_reviews: if on && game_over {
                let mut reviews: Vec<_> = self
                    .reviews
                    .iter()
                    .filter_map(|r| {
                        r.card_debrief.map(|result| CardReview {
                            context: (*r.context).clone(),
                            result,
                            actions: r.key.actions,
                            cost: r.review.chosen.gap,
                        })
                    })
                    .collect();
                reviews.sort_by_key(|r| r.actions);
                reviews
            } else {
                Vec::new()
            },
            post_game: (on && game_over && self.post_game_ready())
                .then(|| self.post_game_of(player.result.as_ref(), player.seat)),
        };
        let Some(key) = key else {
            return view;
        };
        let result = self.result(key);
        view.analysing = self.visible(key) && result.is_none();
        let focus = self.settings.focus;
        view.advice = match self.shown(key) {
            None if self.settings.level == CoachLevel::EveryMove
                && self.skipped != Some(key)
                && self.teachable(key) == Some(false) =>
            {
                Advice::NoLesson
            }
            None => Advice::None,
            Some(stage) => match result
                .or_else(|| {
                    self.preview
                        .as_ref()
                        .filter(|r| r.key == key && r.budget == self.budget)
                })
                .map(|r| &r.outcome)
            {
                None => Advice::Computing,
                Some(Ok(e)) if e.complete() => Advice::Ready(Box::new(hints_for(e, stage, focus))),
                Some(Ok(e)) => Advice::Provisional(Box::new(hints_for(e, stage, focus))),
                Some(Err(reason)) => Advice::Unavailable(*reason),
            },
        };
        // Automatic staged hints keep the recommendation hidden until the
        // player explicitly asks for advice at this decision.
        if !self
            .requested
            .is_some_and(|(requested, _)| requested == key)
        {
            match &mut view.advice {
                Advice::Ready(hints) | Advice::Provisional(hints) => hints.discard_advice = None,
                _ => {}
            }
        } else if let Some(result) = result.filter(|r| r.null_decision) {
            match &mut view.advice {
                Advice::Ready(hints) | Advice::Provisional(hints) => {
                    hints.null_advice = result.null_advice;
                    hints.null_unclear = result.null_advice.is_none();
                }
                _ => {}
            }
        }
        view.help_available = on;
        view.lead_available = on && skat_coach::play::is_requestable(player);
        view.opening_lead = skat_coach::play::is_opening_lead(player);
        if view.lead_available && self.lead_requested == Some(key) {
            let outcome = result.or_else(|| {
                self.preview
                    .as_ref()
                    .filter(|r| r.key == key && r.budget == self.budget)
            });
            view.lead = match outcome.map(|r| &r.outcome) {
                None => LeadState::Computing,
                Some(Err(reason)) => LeadState::Unavailable(*reason),
                Some(Ok(e)) => match skat_coach::play::recommend(player, e) {
                    Some(advice) => LeadState::Ready(Box::new(advice)),
                    None => LeadState::Computing,
                },
            };
        }
        view.plan_available = on && skat_coach::game_plan::is_requestable(player);
        if view.plan_available && self.plan_requested == Some(key) {
            view.plan = match result {
                None => PlanState::Computing,
                Some(r) => match (&r.outcome, &r.plan) {
                    (Err(reason), _) => PlanState::Unavailable(*reason),
                    (Ok(_), Some(plan)) => PlanState::Ready(plan.clone()),
                    (Ok(_), None) => PlanState::Unavailable(Unavailable::Failed),
                },
            };
        }
        view.kontra_available = on && skat_coach::kontra::is_requestable(player);
        if view.kontra_available && self.kontra_requested == Some(key) {
            let outcome = result.or_else(|| {
                self.preview
                    .as_ref()
                    .filter(|r| r.key == key && r.budget == self.budget)
            });
            view.kontra = match outcome.map(|r| &r.outcome) {
                None => KontraState::Computing,
                Some(Err(reason)) => KontraState::Unavailable(*reason),
                Some(Ok(e)) => match skat_coach::kontra::advise(player, e) {
                    Some(advice) => KontraState::Ready(Box::new(advice)),
                    None if e.status == skat_coach::Status::Complete
                        || e.status == skat_coach::Status::BudgetExhausted =>
                    {
                        KontraState::Undecided
                    }
                    None => KontraState::Computing,
                },
            };
        }
        view.skippable = on
            && (view.advice != Advice::None
                || view.lead != LeadState::None
                || view.plan != PlanState::None
                || view.kontra != KontraState::None);
        view.next_stage = self.next_stage(key).filter(|_| on);
        view.pending = self.pending.clone();
        view
    }

    /// The warning before `action` at `key`, if the finished analysis
    /// judges it weak and the human has not confirmed it already.
    pub(crate) fn warning(&self, key: DecisionKey, action: Action) -> Option<Warning> {
        if self.acknowledged.contains(&(key, action)) {
            return None;
        }
        // Never a warning against a card as good as the Null advice.
        if let Action::Play(card) = action
            && let Some(ranking) = self.result(key).and_then(|r| r.null_ranking.as_deref())
            && ranking.judge(card) == Some(Judged::Fine)
        {
            return None;
        }
        self.explanation(key)?.warning(action)
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use crate::{Command, Session, SessionConfig};

    #[test]
    fn preview_cannot_finish_a_warning_or_replace_a_final_result() {
        let mut session = Session::new(SessionConfig::default());
        session.run_opponents();
        session.set_coach_budget(Budget {
            samples: 2,
            nodes_per_task: 20,
        });
        session
            .execute(Command::SetCoach(CoachSettings {
                warnings: true,
                ..CoachSettings::default()
            }))
            .unwrap();
        session.execute(Command::RequestAdvice).unwrap();
        let job = session.coach_job().unwrap();
        let action = session.view().legal_actions[0];
        session.execute(Command::Act(action)).unwrap();
        let result = job.run(None);
        let mut preview = result.clone();
        preview.outcome.as_mut().unwrap().status = Status::InProgress;
        session.finish_coach(preview.clone()).unwrap();
        let view = session.view().coach;
        assert!(matches!(view.advice, Advice::Provisional(_)));
        assert!(matches!(view.pending, Some(Pending::Checking { .. })));
        assert!(session.coach_result().is_none());
        assert!(session.coach_job().unwrap().same_decision(&job));
        session.finish_coach(result).unwrap();
        assert!(session.finish_coach(preview).is_err());
    }
}
