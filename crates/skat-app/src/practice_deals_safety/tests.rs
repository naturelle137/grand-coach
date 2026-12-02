// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{Facet, PracticeFeedback, PracticeQuestion};
use skat_analysis::partner_takes::PartnerTakes;
use skat_analysis::sampling::{HiddenCards, World};
use skat_core::{CardSet, Seat, trick_winner};
use std::collections::BTreeSet;

fn worlds(view: &PlayerView) -> Option<Vec<World>> {
    HiddenCards::from_view(view).ok()?.enumerate(20_000)
}

/// Specification in plain code: over every compatible distribution, can a
/// later defender beat `card` by a higher card of the led class or by a
/// Trumpf without a card of that class? `(any, higher, trumping)`.
fn safety_reference(view: &PlayerView, card: Card) -> Option<[Facet; 3]> {
    let ws = worlds(view)?;
    let game = view.contract?.game;
    let declarer = view.seat;
    let led = view.current_trick.led().unwrap_or(card);
    let class = game.cards_of(game.follow(led));
    let later: Vec<Seat> = if view.current_trick.is_empty() {
        Seat::ALL.into_iter().filter(|&s| s != declarer).collect()
    } else {
        Seat::ALL
            .into_iter()
            .filter(|&s| s != declarer && Some(s) != view.current_trick.leader)
            .collect()
    };
    let mut n = [0usize; 3];
    for w in &ws {
        let (mut higher, mut trump) = (false, false);
        for &s in &later {
            let hand = w.hands[s.index()];
            let follow = hand & class;
            higher |= follow.iter().any(|c| game.beats(c, card, led));
            trump |= follow.is_empty()
                && !game.is_trump(led)
                && hand
                    .iter()
                    .any(|c| game.is_trump(c) && game.beats(c, card, led));
        }
        n[0] += usize::from(higher || trump);
        n[1] += usize::from(higher);
        n[2] += usize::from(trump);
    }
    Some(n.map(|k| match k {
        0 => Facet::Absent,
        k if k == ws.len() => Facet::Certain,
        _ => Facet::Possible,
    }))
}

/// Specification in plain code: over every compatible distribution and every
/// legal pair of plays of the two later seats, does the partner win the trick?
fn lead_reference(view: &PlayerView, lead: Card) -> Option<PartnerTakes> {
    let ws = worlds(view)?;
    let game = view.contract?.game;
    let declarer = view.declarer?;
    let partner = Seat::ALL
        .into_iter()
        .find(|&s| s != view.seat && s != declarer)?;
    let declarer_second = Seat::from_index(view.seat.index() + 1) == declarer;
    let class = game.cards_of(game.follow(lead));
    let legal = |h: CardSet| if (h & class).is_empty() { h } else { h & class };
    let (mut wins, mut loses) = (false, false);
    for w in &ws {
        for pc in legal(w.hands[partner.index()]).iter() {
            for dc in legal(w.hands[declarer.index()]).iter() {
                let (cards, partner_at) = if declarer_second {
                    ([lead, dc, pc], 2)
                } else {
                    ([lead, pc, dc], 1)
                };
                let won = trick_winner(game, cards) == partner_at;
                wins |= won;
                loses |= !won;
            }
        }
    }
    match (wins, loses) {
        (true, false) => Some(PartnerTakes::Certain),
        (true, true) => Some(PartnerTakes::Possible),
        (false, true) => Some(PartnerTakes::Absent),
        _ => None,
    }
}

#[test]
fn same_seed_same_position_and_permitted_view_only() {
    let mut found = [0; 2];
    for seed in 0..24 {
        for (i, (f, family)) in [
            (
                trick_safety_position as fn(u64) -> Option<FreshPosition>,
                PracticeFamily::TrickSafety,
            ),
            (partner_lead_position, PracticeFamily::PartnerLead),
        ]
        .into_iter()
        .enumerate()
        {
            let a = f(seed);
            assert_eq!(a, f(seed));
            let Some(p) = a else { continue };
            found[i] += 1;
            assert_eq!(p.family(), family);
            let v = p.position().view();
            let c = v.contract.unwrap();
            assert!(!c.ouvert && c.game != GameType::Null);
            assert!(v.declarer_cards.is_none());
            assert_eq!(v.declarer == Some(v.seat), i == 0);
            assert!(serde_json::to_string(&p).is_ok());
        }
    }
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
fn trick_safety_matches_enumeration_and_varies() {
    let (mut answers, mut aspects, mut second) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut checked = 0;
    for seed in 0..1500 {
        let Some(p) = trick_safety_position(seed * 64) else {
            continue;
        };
        let PracticeQuestion::TrickSafety {
            action: Action::Play(card),
            aspect,
        } = p.position().question()
        else {
            panic!("question")
        };
        let view = p.position().view();
        let Some(expected) = safety_reference(view, card) else {
            continue; // too many distributions to enumerate
        };
        let PracticeFeedback::TrickSafety { facts: Some(f), .. } = p.position().feedback() else {
            panic!("feedback")
        };
        assert_eq!([f.any, f.higher, f.trumping], expected, "seed {seed}");
        let asked = expected[match aspect {
            SafetyAspect::Any => 0,
            SafetyAspect::Higher => 1,
            SafetyAspect::Trumping => 2,
        }];
        checked += 1;
        answers.insert(asked as u8);
        aspects.insert(aspect as u8);
        second.insert(view.current_trick.len());
    }
    assert!(checked >= 50, "{checked}");
    assert_eq!(answers.len(), 3, "{answers:?}");
    assert_eq!(aspects.len(), 3, "{aspects:?}");
    assert_eq!(second.len(), 2, "{second:?}");
}

/// Compare the generator with the enumeration over `seeds`; the answers and
/// seats seen.
fn check_leads(seeds: u64) -> (BTreeSet<u8>, BTreeSet<usize>) {
    let (mut answers, mut seats) = (BTreeSet::new(), BTreeSet::new());
    let mut checked = 0;
    for seed in 0..seeds {
        let Some(p) = partner_lead_position(seed * 64) else {
            continue;
        };
        let PracticeQuestion::PartnerLead {
            action: Action::Play(card),
        } = p.position().question()
        else {
            panic!("question")
        };
        let view = p.position().view();
        let Some(expected) = lead_reference(view, card) else {
            continue; // too many distributions to enumerate
        };
        let PracticeFeedback::PartnerLead(Some(found)) = p.position().feedback() else {
            panic!("feedback")
        };
        assert_eq!(found, expected, "seed {seed}");
        checked += 1;
        answers.insert(expected as u8);
        seats.insert(view.seat.index());
    }
    assert!(checked >= seeds / 30, "{checked}");
    (answers, seats)
}

#[test]
fn partner_lead_matches_enumeration() {
    let (answers, seats) = check_leads(300);
    assert!(answers.len() >= 2, "{answers:?}");
    assert_eq!(seats.len(), 3, "{seats:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn partner_lead_matches_enumeration_and_all_answers_occur() {
    let (answers, _) = check_leads(6000);
    assert_eq!(answers.len(), 3, "{answers:?}");
}
