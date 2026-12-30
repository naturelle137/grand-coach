// SPDX-License-Identifier: EUPL-1.2

//! Pre-play decisions in the post-game review (#760): the player's own
//! bidding, Hand or pickup and declaration choices compared with the advice of
//! #731 and #741. The comparison runs as a deferred review job on the
//! permitted view of the decision, in God Mode too, so it never depends on
//! what the player asked for while playing. A gap is clear only beyond the
//! same threshold as a card mistake ([`skat_coach::WEAK_POINTS`], noise
//! margin of [`skat_coach::MARGIN_SE`] standard errors).
//!
//! In a fixed-length series Hand or pickup and the declaration are compared
//! with the advice the player could ask for, which follows the standings
//! (#886): the advised choice is never listed, a choice clearly wrong for
//! the standings is, and the single-game gap counts only where the standings
//! leave the advice as it is.

use serde::{Deserialize, Serialize};
use skat_analysis::declaration_plan::{DeclarationPlan, coach_plan};
use skat_analysis::hand_plan::{HandPlan, PlanStatus, evaluate, evaluate_bidding};
use skat_analysis::series_odds::Standing;
use skat_analysis::{Budget, Cancel};
use skat_coach::bidding::{BiddingAdvice, advise, advise_in_series};
use skat_coach::declaration::{
    DeclarationAdvice, advise as advise_declaration,
    advise_in_series as advise_declaration_in_series, contrast,
};
use skat_coach::{MARGIN_SE, WEAK_POINTS};
use skat_core::{Action, Announcement, Phase, PlayerView};

use crate::bidding_advice::{advice_budget, series_seed};
use crate::coach::Unavailable;
use crate::series_decision::Found;

/// Fewest distributions of a pre-play comparison. The review runs after the
/// move, so it can afford more than the on-request advice.
pub const PRE_PLAY_SAMPLES: u32 = 32;
/// Most distributions of a pre-play comparison.
const MAX_SAMPLES: u32 = 64;

/// Detector id of a bid above the hand's limit.
pub const DETECTOR_BID_OVER_LIMIT: &str = "bid-over-limit";
/// Detector id of a pass on a clearly playable hand.
pub const DETECTOR_BID_PASSED: &str = "bid-passed-playable";
/// Detector id of Skat pickup with a hand that plays better as Hand.
pub const DETECTOR_HAND_MISSED: &str = "hand-missed";
/// Detector id of Hand with a hand that plays better with pickup.
pub const DETECTOR_HAND_UNNEEDED: &str = "hand-unneeded";
/// Detector id of a wrong game at the Ansage.
pub const DETECTOR_DECLARATION_GAME: &str = "declaration-game";
/// Detector id of a missed (or unfounded) Schneider, Schwarz or Ouvert.
pub const DETECTOR_DECLARATION_ANNOUNCEMENT: &str = "declaration-announcement";

/// The advice behind a pre-play item: the losers and standing cards of the
/// better choice, as the player could ask for them while playing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PrePlayAdvice {
    /// Bid limit, game and Hand or pickup of the hand (#731).
    Bidding(Box<BiddingAdvice>),
    /// Game and announcement at the Ansage (#741).
    Declaration(Box<DeclarationAdvice>),
}

/// What the comparison of one pre-play decision found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Comparison {
    /// Judged later against the finished bidding review.
    Deferred,
    /// Compared reliably, no clear gap.
    Fine,
    /// A clear gap: sampled expected loss in game points.
    Clear(f64),
    /// The analysis was too thin to judge.
    Unclear,
}

/// The result of one pre-play comparison job.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PrePlay {
    pub(crate) advice: PrePlayAdvice,
    pub(crate) comparison: Comparison,
    /// The choice was clearly wrong for the standings of a fixed-length
    /// series (#796).
    pub(crate) series: Option<crate::series_decision::Found>,
}

/// Whether `action` at `view` is a pre-play decision the review compares.
pub(crate) fn is_pre_play(view: &PlayerView, action: Action) -> bool {
    view.legal_actions.len() > 1
        && match view.phase {
            Phase::Reizen => matches!(action, Action::Bid(_) | Action::Hold | Action::Pass),
            Phase::SkatAufnahme => matches!(action, Action::Hand | Action::TakeSkat),
            Phase::Ansage => matches!(action, Action::Announce(_)),
            _ => false,
        }
}

fn clear(cost: f64, margin: f64) -> bool {
    cost >= WEAK_POINTS && cost > margin
}

fn margin(a: f64, b: f64) -> f64 {
    MARGIN_SE * (a * a + b * b).sqrt()
}

fn unavailable(e: skat_analysis::hand_plan::PlanError) -> Unavailable {
    match e {
        skat_analysis::hand_plan::PlanError::Cancelled => Unavailable::Cancelled,
        _ => Unavailable::Failed,
    }
}

/// `chosen` against the announcement `reference` of the review's plan.
fn declaration_gap(
    plan: &DeclarationPlan,
    chosen: Announcement,
    reference: Option<Announcement>,
) -> (Comparison, f64) {
    let option = |a| plan.options.iter().find(|o| o.announcement == a);
    match (reference.and_then(option), option(chosen)) {
        (Some(best), Some(own)) if plan.status == PlanStatus::Complete => {
            let cost = best.expected_score - own.expected_score;
            if best.announcement != chosen && clear(cost, margin(best.std_error, own.std_error)) {
                (Comparison::Clear(cost), cost)
            } else {
                (Comparison::Fine, cost)
            }
        }
        _ => (Comparison::Unclear, 0.0),
    }
}

/// Hand or pickup against the mode `advised_hand` of the review's plan.
fn hand_gap(plan: &HandPlan, chose_hand: bool, advised_hand: Option<bool>) -> (Comparison, f64) {
    let mode = |hand| plan.best_in_mode(hand).map(|(_, m)| m);
    match (advised_hand.and_then(mode), mode(chose_hand)) {
        (Some(best), Some(own)) if plan.status == PlanStatus::Complete => {
            let cost = best.expected_score - own.expected_score;
            if best.hand != chose_hand && clear(cost, margin(best.std_error, own.std_error)) {
                (Comparison::Clear(cost), cost)
            } else {
                (Comparison::Fine, cost)
            }
        }
        _ => (Comparison::Unclear, 0.0),
    }
}

/// The verdict in a series. `single` is the choice against the advised one as
/// a single game with its point gap; `review` and `told` are the series
/// checks on the review's samples and on the advice's own. A choice is wrong
/// for the standings only if both find it so.
fn in_series(
    followed: bool,
    advice_differs: bool,
    single: (Comparison, f64),
    review: Option<Found>,
    told: Option<Found>,
) -> (Comparison, Option<Found>) {
    let (single, gap) = single;
    if single == Comparison::Unclear {
        (Comparison::Unclear, None)
    } else if followed {
        (Comparison::Fine, None)
    } else if review.is_some() && told.is_some() {
        // Listed like a clear card mistake even where the points barely
        // differ: what is lost is the place in the series.
        (Comparison::Clear(gap.max(WEAK_POINTS)), review)
    } else if advice_differs {
        (Comparison::Fine, None)
    } else {
        (single, None)
    }
}

/// Compares the choice `action` at `view` with the advice. `Err` if the
/// analysis was cancelled or cannot evaluate the view.
pub(crate) fn compare(
    view: &PlayerView,
    action: Action,
    budget: Budget,
    seed: u64,
    standing: Option<&Standing>,
    bidding: &[PlayerView],
    cancel: Option<&Cancel>,
) -> Result<PrePlay, Unavailable> {
    let told_budget = advice_budget(budget);
    let budget = Budget {
        samples: budget.samples.clamp(PRE_PLAY_SAMPLES, MAX_SAMPLES),
        ..budget
    };
    if view.phase == Phase::Ansage {
        let Action::Announce(chosen) = action else {
            return Err(Unavailable::Failed);
        };
        let plan = coach_plan(view, budget, seed, cancel).map_err(unavailable)?;
        let (comparison, advice, series) = match standing {
            None => {
                let advice = advise_declaration(&plan, view.hand).ok_or(Unavailable::Failed)?;
                let reference = plan.best().map(|o| o.announcement);
                (declaration_gap(&plan, chosen, reference).0, advice, None)
            }
            Some(standing) => {
                let told = coach_plan(view, told_budget, series_seed(view), cancel)
                    .map_err(unavailable)?;
                let advice = advise_declaration_in_series(&told, view.hand, Some(standing))
                    .ok_or(Unavailable::Failed)?;
                let (comparison, series) = in_series(
                    chosen == advice.announcement,
                    advice.series.is_some(),
                    declaration_gap(&plan, chosen, Some(advice.announcement)),
                    crate::series_decision::declaration(standing, &plan, chosen),
                    crate::series_decision::declaration(standing, &told, chosen),
                );
                // Where the standings change nothing, the item reads like
                // that of a single game.
                let advice = advise_declaration(&plan, view.hand)
                    .filter(|a| advice.series.is_none() && a.announcement == advice.announcement)
                    .unwrap_or(advice);
                (comparison, advice, series)
            }
        };
        let mut advice = advice;
        advice.contrast = contrast(&plan, view.hand, chosen, advice.announcement);
        return Ok(PrePlay {
            advice: PrePlayAdvice::Declaration(Box::new(advice)),
            comparison,
            series,
        });
    }
    // The bidding is judged by the estimate the advice and the drill use.
    let plan = if view.phase == Phase::Reizen {
        evaluate_bidding(view, cancel)
    } else {
        evaluate(view, budget, seed, cancel)
    }
    .map_err(unavailable)?;
    let (comparison, advice, series) = if view.phase == Phase::Reizen {
        let advice = advise(&plan).ok_or(Unavailable::Failed)?;
        let complete = plan.status == PlanStatus::Complete;
        let comparison = if complete {
            Comparison::Deferred
        } else {
            Comparison::Unclear
        };
        let series = standing
            .filter(|_| complete)
            .and_then(|s| crate::series_decision::bid(s, &plan, view.bid, action));
        (comparison, advice, series)
    } else {
        let chose_hand = action == Action::Hand;
        match standing {
            None => {
                let advice = advise(&plan).ok_or(Unavailable::Failed)?;
                let reference = plan.recommendation().map(|r| r.hand);
                (hand_gap(&plan, chose_hand, reference).0, advice, None)
            }
            Some(standing) => {
                // Hand or pickup is advised while bidding: the decisions
                // there, the latest first. A mode advised at any of them was
                // followed; the item shows the latest advice naming a game.
                let told_at = |asked: &PlayerView| {
                    // The estimate the live bidding advice uses.
                    let told = if asked.phase == Phase::Reizen {
                        evaluate_bidding(asked, cancel)
                    } else {
                        evaluate(asked, told_budget, series_seed(asked), cancel)
                    }
                    .map_err(unavailable)?;
                    let advice =
                        advise_in_series(&told, Some(standing)).ok_or(Unavailable::Failed)?;
                    Ok::<_, Unavailable>((told, advice))
                };
                // Without a recorded bidding decision: the hand as it lies.
                let mut shown = told_at(bidding.last().unwrap_or(view))?;
                let mut followed = shown.1.hand == chose_hand;
                for asked in bidding.iter().rev().skip(1) {
                    if followed && shown.1.limit > 0 {
                        break;
                    }
                    let earlier = told_at(asked)?;
                    followed |= earlier.1.hand == chose_hand;
                    if shown.1.limit == 0 && earlier.1.limit > 0 {
                        shown = earlier;
                    }
                }
                let (told, advice) = shown;
                // Passing or another game in the same mode leaves Hand or
                // pickup as the single game has it.
                let differs = advise(&told).is_some_and(|single| single.hand != advice.hand);
                let (comparison, series) = in_series(
                    followed,
                    differs,
                    hand_gap(&plan, chose_hand, Some(advice.hand)),
                    crate::series_decision::hand(standing, &plan, chose_hand),
                    crate::series_decision::hand(standing, &told, chose_hand),
                );
                let advice = advise(&plan)
                    .filter(|a| advice.series.is_none() && a.hand == advice.hand)
                    .unwrap_or(advice);
                (comparison, advice, series)
            }
        }
    };
    Ok(PrePlay {
        advice: PrePlayAdvice::Bidding(Box::new(advice)),
        comparison,
        series,
    })
}

/// Detector id of a clear bidding gap that the hand's advice explains, from
/// the chosen action, the bid reached, the better action of the sampled
/// comparison and the advised limit; `None` if the advice does not explain
/// the gap (the generic bidding detector stays).
pub(crate) fn bid_detector(
    chosen: Action,
    bid: u16,
    better: Action,
    advice: &BiddingAdvice,
) -> Option<&'static str> {
    let level = |action: Action| match action {
        Action::Bid(v) => Some(v),
        Action::Hold => Some(bid),
        _ => None,
    };
    match chosen {
        Action::Bid(_) | Action::Hold if better == Action::Pass => level(chosen)
            .filter(|&v| v > advice.limit)
            .map(|_| DETECTOR_BID_OVER_LIMIT),
        Action::Pass => level(better)
            .filter(|&v| v <= advice.limit)
            .map(|_| DETECTOR_BID_PASSED),
        _ => None,
    }
}

/// Detector id of a clear Hand or declaration gap.
pub(crate) fn detector(chosen: Action, advice: &PrePlayAdvice) -> &'static str {
    match (chosen, advice) {
        (Action::TakeSkat, _) => DETECTOR_HAND_MISSED,
        (Action::Hand, _) => DETECTOR_HAND_UNNEEDED,
        (Action::Announce(a), PrePlayAdvice::Declaration(d)) if a.game == d.announcement.game => {
            DETECTOR_DECLARATION_ANNOUNCEMENT
        }
        _ => DETECTOR_DECLARATION_GAME,
    }
}

/// The better action the advice names for a Hand or declaration gap.
pub(crate) fn better_action(chosen: Action, advice: &PrePlayAdvice) -> Action {
    match advice {
        PrePlayAdvice::Declaration(d) => Action::Announce(d.announcement),
        PrePlayAdvice::Bidding(_) if chosen == Action::Hand => Action::TakeSkat,
        PrePlayAdvice::Bidding(_) => Action::Hand,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_core::{CardSet, GameType, Seat, Suit};

    fn advice(limit: u16) -> BiddingAdvice {
        BiddingAdvice {
            seat: Seat::Vorhand,
            game: GameType::Farbe(Suit::Karo),
            hand: false,
            limit,
            facts: Default::default(),
            above: None,
            single_passes: false,
            spitzen: None,
            trumpf: 5,
            standing: CardSet::EMPTY,
            losers: CardSet::EMPTY,
            reason: skat_coach::bidding::HandReason::PickupHelps,
            win_percent: 60,
            other_mode_percent: None,
            weak: false,
            close: None,
            counting_differs: false,
            partial: false,
            samples: 32,
            series: None,
        }
    }

    #[test]
    fn a_bid_above_the_limit_or_a_pass_below_it_is_named() {
        let a = advice(27);
        assert_eq!(
            bid_detector(Action::Bid(33), 30, Action::Pass, &a),
            Some(DETECTOR_BID_OVER_LIMIT)
        );
        assert_eq!(
            bid_detector(Action::Hold, 30, Action::Pass, &a),
            Some(DETECTOR_BID_OVER_LIMIT)
        );
        // At or below the limit the advice does not explain the gap.
        assert_eq!(bid_detector(Action::Hold, 27, Action::Pass, &a), None);
        assert_eq!(
            bid_detector(Action::Pass, 20, Action::Bid(22), &a),
            Some(DETECTOR_BID_PASSED)
        );
        assert_eq!(
            bid_detector(Action::Pass, 24, Action::Hold, &a),
            Some(DETECTOR_BID_PASSED)
        );
        assert_eq!(bid_detector(Action::Pass, 30, Action::Hold, &a), None);
        assert_eq!(bid_detector(Action::Pass, 24, Action::Bid(33), &a), None);
    }

    #[test]
    fn in_a_series_only_the_standings_overrule_the_advice() {
        let clear = (Comparison::Clear(30.0), 30.0);
        let fine = (Comparison::Fine, -4.0);
        let verdict = |followed, differs, single, review: bool, told: bool| {
            let found = |f: bool| f.then(Found::example);
            in_series(followed, differs, single, found(review), found(told))
        };
        // The advised choice is never listed, whatever the samples say.
        assert_eq!(
            verdict(true, false, clear, true, true),
            (Comparison::Fine, None)
        );
        // Wrong for the standings on both sample sets: listed, even where
        // the single game's points favour the choice.
        let (wrong, series) = verdict(false, true, fine, true, true);
        assert_eq!(wrong, Comparison::Clear(WEAK_POINTS));
        assert!(series.is_some());
        // One sample set alone is noise.
        for (review, told) in [(true, false), (false, true)] {
            assert_eq!(
                verdict(false, true, clear, review, told),
                (Comparison::Fine, None)
            );
        }
        // Where the standings leave the advice alone, the single game counts.
        assert_eq!(
            verdict(false, false, clear, false, false),
            (Comparison::Clear(30.0), None)
        );
        assert_eq!(
            verdict(false, true, (Comparison::Unclear, 0.0), true, true),
            (Comparison::Unclear, None)
        );
    }

    #[test]
    fn hand_gaps_name_the_other_mode() {
        let a = PrePlayAdvice::Bidding(Box::new(advice(27)));
        assert_eq!(detector(Action::TakeSkat, &a), DETECTOR_HAND_MISSED);
        assert_eq!(better_action(Action::TakeSkat, &a), Action::Hand);
        assert_eq!(detector(Action::Hand, &a), DETECTOR_HAND_UNNEEDED);
        assert_eq!(better_action(Action::Hand, &a), Action::TakeSkat);
    }
}
