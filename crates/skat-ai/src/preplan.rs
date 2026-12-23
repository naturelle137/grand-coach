// SPDX-License-Identifier: EUPL-1.2

//! Pre-play decisions of the Classic levels from the shared hand evaluation
//! (#777): Hand or pickup from [`skat_analysis::hand_plan`], the
//! announcement from [`skat_analysis::declaration_plan`]. The coach verbalises
//! the same plans (D-80); the opponents only pick the best option.
//!
//! Bidding limits stay with the rules of thumb (#771 changes them later).

use skat_analysis::declaration_plan::{self, DeclarationOption};
use skat_analysis::hand_plan::{self, PlanError, PlanStatus};
use skat_analysis::{Budget, Cancel, Status};
use skat_core::{Action, GameType, Phase, PlayerView};

/// A Hand game, a Null game and an announcement beyond the plain game
/// (Schneider, Schwarz, Ouvert) must win at least this share of the sampled
/// distributions. The plans are double-dummy: the declarer sees the
/// defenders' cards, which flatters exactly the games that depend on guessing
/// (Null, Hand with an unseen Skat). In the ladder pilot, taking the best
/// value without this bar lost 58 points per Null game and 72 per Null Hand
/// game (24 samples, 70 deals); only games that stand clearly are taken from
/// the plan (`docs/ai.md`).
pub const STANDS: f64 = 0.75;

/// Bonus in points for the rules-of-thumb action: options the evaluation
/// itself calls close ([`hand_plan::CLOSE_MARGIN`]) keep the rules' choice.
const RULES_BONUS: f64 = hand_plan::CLOSE_MARGIN;

/// Whether `view` is a pre-play decision of the declarer the plans cover.
pub(crate) fn applies(view: &PlayerView) -> bool {
    matches!(view.phase, Phase::SkatAufnahme | Phase::Ansage)
        && view.declarer == Some(view.seat)
        && !view.legal_actions.is_empty()
}

fn status(plan: PlanStatus) -> Status {
    match plan {
        PlanStatus::Complete => Status::Complete,
        PlanStatus::Partial => Status::BudgetExhausted,
    }
}

/// The action the shared evaluation prefers in `view`, with the status of
/// the evaluation; `rules` is the rules-of-thumb action (tie-break).
pub(crate) fn decide(
    view: &PlayerView,
    rules: Action,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, Status), PlanError> {
    let (action, plan_status) = match view.phase {
        Phase::SkatAufnahme => pickup(view, rules, budget, seed, cancel)?,
        _ => announce(view, rules, budget, seed, cancel)?,
    };
    if view.legal_actions.contains(&action) {
        Ok((action, status(plan_status)))
    } else {
        Ok((rules, status(plan_status)))
    }
}

/// Hand if the best Hand game that reaches the bid is expected to score more
/// than the best game with pickup that reaches it.
fn pickup(
    view: &PlayerView,
    rules: Action,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, PlanStatus), PlanError> {
    let plan = hand_plan::evaluate(view, budget, seed, cancel)?;
    let ranked = plan.ranked();
    let best = |hand: bool| {
        ranked
            .iter()
            .find(|(g, m)| {
                let guess = hand || *g == GameType::Null;
                let stands = !guess || (m.win_chance >= STANDS && m.value.low >= view.bid);
                m.hand == hand && m.limit >= view.bid && stands
            })
            .map(|(_, m)| m.expected_score)
    };
    let (hand, pickup) = (best(true), best(false));
    let bonus = |action: Action| if rules == action { RULES_BONUS } else { 0.0 };
    let action = match (hand, pickup) {
        (Some(h), Some(p)) => {
            if h + bonus(Action::Hand) > p + bonus(Action::TakeSkat) {
                Action::Hand
            } else {
                Action::TakeSkat
            }
        }
        (Some(_), None) => Action::Hand,
        (None, _) => Action::TakeSkat,
    };
    Ok((action, plan.status))
}

/// The announcement with the best expected points; Schneider, Schwarz and
/// Ouvert only if they stand ([`STANDS`], no overbid).
fn announce(
    view: &PlayerView,
    rules: Action,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, PlanStatus), PlanError> {
    let plan = declaration_plan::declare(view, budget, seed, cancel)?;
    let allowed = |o: &DeclarationOption| {
        let a = o.announcement;
        let guess = a.game == GameType::Null || a.schneider || a.schwarz || a.ouvert;
        Action::Announce(a) == rules
            || (o.overbid_chance == 0.0 && (!guess || o.win_chance >= STANDS))
    };
    let score = |o: &DeclarationOption| {
        o.expected_score
            + if Action::Announce(o.announcement) == rules {
                RULES_BONUS
            } else {
                0.0
            }
    };
    let best = plan
        .options
        .iter()
        .filter(|o| allowed(o))
        .max_by(|a, b| score(a).total_cmp(&score(b)));
    let action = best.map_or(rules, |o| Action::Announce(o.announcement));
    Ok((action, plan.status))
}
