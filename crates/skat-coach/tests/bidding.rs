// SPDX-License-Identifier: EUPL-1.2

//! Bidding advice for the learner's own ten cards (#731, D-80): every hand
//! gets a bid limit, a game, named losers and a Hand reason; where the plain
//! counting rule and the sampled estimate disagree, the advice says so and
//! the test counts it.

use skat_analysis::Budget;
use skat_analysis::hand_plan::evaluate;
use skat_coach::bidding::{BiddingAdvice, HandReason, advise};
use skat_core::{Game, GameType, RuleConfig, Seat, reizwerte};

const BUDGET: Budget = Budget {
    samples: 8,
    nodes_per_task: 100_000_000,
};

fn advice(seed: u64, seat: Seat) -> (skat_core::CardSet, BiddingAdvice, bool) {
    let g = Game::new(seed, RuleConfig::default());
    let view = g.view(seat);
    let plan = evaluate(&view, BUDGET, seed, None).expect("a bidding view");
    let rec = plan.recommendation().expect("a finished plan");
    let advice = advise(&plan).expect("advice");
    // A pass differs from the counting rule where that rule would bid.
    let disagrees = if advice.limit == 0 {
        plan.rule.limit != 0
    } else {
        plan.rule_disagrees(&rec)
    };
    (view.hand, advice, disagrees)
}

fn check(hand: skat_core::CardSet, a: &BiddingAdvice, disagrees: bool) {
    // A bid limit: a standard bid value, or none for a hand that cannot reach one.
    assert!(a.limit == 0 || reizwerte().contains(&a.limit), "{a:?}");
    assert!(a.limit >= 18 || a.game == GameType::Null || a.limit == 0);
    // Losers and standing cards are the learner's own cards, never more.
    assert!(a.losers.is_subset(hand) && a.standing.is_subset(hand));
    assert!((a.losers & a.standing).is_empty());
    assert!(a.samples > 0 && !a.partial);
    // The flag is the comparison, not a guess.
    assert_eq!(a.counting_differs, disagrees);
    // A Hand reason matches the mode.
    match (a.hand, a.reason) {
        (true, HandReason::HandEnough | HandReason::HandBetter) => {}
        (false, HandReason::PickupGap(_) | HandReason::PickupHelps) => {}
        other => panic!("reason does not match the mode: {other:?}"),
    }
    if let HandReason::PickupGap(suit) = a.reason {
        assert!(!(a.losers & suit.cards()).is_empty());
    }
    if let Some(close) = a.close {
        assert!((close.game, close.hand) != (a.game, a.hand));
    }
}

#[test]
fn one_hand_gets_the_whole_advice() {
    let (hand, a, d) = advice(1, Seat::Vorhand);
    check(hand, &a, d);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn thirty_seeded_hands_each_get_the_whole_advice() {
    let mut disagreements = Vec::new();
    let mut games = std::collections::BTreeMap::new();
    let mut close = 0;
    let mut weak = 0;
    let mut empty_losers = 0;
    for seed in 0..10u64 {
        for seat in Seat::ALL {
            let (hand, a, d) = advice(seed, seat);
            check(hand, &a, d);
            if d {
                disagreements.push((seed, seat, a.game, a.hand));
            }
            *games
                .entry(match a.game {
                    GameType::Farbe(_) => "Farbspiel",
                    GameType::Grand => "Grand",
                    GameType::Null => "Null",
                })
                .or_insert(0) += 1;
            close += usize::from(a.close.is_some());
            weak += usize::from(a.weak);
            empty_losers += usize::from(a.losers.is_empty());
        }
    }
    eprintln!(
        "30 hands: advised games {games:?}, close {close}, weak {weak}, no loser named {empty_losers}"
    );
    eprintln!(
        "counting rule and sampled estimate disagree on {} of 30 hands: {disagreements:?}",
        disagreements.len()
    );
}
