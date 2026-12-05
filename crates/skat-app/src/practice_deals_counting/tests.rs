// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
use skat_analysis::counting::{CountingAid, Derivation};
use skat_core::{Card, CardSet, Rank, Seat};
use std::collections::BTreeSet;

fn question(p: &FreshPosition) -> (QuestionKind, Derivation) {
    let PracticeQuestion::Count(kind) = p.position().question() else {
        panic!("question")
    };
    let PracticeFeedback::Count(Some(d)) = p.position().feedback() else {
        panic!("feedback")
    };
    (kind, d)
}

/// The cards on the table as `(seat, card, led card)`, from the public tricks.
fn table(view: &PlayerView) -> Vec<(Seat, Card, Card)> {
    let completed = view.tricks.iter().map(|t| (t.leader, t.cards.map(Some)));
    let current = view
        .current_trick
        .leader
        .map(|l| (l, view.current_trick.cards));
    completed
        .chain(current)
        .flat_map(|(leader, cards)| {
            cards.into_iter().enumerate().filter_map(move |(i, c)| {
                Some((Seat::from_index(leader.index() + i), c?, cards[0]?))
            })
        })
        .collect()
}

/// ISkO in plain code: a Bube is Trumpf outside Null, else the printed suit,
/// which is Trumpf when it is the game's suit. `None` means Trumpf.
fn class(game: GameType, card: Card) -> Option<Suit> {
    if card.rank() == Rank::Bube || game == GameType::Farbe(card.suit()) {
        None
    } else {
        Some(card.suit())
    }
}

fn permitted(p: &FreshPosition) -> &PlayerView {
    let v = p.position().view();
    assert_eq!(v.current_seat, Some(v.seat));
    assert!(v.declarer_cards.is_none() && !v.tricks.is_empty());
    assert_eq!(
        v.own_skat.is_some(),
        v.declarer == Some(v.seat) && v.hand_game == Some(false)
    );
    assert!(serde_json::to_string(p).is_ok());
    v
}

#[test]
fn remaining_trumpf_answers_match_the_counting_helpers() {
    let (mut games, mut roles, mut skats) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut zero = false;
    for seed in 0..200 {
        let a = remaining_trumpf_position(seed * ATTEMPTS);
        assert_eq!(a, remaining_trumpf_position(seed * ATTEMPTS));
        let p = a.expect("position");
        assert_eq!(p.family(), PracticeFamily::RemainingTrumpf);
        let v = permitted(&p);
        let game = v.contract.unwrap().game;
        let (kind, d) = question(&p);
        assert_eq!(kind, QuestionKind::TrumpfOutside);
        let aid = CountingAid::from_knowledge(&Knowledge::from_view(v));
        assert_eq!(Derivation::TrumpfOutside(aid.trumpf.unwrap()), d);
        // Plain code: all Trumpf minus own, played and known own Skat.
        let seen: CardSet = v
            .hand
            .iter()
            .chain(table(v).into_iter().map(|t| t.1))
            .chain(v.own_skat.unwrap_or_default().iter())
            .collect();
        let outside = CardSet::ALL
            .iter()
            .filter(|&c| class(game, c).is_none() && !seen.contains(c))
            .count();
        assert_eq!(usize::from(d.expected()), outside, "seed {seed}");
        games.insert(game == GameType::Grand);
        roles.insert(v.declarer == Some(v.seat));
        skats.insert(v.own_skat.is_some());
        zero |= outside == 0;
    }
    assert_eq!((games.len(), roles.len(), skats.len()), (2, 2, 2));
    assert!(zero, "boundary: nothing outside");
}

#[test]
fn proven_void_answers_count_only_failed_follows() {
    let (mut games, mut roles, mut answers) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let (mut boundary, mut bube) = (false, false);
    for seed in 0..300 {
        let a = proven_void_position(seed * ATTEMPTS);
        assert_eq!(a, proven_void_position(seed * ATTEMPTS));
        let p = a.expect("position");
        assert_eq!(p.family(), PracticeFamily::ProvenVoid);
        let v = permitted(&p);
        let game = v.contract.unwrap().game;
        let (kind, d) = question(&p);
        let QuestionKind::ProvenVoids { class: asked } = kind else {
            panic!("kind")
        };
        assert_eq!(derive(&Knowledge::from_view(v), kind), Some(d));
        let asked = match asked {
            Follow::Trumpf => None,
            Follow::Farbe(s) => Some(s),
        };
        // Plain code: a seat is void only if it did not follow that led class.
        let void: BTreeSet<usize> = table(v)
            .into_iter()
            .filter(|&(s, c, led)| {
                s != v.seat && class(game, led) == asked && class(game, c) != asked
            })
            .map(|t| t.0.index())
            .collect();
        assert_eq!(usize::from(d.expected()), void.len(), "seed {seed}");
        // A card of the asked class not following the led class proves nothing.
        let no_proof = table(v)
            .into_iter()
            .any(|(s, c, led)| s != v.seat && class(game, c) == asked && class(game, led) != asked);
        assert!(!void.is_empty() || no_proof, "seed {seed}");
        boundary |= void.is_empty();
        // A Bube on its printed suit's lead did not follow it.
        bube |= table(v).into_iter().any(|(s, c, led)| {
            s != v.seat
                && c.rank() == Rank::Bube
                && asked == Some(c.suit())
                && class(game, led) == asked
        });
        games.insert(game == GameType::Grand);
        roles.insert(v.declarer == Some(v.seat));
        answers.insert(d.expected());
    }
    assert_eq!((games.len(), roles.len()), (2, 2));
    assert!(answers.contains(&0) && answers.contains(&1) && answers.contains(&2));
    assert!(boundary, "boundary: a non-following card proves no void");
    assert!(bube, "a Bube does not follow its printed suit");
}
