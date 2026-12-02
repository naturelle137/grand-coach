// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::PracticeQuestion;
use skat_analysis::augen_target::Settled;
use skat_analysis::sampling::HiddenCards;
use skat_core::{CardSet, GameType, Rank, Suit};
use std::collections::BTreeSet;

fn view_of(p: &FreshPosition) -> &PlayerView {
    let v = p.position().view();
    assert!(v.declarer_cards.is_none());
    assert!(serde_json::to_string(p).is_ok());
    v
}

fn worlds(view: &PlayerView) -> Option<Vec<skat_analysis::sampling::World>> {
    HiddenCards::from_view(view).ok()?.enumerate(200_000)
}

/// Card Augen from the ISkO values, independent of the engine.
fn augen(set: CardSet) -> u8 {
    set.iter()
        .map(|c| match c.rank() {
            Rank::Ass => 11,
            Rank::Zehn => 10,
            Rank::Koenig => 4,
            Rank::Dame => 3,
            Rank::Bube => 2,
            _ => 0,
        })
        .sum()
}

/// Augen reference: the Skat counts for the declarer, every remaining trick
/// can go to either side. Smallest Skat from the enumerated distributions.
fn augen_reference(view: &PlayerView, side: TargetSide) -> Option<(u8, u8)> {
    let declarer = view.declarer?;
    let (mut won_d, mut won_f) = (0u8, 0u8);
    for t in &view.tricks {
        let a: u8 = augen(t.cards.iter().copied().collect());
        if t.winner == declarer {
            won_d += a;
        } else {
            won_f += a;
        }
    }
    let skat_min = match view.own_skat.filter(|_| view.seat == declarer) {
        Some(s) if !view.contract?.hand => augen(s),
        _ => worlds(view)?.iter().map(|w| augen(w.skat)).min()?,
    };
    Some(match side {
        TargetSide::Declarer => (won_d + skat_min, 120 - won_f),
        TargetSide::Defenders => (won_f, 120 - won_d - skat_min),
    })
}

/// Trumpf count range of `seat` over every compatible distribution.
fn range_reference(view: &PlayerView, seat: Seat) -> Option<(u8, u8)> {
    let trumps = match view.contract?.game {
        GameType::Farbe(s) => {
            let mut set: CardSet = [Suit::Kreuz, Suit::Pik, Suit::Herz, Suit::Karo]
                .into_iter()
                .map(|s| skat_core::Card::new(s, Rank::Bube))
                .collect();
            for c in Suit::ALL.into_iter().flat_map(|su| {
                [
                    Rank::Ass,
                    Rank::Zehn,
                    Rank::Koenig,
                    Rank::Dame,
                    Rank::Neun,
                    Rank::Acht,
                    Rank::Sieben,
                ]
                .map(move |r| skat_core::Card::new(su, r))
            }) {
                if c.suit() == s {
                    set.insert(c);
                }
            }
            set
        }
        GameType::Grand => [Suit::Kreuz, Suit::Pik, Suit::Herz, Suit::Karo]
            .into_iter()
            .map(|s| skat_core::Card::new(s, Rank::Bube))
            .collect(),
        GameType::Null => return None,
    };
    let counts: Vec<u8> = worlds(view)?
        .iter()
        .map(|w| (w.hands[seat.index()] & trumps).len() as u8)
        .collect();
    Some((*counts.iter().min()?, *counts.iter().max()?))
}

#[test]
fn same_seed_same_position_and_only_the_permitted_view() {
    let mut found = [0; 2];
    for seed in 0..20 {
        let a = augen_target_position(seed);
        assert_eq!(a, augen_target_position(seed));
        if let Some(p) = a {
            found[0] += 1;
            assert_eq!(p.family(), PracticeFamily::AugenTarget);
            view_of(&p);
        }
        let b = trumpf_range_position(seed);
        assert_eq!(b, trumpf_range_position(seed));
        if let Some(p) = b {
            found[1] += 1;
            assert_eq!(p.family(), PracticeFamily::TrumpfRange);
            let v = view_of(&p);
            assert_ne!(v.declarer, Some(v.seat));
        }
    }
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
fn augen_answers_match_reference_and_vary() {
    let (mut settled, mut sides, mut thresholds, mut checked) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..200 {
        let Some(p) = augen_target_position(seed * 65) else {
            continue;
        };
        let PracticeQuestion::AugenTarget { side, threshold } = p.position().question() else {
            panic!("question")
        };
        let PracticeFeedback::AugenTarget { range: Some(r), .. } = p.position().feedback() else {
            panic!("feedback")
        };
        let i = THRESHOLDS.iter().position(|&t| t == threshold).unwrap();
        settled.insert(r.settled[i] as u8);
        sides.insert(side as u8);
        thresholds.insert(threshold);
        let Some((lo, hi)) = augen_reference(view_of(&p), side) else {
            continue;
        };
        assert_eq!((r.min, r.max), (lo, hi), "seed {seed}");
        let expected = if lo >= threshold {
            Settled::Reached
        } else if hi < threshold {
            Settled::Missed
        } else {
            Settled::Open
        };
        assert_eq!(r.settled[i], expected, "seed {seed}");
        checked += 1;
    }
    assert!(checked >= 30, "{checked}");
    assert!(settled.len() >= 2, "{settled:?}");
    assert_eq!(sides.len(), 2);
    assert!(thresholds.len() >= 2, "{thresholds:?}");
}

#[test]
fn range_answers_match_enumeration_and_vary() {
    let (mut answers, mut whose_set, mut bounds, mut checked) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..200 {
        let Some(p) = trumpf_range_position(seed * 65) else {
            continue;
        };
        let PracticeQuestion::TrumpfRange { whose, seat, bound } = p.position().question() else {
            panic!("question")
        };
        let PracticeFeedback::TrumpfRange {
            evidence: Some(e), ..
        } = p.position().feedback()
        else {
            panic!("feedback")
        };
        assert_eq!(e.seat, seat);
        whose_set.insert(whose as u8);
        bounds.insert(bound as u8);
        answers.insert(bound.count(&e));
        let Some((lo, hi)) = range_reference(view_of(&p), seat) else {
            continue; // too many distributions to enumerate
        };
        assert_eq!((e.min, e.max), (lo, hi), "seed {seed}");
        checked += 1;
    }
    assert!(checked >= 20, "{checked}");
    assert!(answers.len() >= 3, "{answers:?}");
    assert_eq!(whose_set.len(), 2);
    assert_eq!(bounds.len(), 2);
}
