// SPDX-License-Identifier: EUPL-1.2

//! Compare the shared sampled recommendation with Strong's actual rule.

use skat_ai::{Level, Opponent};
use skat_analysis::discard_advice::rank;
use skat_core::{Action, Game, RuleConfig};

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn strong_discard_disagreements_on_thirty_seeded_pickups() {
    let strong = Opponent::new(Level::Strong, 9);
    let mut disagreements = 0;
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
        let recommendation = rank(&view, 2, seed + 100, None).unwrap();
        let choice = strong.decide(&view, None).unwrap().action;
        disagreements += usize::from(choice != Action::Discard(recommendation[0].cards));
    }
    eprintln!("Strong rule disagreements: {disagreements}/30");
}
