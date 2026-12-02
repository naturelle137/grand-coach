// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
use skat_analysis::public_reading::Following;
use skat_core::{Card, CardSet, Follow};
use std::collections::{BTreeSet, HashMap};

/// Plain counting over every placement of `unseen` into places of the given
/// sizes (V, M, H, Skat) that respects the voids: per seat, whether some or
/// all placements give it a card of `class`. A seat in `fixed` already holds
/// its hand (removed from `unseen`) and answers by `holds`.
fn enumerate(
    unseen: &[Card],
    sizes: [usize; 4],
    voids: [CardSet; 3],
    class: CardSet,
    fixed: Option<(usize, bool)>,
) -> [Following; 3] {
    let mut states: HashMap<([usize; 4], [bool; 3]), u128> = HashMap::new();
    states.insert((sizes, [false; 3]), 1);
    for &card in unseen {
        let mut next = HashMap::new();
        for ((left, got), n) in states {
            for place in 0..4 {
                if left[place] == 0 || (place < 3 && voids[place].contains(card)) {
                    continue;
                }
                let (mut left, mut got) = (left, got);
                left[place] -= 1;
                if place < 3 && class.contains(card) {
                    got[place] = true;
                }
                *next.entry((left, got)).or_insert(0) += n;
            }
        }
        states = next;
    }
    let total: u128 = states.values().sum();
    assert!(total > 0, "no compatible distribution");
    let mut with = [0u128; 3];
    for ((_, got), n) in &states {
        for seat in 0..3 {
            if got[seat] {
                with[seat] += n;
            }
        }
    }
    let mut out = with.map(|n| match n {
        0 => Following::Absent,
        n if n == total => Following::Certain,
        _ => Following::Possible,
    });
    if let Some((seat, holds)) = fixed {
        out[seat] = if holds {
            Following::Certain
        } else {
            Following::Absent
        };
    }
    out
}

/// Both answers of a position, from independent enumeration.
fn reference(view: &PlayerView, suit: Suit) -> ([Following; 3], [Following; 3]) {
    let game = view.contract.unwrap().game;
    let class = game.cards_of(Follow::Farbe(suit));
    let played: CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
    let sizes = view.hand_sizes.map(usize::from);
    let voids = view.proven_voids();
    let all: Vec<Card> = (CardSet::ALL - played).iter().collect();
    let public = enumerate(&all, [sizes[0], sizes[1], sizes[2], 2], voids, class, None);
    // Own cards, and for the declarer the own discard, are known.
    let known = view.hand | view.own_skat.unwrap_or(CardSet::EMPTY);
    let others: Vec<Card> = all
        .iter()
        .copied()
        .filter(|c| !known.contains(*c))
        .collect();
    let mut own = [
        sizes[0],
        sizes[1],
        sizes[2],
        if view.own_skat.is_some() { 0 } else { 2 },
    ];
    own[view.seat.index()] = 0;
    let private = enumerate(
        &others,
        own,
        voids,
        class,
        Some((view.seat.index(), !(view.hand & class).is_empty())),
    );
    (public, private)
}

fn checked(p: &FreshPosition) -> (Suit, Seat, [Following; 3], [bool; 3]) {
    assert_eq!(p.family(), PracticeFamily::PublicReading);
    assert!(serde_json::to_string(p).is_ok());
    let view = p.position().view();
    assert_eq!(view.current_seat, Some(view.seat));
    assert!(view.current_trick.is_empty());
    let PracticeFeedback::PublicReading(Some(found)) = p.position().feedback() else {
        panic!("supported")
    };
    let (public, private) = reference(view, found.suit);
    assert_eq!(found.public, public, "public");
    assert_eq!(found.private, private, "own cards");
    assert_eq!(found.sharpened, [0, 1, 2].map(|i| public[i] != private[i]));
    let unplayed = CardSet::ALL
        - view
            .tricks
            .iter()
            .flat_map(|t| t.cards)
            .collect::<CardSet>();
    let class = view
        .contract
        .unwrap()
        .game
        .cards_of(Follow::Farbe(found.suit));
    assert_eq!(found.unplayed, class & unplayed);
    let PracticeQuestion::PublicReading { suit, seat } = p.position().question() else {
        panic!("public reading")
    };
    assert_eq!((suit, seat), (found.suit, found.seat));
    (suit, seat, found.public, found.sharpened)
}

#[test]
fn same_seed_same_position_and_matches_enumeration() {
    let mut answers = BTreeSet::new();
    let (mut suits, mut seats, mut games) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut count = 0;
    for seed in 0..40 {
        let a = public_following_position(seed);
        assert_eq!(a, public_following_position(seed));
        let Some(p) = a else { continue };
        let (suit, seat, public, _) = checked(&p);
        answers.insert(public[seat.index()] as u8);
        suits.insert(suit);
        seats.insert(seat);
        games.insert(p.position().view().contract.unwrap().game == skat_core::GameType::Grand);
        count += 1;
    }
    assert!(count >= 30, "{count}");
    assert!(answers.len() >= 2, "{answers:?}");
    assert!(suits.len() >= 3 && seats.len() == 3 && games.len() >= 2);
}

#[test]
fn sharpened_positions_change_the_asked_seat() {
    let mut count = 0;
    let mut answers = BTreeSet::new();
    for seed in 0..40 {
        let a = sharpened_position(seed);
        assert_eq!(a, sharpened_position(seed));
        let Some(p) = a else { continue };
        let (_, seat, _, sharpened) = checked(&p);
        assert!(sharpened[seat.index()]);
        let PracticeFeedback::PublicReading(Some(found)) = p.position().feedback() else {
            panic!("supported")
        };
        // Sharpening settles what the public cards leave open.
        answers.insert(found.private[seat.index()] as u8);
        count += 1;
    }
    assert!(count >= 20, "{count}");
    assert!(answers.len() >= 2, "{answers:?}");
}
