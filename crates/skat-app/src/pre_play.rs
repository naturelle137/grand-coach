// SPDX-License-Identifier: EUPL-1.2

//! Pre-play decisions in the post-game review (#760): the player's own
//! bidding, Hand or pickup and declaration choices compared with the advice of
//! #731 and #741. The comparison runs as a deferred review job on the
//! permitted view of the decision, in God Mode too, so it never depends on
//! what the player asked for while playing. A gap is clear only beyond the
//! same threshold as a card mistake ([`skat_coach::WEAK_POINTS`], noise
//! margin of [`skat_coach::MARGIN_SE`] standard errors).

use serde::{Deserialize, Serialize};
use skat_analysis::declaration_plan::coach_plan;
use skat_analysis::hand_plan::{PlanStatus, evaluate_bidding};
use skat_analysis::{Budget, Cancel};
use skat_coach::bidding::{BiddingAdvice, advise, advise_pickup};
use skat_coach::declaration::{DeclarationAdvice, advise as advise_declaration};
use skat_coach::{MARGIN_SE, WEAK_POINTS};
use skat_core::{Action, Phase, PlayerView};

use crate::coach::Unavailable;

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

/// Compares the choice `action` at `view` with the advice. `Err` if the
/// analysis was cancelled or cannot evaluate the view.
pub(crate) fn compare(
    view: &PlayerView,
    action: Action,
    budget: Budget,
    seed: u64,
    standing: Option<&skat_analysis::series_odds::Standing>,
    cancel: Option<&Cancel>,
) -> Result<PrePlay, Unavailable> {
    let budget = Budget {
        samples: budget.samples.clamp(PRE_PLAY_SAMPLES, MAX_SAMPLES),
        ..budget
    };
    let unavailable = |e: skat_analysis::hand_plan::PlanError| match e {
        skat_analysis::hand_plan::PlanError::Cancelled => Unavailable::Cancelled,
        _ => Unavailable::Failed,
    };
    if view.phase == Phase::Ansage {
        let plan = coach_plan(view, budget, seed, cancel).map_err(unavailable)?;
        let advice = advise_declaration(&plan, view.hand).ok_or(Unavailable::Failed)?;
        let Action::Announce(chosen) = action else {
            return Err(Unavailable::Failed);
        };
        let comparison = match (
            plan.best(),
            plan.options.iter().find(|o| o.announcement == chosen),
        ) {
            (Some(best), Some(own)) if plan.status == PlanStatus::Complete => {
                let cost = best.expected_score - own.expected_score;
                if best.announcement != chosen && clear(cost, margin(best.std_error, own.std_error))
                {
                    Comparison::Clear(cost)
                } else {
                    Comparison::Fine
                }
            }
            _ => Comparison::Unclear,
        };
        let series = standing
            .filter(|_| plan.status == PlanStatus::Complete)
            .and_then(|s| crate::series_decision::declaration(s, &plan, chosen));
        return Ok(PrePlay {
            advice: PrePlayAdvice::Declaration(Box::new(advice)),
            comparison,
            series,
        });
    }
    // Bidding and pickup are judged by the estimate the advice and the drill
    // use.
    let plan = evaluate_bidding(view, cancel).map_err(unavailable)?;
    let (advice, comparison) = if view.phase == Phase::Reizen {
        let comparison = if plan.status == PlanStatus::Complete {
            Comparison::Deferred
        } else {
            Comparison::Unclear
        };
        (advise(&plan).ok_or(Unavailable::Failed)?, comparison)
    } else {
        let advice = advise_pickup(&plan, view.bid, None).ok_or(Unavailable::Failed)?;
        let chosen_hand = action == Action::Hand;
        // The best of the chosen way, one that reaches the bid if there is one.
        let own = plan
            .reached
            .iter()
            .filter(|o| o.hand == chosen_hand)
            .max_by(|a, b| a.expected_score.total_cmp(&b.expected_score));
        let best = plan
            .reached
            .iter()
            .find(|o| o.game == advice.game && o.hand == advice.hand);
        let comparison = match (best, own) {
            (Some(best), Some(own)) if plan.status == PlanStatus::Complete => {
                let cost = best.expected_score - own.expected_score;
                if best.hand != chosen_hand && clear(cost, margin(best.std_error, own.std_error)) {
                    Comparison::Clear(cost)
                } else {
                    Comparison::Fine
                }
            }
            _ => Comparison::Unclear,
        };
        (advice, comparison)
    };
    let series = standing
        .filter(|_| plan.status == PlanStatus::Complete)
        .and_then(|s| match view.phase {
            Phase::Reizen => crate::series_decision::bid(s, &plan, view.bid, action),
            _ => crate::series_decision::hand(s, &plan, action == Action::Hand),
        });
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
            pickup: None,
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
    fn hand_gaps_name_the_other_mode() {
        let a = PrePlayAdvice::Bidding(Box::new(advice(27)));
        assert_eq!(detector(Action::TakeSkat, &a), DETECTOR_HAND_MISSED);
        assert_eq!(better_action(Action::TakeSkat, &a), Action::Hand);
        assert_eq!(detector(Action::Hand, &a), DETECTOR_HAND_UNNEEDED);
        assert_eq!(better_action(Action::Hand, &a), Action::TakeSkat);
    }
}
