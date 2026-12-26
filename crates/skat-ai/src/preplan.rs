// SPDX-License-Identifier: EUPL-1.2

//! Pre-play decisions of the Classic levels from the shared hand evaluation
//! (#777): Hand or pickup from [`skat_analysis::hand_plan`], the
//! announcement from [`skat_analysis::declaration_plan`]. The coach verbalises
//! the same plans (D-80); the opponents only pick the best option.
//!
//! With [`crate::Profile::bidding`] (#804) the same evaluation also sets the
//! bid limit, and all pre-play decisions compare games by
//! [`skat_analysis::bid_value`].

use skat_analysis::bid_value::{Stage, expected_points, sure_value, win_estimate};
use skat_analysis::declaration_plan::{self, DeclarationOption};
use skat_analysis::hand_plan::{self, HandPlan, PlanError, PlanStatus};
use skat_analysis::{Budget, Cancel, Status, policy};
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

/// How many points less than any other game a Null bid may promise. Null hands
/// are rare and often outbid; without this gamble Strong plays too few of them,
/// with a larger one it loses them (`docs/ai.md`).
pub const NULL_GAMBLE: f64 = 40.0;

/// Most distributions of the hand evaluation in the auction and the Hand
/// decision: it solves every game with and without the Skat, twice the work of
/// the announcement, and the bid limit leans on the double-dummy figure only
/// lightly ([`skat_analysis::bid_value`]).
pub const BIDDING_SAMPLES: u32 = 12;

/// Bonus in points for the rules-of-thumb action: options the evaluation
/// itself calls close ([`hand_plan::CLOSE_MARGIN`]) keep the rules' choice.
const RULES_BONUS: f64 = hand_plan::CLOSE_MARGIN;

/// Whether `view` is a pre-play decision the plans cover; `bidding` adds the
/// auction and the Drücken.
pub(crate) fn applies(view: &PlayerView, bidding: bool) -> bool {
    !view.legal_actions.is_empty()
        && match view.phase {
            Phase::Reizen => bidding,
            Phase::Druecken => bidding && view.declarer == Some(view.seat),
            Phase::SkatAufnahme | Phase::Ansage => view.declarer == Some(view.seat),
            _ => false,
        }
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
    bidding: Option<f64>,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, Status), PlanError> {
    let auction = Budget {
        samples: budget.samples.min(BIDDING_SAMPLES),
        ..budget
    };
    let (action, plan_status) = match (view.phase, bidding) {
        (Phase::Reizen, Some(floor)) => bid(view, floor, auction, seed, cancel)?,
        (Phase::SkatAufnahme, Some(_)) => pickup_by_value(view, auction, seed, cancel)?,
        (Phase::Druecken, _) => discard(view, rules, budget, seed, cancel)?,
        (Phase::Ansage, Some(_)) => announce_by_value(view, rules, budget, seed, cancel)?,
        (Phase::SkatAufnahme, None) => pickup(view, rules, budget, seed, cancel)?,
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

/// One game of the hand evaluation with what a bid can rely on.
struct Worth {
    null: bool,
    hand: bool,
    /// The value that holds whatever the Skat is.
    value: u16,
    /// Expected points at that value.
    points: f64,
    /// Won in every sampled distribution.
    certain: bool,
}

/// Every game and mode of the plan, valued for the bidding.
fn worths(view: &PlayerView, plan: &HandPlan) -> Vec<Worth> {
    let mut out = Vec::new();
    for candidate in &plan.candidates {
        let game = candidate.game;
        let ouverts: &[bool] = if game == GameType::Null {
            &[false, true]
        } else {
            &[false]
        };
        for hand in [false, true] {
            let Some(mode) = candidate.mode(hand) else {
                continue;
            };
            // A trump game without the Skat only if it stands on its own: on
            // the same cards picking up wins more below that bar (docs/ai.md).
            if hand && game != GameType::Null && mode.win_chance < STANDS {
                continue;
            }
            for &ouvert in ouverts {
                let value = sure_value(game, hand, ouvert, view.hand);
                let win = win_estimate(
                    Stage::Bidding,
                    game,
                    hand,
                    ouvert,
                    mode.win_chance,
                    view.hand,
                );
                out.push(Worth {
                    null: game == GameType::Null,
                    hand,
                    value,
                    points: expected_points(win, value),
                    certain: mode.win_chance >= 1.0,
                });
            }
        }
    }
    out
}

/// The bid limit is the highest value of a game that promises at least
/// `floor` points (Null: [`NULL_GAMBLE`] less).
fn bid(
    view: &PlayerView,
    floor: f64,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, PlanStatus), PlanError> {
    let plan = hand_plan::evaluate(view, budget, seed, cancel)?;
    let limit = worths(view, &plan)
        .iter()
        .filter(|w| w.points >= floor - if w.null { NULL_GAMBLE } else { 0.0 })
        .map(|w| w.value)
        .max()
        .unwrap_or(0);
    Ok((
        policy::bid(limit, view.bid, &view.legal_actions),
        plan.status,
    ))
}

/// Hand if the best Hand game that reaches the bid promises more than the
/// best game with pickup that does, or wins in every sampled distribution and
/// promises about as much ([`hand_plan::CLOSE_MARGIN`]): the estimate cannot
/// tell them apart and the Hand game is worth more.
fn pickup_by_value(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, PlanStatus), PlanError> {
    let plan = hand_plan::evaluate(view, budget, seed, cancel)?;
    let worths = worths(view, &plan);
    let best = |hand: bool| {
        worths
            .iter()
            .filter(|w| w.hand == hand && w.value >= view.bid)
            .max_by(|a, b| a.points.total_cmp(&b.points))
    };
    let action = match (best(true), best(false)) {
        (Some(h), Some(p)) => {
            let margin = if h.certain {
                hand_plan::CLOSE_MARGIN
            } else {
                0.0
            };
            if h.points > p.points - margin {
                Action::Hand
            } else {
                Action::TakeSkat
            }
        }
        (Some(_), None) => Action::Hand,
        _ => Action::TakeSkat,
    };
    Ok((action, plan.status))
}

/// The discard of the game that promises the most points and reaches the bid.
fn discard(
    view: &PlayerView,
    rules: Action,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, PlanStatus), PlanError> {
    let plans = declaration_plan::discards(view, budget, seed, cancel)?;
    let points = |p: &declaration_plan::DiscardPlan| {
        let kept = view.hand - p.discard;
        let ouverts: &[bool] = if p.game == GameType::Null {
            &[false, true]
        } else {
            &[false]
        };
        ouverts
            .iter()
            .filter_map(|&ouvert| {
                let value = if p.game == GameType::Null {
                    sure_value(p.game, false, ouvert, kept)
                } else {
                    p.value
                };
                let win = win_estimate(Stage::Declaring, p.game, false, ouvert, p.win_chance, kept);
                // A Null below the bid was settled as lost: only the value
                // of the Ouvert game can lift it.
                (value >= view.bid).then(|| expected_points(win, value))
            })
            .max_by(f64::total_cmp)
    };
    let action = plans
        .iter()
        .filter_map(|p| points(p).map(|x| (x, p.discard)))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(rules, |(_, put)| Action::Discard(put));
    Ok((action, PlanStatus::Complete))
}

/// The announcement that promises the most points. Schneider, Schwarz and a
/// suit or Grand Ouvert only if they stand ([`STANDS`]); no overbid.
fn announce_by_value(
    view: &PlayerView,
    rules: Action,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<(Action, PlanStatus), PlanError> {
    let plan = declaration_plan::declare(view, budget, seed, cancel)?;
    let extra = |o: &DeclarationOption| {
        let a = o.announcement;
        a.game != GameType::Null && (a.schneider || a.schwarz || a.ouvert)
    };
    let points = |o: &DeclarationOption| {
        let a = o.announcement;
        let null = a.game == GameType::Null;
        // Null is fitted on the plain game's chance, which an overbid plain
        // Null lacks: take the chance of this very option.
        let plain = if null { None } else { plan.plain(a.game) };
        let dd = plain.map_or(o.win_chance, |p| p.win_chance);
        let mut win = win_estimate(
            Stage::Declaring,
            a.game,
            plan.hand_game,
            a.ouvert && null,
            dd,
            view.hand,
        );
        if extra(o) {
            win *= if dd > 0.0 { o.win_chance / dd } else { 0.0 };
        }
        expected_points(win, o.value.low)
    };
    let action = plan
        .options
        .iter()
        .filter(|o| o.overbid_chance == 0.0 && (!extra(o) || o.win_chance >= STANDS))
        .max_by(|a, b| points(a).total_cmp(&points(b)))
        .map_or(rules, |o| Action::Announce(o.announcement));
    Ok((action, plan.status))
}
