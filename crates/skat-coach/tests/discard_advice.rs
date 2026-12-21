// SPDX-License-Identifier: EUPL-1.2

//! Requested discard advice on sampled pickup positions.

use skat_analysis::Budget;
use skat_coach::{Stage, advise, hints};
use skat_core::{Action, Game, RuleConfig};

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn thirty_pickups_produce_cards_game_and_fact_or_close_alternative() {
    for seed in 0..30 {
        let mut game = Game::new(seed, RuleConfig::default());
        for action in [
            Action::Bid(18),
            Action::Pass,
            Action::Pass,
            Action::TakeSkat,
        ] {
            game.apply(action).unwrap();
        }
        let view = game.view(game.current_seat().unwrap());
        let explanation = advise(
            &view,
            Budget {
                samples: 2,
                nodes_per_task: 20_000,
            },
            seed + 100,
            None,
        )
        .unwrap();
        let advice = hints(&explanation, Stage::Considerations)
            .discard_advice
            .unwrap();
        assert_eq!(advice.best.cards.len(), 2);
        assert!(advice.best.cards.is_subset(view.hand));
        assert!(
            !advice.best.reasons.is_empty() || advice.alternative.is_some(),
            "seed {seed}"
        );
        if let Some(other) = &advice.alternative {
            assert!(advice.best.mean >= other.mean);
            assert!(advice.best.mean - other.mean <= skat_coach::DISCARD_CLOSE_POINTS);
        }
    }
}
