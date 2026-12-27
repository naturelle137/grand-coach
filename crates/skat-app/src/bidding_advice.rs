// SPDX-License-Identifier: EUPL-1.2

//! On-request bidding advice for the human's own ten cards (#731, D-80), at
//! "Hand or pickup" (#860) and declaration advice at the Ansage (#741). The
//! player asks at a Reizen, pickup or Ansage decision; the analysis runs wherever the frontend wants
//! ([`BiddingAdviceJob::run`]) and sees the permitted view only, in God Mode
//! too. It is independent of the coach level and never plays, bids or
//! announces.

use serde::{Deserialize, Serialize};
use skat_analysis::declaration_plan::coach_plan;
use skat_analysis::hand_plan::{PlanError, evaluate_bidding};
use skat_analysis::{Budget, Cancel};
use skat_coach::bidding::{BiddingAdvice, advise_in_series, advise_pickup};
use skat_coach::declaration::{DeclarationAdvice, advise_in_series as advise_declaration};
use skat_coach::series::Standing;
use skat_core::{Phase, PlayerView};

use crate::coach::{DecisionKey, Unavailable};

/// Distributions the declaration advice samples at most. The bidding advice
/// has its own fixed estimate ([`evaluate_bidding`]).
pub const BIDDING_SAMPLES: u32 = 16;

/// Seed stream of the advice in a fixed-length series.
const SERIES_STREAM: u64 = 0x7365_7269_6573_6164;

/// Seed of the declaration advice in a fixed-length series. It depends on the
/// permitted view alone, so the post-game review and the review of a recording
/// recompute exactly what the player was told ([`evaluate_bidding`] does the
/// same for the bidding advice).
pub(crate) fn series_seed(view: &PlayerView) -> u64 {
    skat_coach::decision_seed(SERIES_STREAM, view)
}

/// Budget of the advice for a coach budget of `budget`.
pub(crate) fn advice_budget(budget: Budget) -> Budget {
    Budget {
        samples: budget.samples.min(BIDDING_SAMPLES),
        ..budget
    }
}

/// A bidding-advice analysis to compute, possibly on another thread.
#[derive(Clone, Debug)]
pub struct BiddingAdviceJob {
    key: DecisionKey,
    view: Box<PlayerView>,
    budget: Budget,
    seed: u64,
    /// The public series standing of a fixed-length series (#778); `None`
    /// in a free series and in practice: the single-game advice.
    standing: Option<Standing>,
}

impl BiddingAdviceJob {
    pub(crate) fn new(
        key: DecisionKey,
        view: PlayerView,
        budget: Budget,
        seed: u64,
        standing: Option<Standing>,
    ) -> Self {
        let seed = if standing.is_some() {
            series_seed(&view)
        } else {
            seed
        };
        BiddingAdviceJob {
            key,
            view: Box::new(view),
            budget: advice_budget(budget),
            seed,
            standing,
        }
    }

    /// The public series standing the ranking uses (`None`: single game).
    #[cfg(test)]
    pub(crate) fn standing(&self) -> Option<Standing> {
        self.standing
    }

    /// Evaluates the own ten cards. `cancel` stops it; a cancelled result is
    /// never shown as advice.
    pub fn run(&self, cancel: Option<&Cancel>) -> BiddingAdviceResult {
        let outcome = if self.view.phase == Phase::Ansage {
            match coach_plan(&self.view, self.budget, self.seed, cancel) {
                Ok(plan) => advise_declaration(&plan, self.view.hand, self.standing.as_ref())
                    .map(|a| Advice::Declaration(Box::new(a)))
                    .ok_or(Unavailable::Failed),
                Err(e) => Err(unavailable(&e)),
            }
        } else {
            match evaluate_bidding(&self.view, cancel) {
                Ok(plan) => if self.view.phase == Phase::SkatAufnahme {
                    advise_pickup(&plan, self.view.bid, self.standing.as_ref())
                } else {
                    advise_in_series(&plan, self.standing.as_ref())
                }
                .map(|a| Advice::Bidding(Box::new(a)))
                .ok_or(Unavailable::Failed),
                Err(e) => Err(unavailable(&e)),
            }
        };
        BiddingAdviceResult {
            key: self.key,
            outcome,
        }
    }
}

fn unavailable(e: &PlanError) -> Unavailable {
    match e {
        PlanError::Cancelled => Unavailable::Cancelled,
        _ => Unavailable::Failed,
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Advice {
    Bidding(Box<BiddingAdvice>),
    Declaration(Box<DeclarationAdvice>),
}

/// A finished analysis, to be passed to
/// [`crate::Session::finish_bidding_advice`].
#[derive(Clone, Debug, PartialEq)]
pub struct BiddingAdviceResult {
    key: DecisionKey,
    outcome: Result<Advice, Unavailable>,
}

/// What the table shows of the bidding advice.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum BiddingAdviceView {
    /// Not asked for at this decision.
    #[default]
    None,
    /// Asked for; the analysis is not finished.
    Computing,
    /// The bidding advice.
    Ready(Box<BiddingAdvice>),
    /// The declaration advice at the Ansage (#741).
    Declaration(Box<DeclarationAdvice>),
    /// Cancelled or failed; asking again computes it again.
    Unavailable(Unavailable),
}

impl BiddingAdviceView {
    /// Not asked for (the plain default, omitted from the wire form).
    pub fn is_none(&self) -> bool {
        *self == BiddingAdviceView::None
    }
}

/// Session state of the advice: the request and its result, both tied to
/// one decision.
#[derive(Clone, Debug, Default)]
pub(crate) struct BiddingAdviceState {
    requested: Option<DecisionKey>,
    result: Option<BiddingAdviceResult>,
}

impl BiddingAdviceState {
    /// Asks at `key`; a failed earlier result is computed again.
    pub(crate) fn request(&mut self, key: DecisionKey) {
        if self.requested == Some(key)
            && self
                .result
                .as_ref()
                .is_some_and(|r| r.key == key && r.outcome.is_ok())
        {
            return;
        }
        self.requested = Some(key);
        self.result = None;
    }

    /// `true` if an analysis for `key` is due.
    pub(crate) fn due(&self, key: DecisionKey) -> bool {
        self.requested == Some(key) && self.result.is_none()
    }

    /// Takes a finished result of the current request; `false` if stale.
    pub(crate) fn accept(&mut self, key: DecisionKey, result: BiddingAdviceResult) -> bool {
        if result.key != key || self.requested != Some(key) || self.result.is_some() {
            return false;
        }
        self.result = Some(result);
        true
    }

    pub(crate) fn view(&self, key: Option<DecisionKey>) -> BiddingAdviceView {
        let Some(key) = key.filter(|&k| self.requested == Some(k)) else {
            return BiddingAdviceView::None;
        };
        match self.result.as_ref().filter(|r| r.key == key) {
            None => BiddingAdviceView::Computing,
            Some(r) => match &r.outcome {
                Ok(Advice::Bidding(a)) => BiddingAdviceView::Ready(a.clone()),
                Ok(Advice::Declaration(a)) => BiddingAdviceView::Declaration(a.clone()),
                Err(u) => BiddingAdviceView::Unavailable(*u),
            },
        }
    }
}
