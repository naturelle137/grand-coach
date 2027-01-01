// SPDX-License-Identifier: EUPL-1.2

//! A pickup that did not help (#860): on seeded weak hands the discard and
//! declaration advice say that the game is probably lost, and a hopeless Null
//! is never named without saying so.

use skat_analysis::Budget;
use skat_analysis::declaration_plan::coach_plan;
use skat_analysis::hand_plan::{
    REAL_CHANCE, ReachedOption, WEAK_WIN_CHANCE, evaluate, evaluate_bidding, standing_and_losers,
};
use skat_analysis::series_odds::Standing;
use skat_coach::advise;
use skat_coach::bidding::{HandReason, advise as advise_bid, advise_pickup};
use skat_coach::declaration;
use skat_core::{Action, Announcement, CardSet, Contract, Game, GameType, Rank, RuleConfig, Seat};

const BUDGET: Budget = Budget {
    samples: 8,
    nodes_per_task: 100_000_000,
};

/// Mittelhand declares at 18 and picks up the Skat.
fn picked_up(seed: u64) -> Option<Game> {
    let mut game = Game::new(seed, RuleConfig::default());
    let seat = Seat::Mittelhand;
    let hand = game.view(seat).hand;
    let count = |rank: Rank| hand.iter().filter(|c| c.rank() == rank).count();
    // Weak cards: no Bube and at most one Ass.
    if count(Rank::Bube) > 0 || count(Rank::Ass) > 1 {
        return None;
    }
    for action in [
        Action::Bid(18),
        Action::Pass,
        Action::Pass,
        Action::TakeSkat,
    ] {
        game.apply(action).expect("legal bidding");
    }
    Some(game)
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_lost_pickup_is_said_before_any_game_is_recommended() {
    let (mut hands, mut lost_hands, mut nulls) = (0, 0, 0);
    for seed in 0.. {
        let Some(mut game) = picked_up(seed) else {
            continue;
        };
        hands += 1;
        let seat = Seat::Mittelhand;
        let advice = advise(&game.view(seat), BUDGET, seed, None)
            .and_then(|e| e.discard_advice)
            .expect("discard advice");
        let best = &advice.best;
        assert_eq!(
            advice.lost.is_some(),
            best.win_chance < WEAK_WIN_CHANCE,
            "seed {seed}: {}",
            best.win_chance
        );
        if let Some(lost) = &advice.lost {
            lost_hands += 1;
            assert_eq!(lost.real_chance, best.win_chance >= REAL_CHANCE);
            if let Some(hope) = &lost.hope {
                assert!(!lost.real_chance, "seed {seed}");
                assert!(hope.candidate.win_chance >= REAL_CHANCE, "seed {seed}");
            }
        }
        // No hopeless Null as a normal recommendation.
        if best.game == GameType::Null && best.win_chance < REAL_CHANCE {
            nulls += 1;
            assert!(advice.lost.as_ref().is_some_and(|l| !l.real_chance));
        }
        game.apply(Action::Discard(best.cards)).expect("legal");
        let view = game.view(seat);
        let plan = coach_plan(&view, BUDGET, seed, None).expect("an Ansage");
        let said = declaration::advise(&plan, view.hand).expect("advice");
        assert_eq!(said.lost.is_some(), said.weak, "seed {seed}");
        if said.announcement.game == GameType::Null && said.win_percent < 20 {
            assert!(said.lost.is_some_and(|l| !l.real_chance), "seed {seed}");
        }
        if hands == 30 {
            break;
        }
    }
    println!("{hands} weak hands: {lost_hands} lost after the pickup, {nulls} hopeless Nulls");
    assert!(lost_hands >= 10, "{lost_hands}");
}

/// Mittelhand holds the bid at `bid`, before Hand or pickup.
fn holding(seed: u64, bid: u16) -> Game {
    let mut game = Game::new(seed, RuleConfig::default());
    for action in [Action::Bid(bid), Action::Pass, Action::Pass] {
        game.apply(action).expect("legal bidding");
    }
    game
}

/// At high bids the pickup answer never names a probably lost Hand game while
/// picking up loses less, and a "does not surely reach your bid" reason is true
/// for every game of that way of playing.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_high_bid_never_leads_into_a_worse_hand_game() {
    let (mut hands, mut lost_takes) = (0, 0);
    for seed in 0..40 {
        for bid in [24, 33] {
            let view = holding(seed, bid).view(Seat::Mittelhand);
            let plan = evaluate_bidding(&view, None).expect("a plan");
            let advice = advise_pickup(&plan, view.bid, None).expect("an answer");
            let pickup = advice.pickup.expect("the pickup answer");
            let chosen = plan
                .reached
                .iter()
                .find(|o| o.game == advice.game && o.hand == advice.hand)
                .expect("the named option");
            let reaches = |hand| {
                plan.reached
                    .iter()
                    .any(|o| o.hand == hand && o.reaches_bid())
            };
            if pickup.lost && advice.hand {
                for o in plan.reached.iter().filter(|o| !o.hand) {
                    assert!(
                        o.expected_score <= chosen.expected_score,
                        "seed {seed} bid {bid}: Hand {chosen:?} against {o:?}"
                    );
                }
            }
            match advice.reason {
                HandReason::PickupShort => assert!(!reaches(false), "seed {seed} bid {bid}"),
                HandReason::HandShort => assert!(!reaches(true), "seed {seed} bid {bid}"),
                _ => {}
            }
            hands += 1;
            lost_takes += u32::from(pickup.lost && !advice.hand);
        }
    }
    println!("{hands} high bids: {lost_takes} lost ones picked up");
    assert!(lost_takes >= 10, "{lost_takes}");
}

/// `true` if `skat-core` accepts the announcement of `game` after taking the
/// decision `hand` in `held`.
fn can_announce(held: &Game, game: GameType, hand: bool) -> bool {
    let mut held = held.clone();
    if hand {
        held.apply(Action::Hand).expect("Hand");
    } else {
        held.apply(Action::TakeSkat).expect("pickup");
        let cards = held.view(Seat::Mittelhand).hand;
        let put: CardSet = cards.iter().take(2).collect();
        held.apply(Action::Discard(put)).expect("discard");
    }
    held.apply(Action::Announce(Announcement::plain(game)))
        .is_ok()
}

/// Above the value of a Null no answer is built on one: the game named, the
/// one it is close to and every option the review compares with can be
/// announced at the bid, and reason and warning speak of that game.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_pickup_answer_names_only_games_that_can_be_announced() {
    let standing = Standing {
        totals: [40, -30, 10],
        own: Seat::Mittelhand,
        after: 2,
    };
    for seed in 1000..1012 {
        for bid in [24, 36, 46] {
            let held = holding(seed, bid);
            let view = held.view(Seat::Mittelhand);
            let plan = evaluate_bidding(&view, None).expect("a plan");
            // The review measures the gap on its own samples.
            let review = evaluate(&view, BUDGET, seed, None).expect("a plan");
            for o in plan.reached.iter().chain(&review.reached) {
                assert!(
                    can_announce(&held, o.game, o.hand),
                    "seed {seed} bid {bid}: {:?} Hand {}",
                    o.game,
                    o.hand
                );
            }
            for hand in [false, true] {
                assert!(review.reached.iter().any(|o| o.hand == hand));
            }
            for standing in [None, Some(&standing)] {
                let at = format!("seed {seed} bid {bid} standing {}", standing.is_some());
                let advice = advise_pickup(&plan, bid, standing).expect("an answer");
                let pickup = advice.pickup.expect("the pickup answer");
                assert!(can_announce(&held, advice.game, advice.hand), "{at}");
                if let Some(close) = advice.close {
                    assert!(can_announce(&held, close.game, close.hand), "{at}");
                }
                let chosen = plan
                    .reached
                    .iter()
                    .find(|o| o.game == advice.game && o.hand == advice.hand)
                    .expect("the named option");
                match advice.reason {
                    HandReason::PickupGap(_) => {
                        assert!(!advice.hand && advice.game != GameType::Null, "{at}")
                    }
                    HandReason::PickupHelps | HandReason::PickupShort => {
                        assert!(!advice.hand, "{at}")
                    }
                    _ => assert!(advice.hand, "{at}"),
                }
                assert_eq!(pickup.lost, chosen.win_chance < WEAK_WIN_CHANCE, "{at}");
                // "Not with every Skat" only while it mostly does reach.
                if pickup.bid_risk {
                    assert_eq!(pickup.bid_rare, chosen.overbid_chance >= 0.5, "{at}");
                    assert!(chosen.overbid_chance > 0.0, "{at}");
                }
                assert_eq!(
                    pickup.overbids,
                    !plan.reached.iter().any(ReachedOption::advisable),
                    "{at}"
                );
            }
        }
    }
}

/// At the Reizen no bid rests on a Null it exceeds: a strong Null hand is not
/// advised to bid on as if every bid won with it.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn no_bid_rests_on_a_null_below_it() {
    let null_value = |hand| {
        Contract::new(Announcement::plain(GameType::Null), hand)
            .null_value()
            .expect("a Null")
    };
    let (mut hands, mut nulls) = (0, 0);
    for seed in 0.. {
        let mut game = Game::new(seed, RuleConfig::default());
        game.apply(Action::Bid(18)).expect("opening bid");
        let view = game.view(Seat::Vorhand);
        // Own cards no Null opponent can force into a trick.
        if !standing_and_losers(GameType::Null, view.hand).1.is_empty() {
            continue;
        }
        hands += 1;
        let plan = evaluate_bidding(&view, None).expect("a plan");
        for b in plan.bids.iter().filter(|b| b.game == GameType::Null) {
            assert!(b.bid <= null_value(b.hand), "seed {seed}: {b:?}");
        }
        let advice = advise_bid(&plan).expect("advice");
        if advice.game == GameType::Null {
            nulls += 1;
            if advice.above.is_none() {
                assert!(
                    advice.limit <= null_value(advice.hand),
                    "seed {seed}: {advice:?}"
                );
            }
        }
        if hands == 6 {
            break;
        }
    }
    assert!(nulls >= 3, "{nulls}");
}
