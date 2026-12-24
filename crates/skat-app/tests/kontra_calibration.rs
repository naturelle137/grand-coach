// SPDX-License-Identifier: EUPL-1.2

//! Calibration of the defender's Kontra analysis (#807): on fixed seeded
//! deals the declarer win share the coach works with is compared with how
//! those same games end when the baseline plays them out.

use skat_ai::BaselineOpponent;
use skat_analysis::sampling::Place;
use skat_analysis::{Assumption, Budget};
use skat_coach::advise;
use skat_coach::kontra::{EVEN_HIGH, KontraCall, advise as advise_kontra};
use skat_core::{Action, Game, PlayerView, RuleConfig};

/// Deals `0..DEALS`; those with a defender's Kontra decision count.
const DEALS: u64 = 120;
const BUDGET: Budget = Budget {
    samples: 16,
    nodes_per_task: 100_000_000,
};

/// The first defender's Kontra decision of `seed` and whether the declarer
/// then wins the game, played out by the baseline without any Kontra.
fn decision(seed: u64) -> Option<(PlayerView, bool)> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: true });
    let mut first = None;
    while let Some(seat) = game.current_seat() {
        let mut view = game.view(seat);
        if first.is_none() && view.legal_actions.contains(&Action::Kontra) {
            first = Some(view.clone());
        }
        view.legal_actions.retain(|a| *a != Action::Kontra);
        let action = BaselineOpponent.decide(&view).expect("an action");
        game.apply(action).expect("legal");
    }
    Some((first?, game.result()?.won))
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn declarer_share_matches_how_the_games_end() {
    let (mut positions, mut won, mut shares) = (0u32, 0u32, 0u32);
    let (mut said, mut said_won, mut favourites, mut favourites_won) = (0u32, 0u32, 0u32, 0u32);
    for seed in 0..DEALS {
        let Some((view, declarer_won)) = decision(seed) else {
            continue;
        };
        let e = advise(&view, BUDGET, seed, None).expect("analysis");
        assert!(e.assumptions.contains(&Assumption::DeclarerModel));
        let a = advise_kontra(&view, &e).expect("advice");
        assert_eq!(a.call, KontraCall::Kontra);
        positions += 1;
        won += u32::from(declarer_won);
        shares += u32::from(a.declarer_percent);
        if a.say {
            assert!(a.declarer_percent <= EVEN_HIGH, "seed {seed}: {a:?}");
            said += 1;
            said_won += u32::from(declarer_won);
        }
        // Two thirds and more: a clear favourite.
        if a.declarer_percent >= 67 {
            assert!(!a.say, "seed {seed}: {a:?}");
            favourites += 1;
            favourites_won += u32::from(declarer_won);
        }
    }
    let actual = 100 * won / positions;
    let share = shares / positions;
    eprintln!(
        "positions {positions}: actual {actual} %, share {share} %, Kontra {said} (declarer won {said_won}), favourite {favourites} (declarer won {favourites_won})"
    );
    assert!(positions >= 60, "{positions}");
    assert!(
        share.abs_diff(actual) <= 10,
        "share {share}, actual {actual}"
    );
    // Where Kontra is advised the declarer loses more often than not, where
    // it calls the declarer a clear favourite the declarer mostly wins.
    assert!(said > 0 && 2 * said_won < said, "{said_won} of {said}");
    assert!(
        favourites > 0 && 2 * favourites_won > favourites,
        "{favourites_won} of {favourites}"
    );
}

/// The card reading (#793) samples like the Kontra analysis (#807): the
/// declarer who announced is the likeliest holder of nearly every hidden
/// trump. Uniform sampling makes it so for under two thirds of them.
#[test]
fn card_reading_shares_the_declarer_model() {
    let (mut trumps, mut declarers) = (0u32, 0u32);
    for seed in 0..12 {
        let Some((view, _)) = decision(seed) else {
            continue;
        };
        let (declarer, game) = (view.declarer.unwrap(), view.contract.unwrap().game);
        for (card, place, _, _) in skat_analysis::reading::chances(&view, 100, seed) {
            if game.is_trump(card) {
                trumps += 1;
                declarers += u32::from(place == Place::Seat(declarer));
            }
        }
    }
    assert!(trumps >= 30, "{trumps}");
    assert!(5 * declarers >= 4 * trumps, "{declarers} of {trumps}");
}
