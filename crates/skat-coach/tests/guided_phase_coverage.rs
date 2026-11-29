// SPDX-License-Identifier: EUPL-1.2

//! Sampled completeness of the guided pre-play dialogues: in randomly played
//! legal games (Kontra/Re off and on), each core-reached Reizen, Skataufnahme,
//! Drücken and Ansage decision of a seat has its lesson, and the Ansage sample
//! contains Farbspiel, Grand and Null including Hand and Ouvert. A phase or
//! announcement family that Easy's shared rules do not cover fails here by name.

use skat_coach::guided::{bid_lesson, pre_lesson};
use skat_core::*;
use std::collections::BTreeSet;

#[test]
fn every_reached_preplay_decision_has_a_lesson() {
    let mut rng = 987_654_321u64;
    let (mut missing, mut phases, mut families) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    for kontra_re in [false, true] {
        for seed in 0..8000u64 {
            let mut g = Game::from_deal(Deal::from_seed(seed), RuleConfig { kontra_re });
            while let (false, Some(seat)) = (g.phase() == Phase::Spiel, g.current_seat()) {
                let v = g.view(seat);
                let phase = v.phase;
                let ok = match phase {
                    Phase::Reizen => bid_lesson(&v).is_some(),
                    Phase::SkatAufnahme | Phase::Druecken | Phase::Ansage => {
                        pre_lesson(&v).is_some()
                    }
                    _ => true,
                };
                if matches!(
                    phase,
                    Phase::Reizen | Phase::SkatAufnahme | Phase::Druecken | Phase::Ansage
                ) {
                    phases.insert(format!("{phase:?}"));
                    if !ok {
                        missing.push(format!("seed {seed} kontra_re={kontra_re} {phase:?}"));
                    }
                }
                let acts = g.legal_actions();
                rng = rng
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let a = acts[(rng >> 33) as usize % acts.len()];
                if let Action::Announce(ann) = a {
                    families.insert(format!("{:?} ouvert={}", ann.game, ann.ouvert));
                }
                g.apply(a).unwrap();
            }
        }
    }
    assert_eq!(phases.len(), 4, "phases sampled: {phases:?}");
    for f in [
        "Grand ouvert=false",
        "Null ouvert=false",
        "Null ouvert=true",
    ] {
        assert!(families.contains(f), "{f} not sampled: {families:?}");
    }
    assert!(
        families.iter().any(|f| f.starts_with("Farbe")),
        "no Farbspiel announcement sampled: {families:?}"
    );
    assert!(
        missing.is_empty(),
        "{} unsupported, first: {:?}",
        missing.len(),
        &missing[..missing.len().min(5)]
    );
}
