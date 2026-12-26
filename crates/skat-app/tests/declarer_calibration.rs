// SPDX-License-Identifier: EUPL-1.2

//! Calibration of the declarer model in card play (#809): on fixed seeded
//! deals the hidden-card distributions are compared with the real deals,
//! against the uniform draws the model replaces.

use skat_ai::{Level, Opponent, Profile};
use skat_analysis::declarer::HiddenModel;
use skat_analysis::reading::{Cause, locations};
use skat_analysis::sampling::Place;
use skat_analysis::{Assumption, Budget, analyze, analyze_modelled};
use skat_core::{Game, KontraLevel, Phase, RuleConfig, Seat};

/// Easy players as before the bidding by hand value (#804): rules of thumb,
/// with Hand, pickup and announcement from the hand evaluation, so the declarer
/// is not only the policy the model assumes. The seeded deals stay those the
/// model was measured on.
fn easy(seed: u64, game: &mut Game) -> bool {
    let Some(seat) = game.current_seat() else {
        return false;
    };
    let player = Opponent {
        profile: Profile {
            bidding: None,
            ..Level::Easy.profile()
        },
        seed: seed ^ (seat.index() as u64 + 1),
    };
    let d = player.decide(&game.view(seat), None).expect("a decision");
    game.apply(d.action).expect("legal");
    true
}

/// Sum of the negative log probabilities of the real places of all hidden
/// cards, and their number.
fn log_loss(game: &Game, seat: Seat, seed: u64, model: HiddenModel) -> (f64, u32) {
    let all = game.omniscient_view();
    let (mut loss, mut cards) = (0.0, 0);
    for (card, places) in locations(&game.view(seat), 200, seed, model) {
        let real = Seat::ALL
            .into_iter()
            .find(|s| all.hands[s.index()].contains(card))
            .map_or(Place::Skat, Place::Seat);
        let p = places.iter().find(|p| p.0 == real).map_or(0.0, |p| p.1);
        loss -= p.max(1.0 / 400.0).ln();
        cards += 1;
    }
    (loss, cards)
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn defender_reading_and_declarer_after_kontra_beat_uniform_draws() {
    let models = [HiddenModel::Uniform, HiddenModel::Play];
    // [defender, declarer facing Kontra]: log loss per model, and cards.
    let (mut loss, mut cards) = ([[0.0; 2]; 2], [0u32; 2]);
    let mut seed = 0;
    let (mut defender_deals, mut kontra_deals) = (0, 0);
    while kontra_deals < 12 {
        seed += 1;
        assert!(seed < 2_000, "{kontra_deals} Kontra deals");
        let mut game = Game::new(seed, RuleConfig { kontra_re: true });
        while game.phase() != Phase::Spiel && easy(seed, &mut game) {}
        if game.phase() != Phase::Spiel {
            continue;
        }
        let (mut measured, mut faced) = (false, false);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let declares = view.declarer == Some(seat);
            let kontra = declares && view.kontra != KontraLevel::None;
            // Every defender decision of the first deals; the declarer only
            // after a Kontra.
            let slot = if kontra {
                Some(1)
            } else {
                (!declares && defender_deals < 40).then_some(0)
            };
            if let Some(slot) = slot
                && view.tricks.len() < 9
            {
                for (m, model) in models.into_iter().enumerate() {
                    let (l, n) = log_loss(&game, seat, seed, model);
                    loss[slot][m] += l;
                    if m == 0 {
                        cards[slot] += n;
                    }
                }
                measured |= slot == 0;
                faced |= slot == 1;
            }
            easy(seed, &mut game);
        }
        defender_deals += u32::from(measured);
        kontra_deals += u32::from(faced);
    }
    for slot in 0..2 {
        let n = f64::from(cards[slot]);
        let (uniform, play) = (loss[slot][0] / n, loss[slot][1] / n);
        eprintln!("slot {slot}: uniform {uniform:.4}, conditioned {play:.4}, {n} cards");
        assert!(play < uniform, "slot {slot}: {play} vs {uniform}");
    }
}

#[test]
fn card_play_names_the_model_it_conditions_on() {
    let budget = Budget {
        samples: 4,
        nodes_per_task: 1_000_000,
    };
    let mut game = Game::new(1, RuleConfig::default());
    let mut seed = 1;
    while game.phase() != Phase::Spiel {
        if !easy(seed, &mut game) {
            seed += 1;
            game = Game::new(seed, RuleConfig::default());
        }
    }
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.tricks.len() == 3 {
            break;
        }
        easy(seed, &mut game);
    }
    let declarer = game.view(Seat::Vorhand).declarer.expect("declarer");
    let defender = Seat::ALL
        .into_iter()
        .find(|&s| s != declarer)
        .expect("a defender");
    let has = |seat: Seat, a: &[Assumption]| {
        (
            a.contains(&Assumption::DeclarerModel),
            a.contains(&Assumption::KontraModel),
            seat,
        )
    };
    let d = analyze(&game.view(defender), budget, 1, None).expect("analysis");
    assert_eq!(has(defender, &d.assumptions), (true, false, defender));
    // The conditioned draws are not uniform, and the text must not say so.
    assert!(!d.assumptions.contains(&Assumption::UniformHiddenCards));
    let own = analyze(&game.view(declarer), budget, 1, None).expect("analysis");
    assert_eq!(has(declarer, &own.assumptions), (false, false, declarer));
    let off = analyze_modelled(&game.view(defender), budget, 1, None, HiddenModel::Uniform)
        .expect("analysis");
    assert_eq!(has(defender, &off.assumptions), (false, false, defender));
    assert!(off.assumptions.contains(&Assumption::UniformHiddenCards));
}

/// Seed 101 is a Kontra deal whose declarer reads cards from it: the
/// evidence is the Kontra, never the viewer's own bid.
#[test]
fn declarer_facing_kontra_reads_from_the_kontra() {
    let budget = Budget {
        samples: 4,
        nodes_per_task: 1_000_000,
    };
    let seed = 101;
    let mut game = Game::new(seed, RuleConfig { kontra_re: true });
    let mut by_kontra = 0;
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let declares = view.declarer == Some(seat) && view.phase == Phase::Spiel;
        if declares && view.kontra != KontraLevel::None && view.tricks.len() < 3 {
            let analysis = analyze(&view, budget, seed, None).expect("analysis");
            for reading in analysis.readings {
                assert_ne!(reading.cause, Cause::Declarer { seat }, "{reading:?}");
                by_kontra += u32::from(reading.cause == Cause::Kontra);
            }
        }
        easy(seed, &mut game);
    }
    assert!(by_kontra > 0);
}
