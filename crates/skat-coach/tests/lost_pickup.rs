// SPDX-License-Identifier: EUPL-1.2

//! A pickup that did not help (#860): on seeded weak hands the discard and
//! declaration advice say that the game is probably lost, and a hopeless Null
//! is never named without saying so.

use skat_analysis::Budget;
use skat_analysis::declaration_plan::coach_plan;
use skat_analysis::hand_plan::{REAL_CHANCE, WEAK_WIN_CHANCE};
use skat_coach::advise;
use skat_coach::declaration;
use skat_core::{Action, Game, GameType, Rank, RuleConfig, Seat};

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
