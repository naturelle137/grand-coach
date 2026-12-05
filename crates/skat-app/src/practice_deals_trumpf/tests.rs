// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
use skat_analysis::sampling::HiddenCards;
use skat_core::{CardSet, Rank, Seat, Suit};
use std::collections::BTreeSet;

fn views(p: &FreshPosition) -> &PlayerView {
    let v = p.position().view();
    assert_eq!(v.declarer, Some(v.seat));
    assert!(v.declarer_cards.is_none());
    assert!(serde_json::to_string(p).is_ok());
    v
}

/// The Trumpf of a game in plain code from the ISkO order: the four Buben,
/// then in a Farbspiel the suit Ass, 10, König, Dame, 9, 8, 7.
fn ladder(game: GameType) -> Vec<Card> {
    let mut l: Vec<Card> = [Suit::Kreuz, Suit::Pik, Suit::Herz, Suit::Karo]
        .into_iter()
        .map(|s| Card::new(s, Rank::Bube))
        .collect();
    if let GameType::Farbe(trump) = game {
        l.extend(
            [
                Rank::Ass,
                Rank::Zehn,
                Rank::Koenig,
                Rank::Dame,
                Rank::Neun,
                Rank::Acht,
                Rank::Sieben,
            ]
            .into_iter()
            .map(|r| Card::new(trump, r)),
        );
    }
    l
}

/// Every compatible distribution, or None when there are too many.
fn worlds(view: &PlayerView) -> Option<Vec<skat_analysis::sampling::World>> {
    HiddenCards::from_view(view).ok()?.enumerate(200_000)
}

fn others(view: &PlayerView) -> Vec<Seat> {
    Seat::ALL.into_iter().filter(|&s| s != view.seat).collect()
}

/// Opposing Trumpf left after the lead: each defender holding Trumpf must
/// follow with exactly one, so he keeps `held - 1`. (fewest, most).
fn left_reference(view: &PlayerView, card: Card) -> Option<(u8, u8)> {
    let trumps = view.contract?.game.trumps();
    assert!(trumps.contains(card));
    let counts: Vec<u8> = worlds(view)?
        .iter()
        .map(|w| {
            others(view)
                .iter()
                .map(|s| (w.hands[s.index()] & trumps).len().saturating_sub(1) as u8)
                .sum()
        })
        .collect();
    Some((*counts.iter().min()?, *counts.iter().max()?))
}

/// Trumpf above `card` in the other two hands. (fewest, most).
fn standing_reference(view: &PlayerView, card: Card) -> Option<(u8, u8)> {
    let l = ladder(view.contract?.game);
    let at = l.iter().position(|&c| c == card)?;
    let higher: CardSet = l[..at].iter().copied().collect();
    let counts: Vec<u8> = worlds(view)?
        .iter()
        .map(|w| {
            others(view)
                .iter()
                .map(|s| (w.hands[s.index()] & higher).len() as u8)
                .sum()
        })
        .collect();
    Some((*counts.iter().min()?, *counts.iter().max()?))
}

#[test]
fn same_seed_same_position_and_only_the_permitted_view() {
    let mut found = [0; 2];
    for seed in 0..20 {
        let a = trumpf_left_position(seed);
        assert_eq!(a, trumpf_left_position(seed));
        if let Some(p) = a {
            found[0] += 1;
            assert_eq!(p.family(), PracticeFamily::OpposingTrumpf);
            views(&p);
        }
        let b = trump_standing_position(seed);
        assert_eq!(b, trump_standing_position(seed));
        if let Some(p) = b {
            found[1] += 1;
            assert_eq!(p.family(), PracticeFamily::TrumpfStanding);
            views(&p);
        }
    }
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
fn opposing_answers_match_enumeration_and_vary() {
    let (mut answers, mut games, mut bounds, mut checked) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..150 {
        let Some(p) = trumpf_left_position(seed * 65) else {
            continue;
        };
        let PracticeQuestion::Opposing {
            action: Action::Play(card),
            bound,
        } = p.position().question()
        else {
            panic!("question")
        };
        let view = views(&p);
        let PracticeFeedback::Opposing { left: Some(t), .. } = p.position().feedback() else {
            panic!("feedback")
        };
        let (fewest, most) = (t.min, t.max);
        assert!(view.legal_actions.contains(&Action::Play(card)));
        games.insert(format!("{:?}", view.contract.unwrap().game));
        bounds.insert(bound as u8);
        answers.insert(bound.count(&t));
        let Some((lo, hi)) = left_reference(view, card) else {
            continue; // too many distributions to enumerate
        };
        assert_eq!((fewest, most), (lo, hi), "seed {seed}");
        checked += 1;
    }
    assert!(checked >= 20, "{checked}");
    assert!(answers.len() >= 3, "{answers:?}");
    assert_eq!(bounds.len(), 2);
    assert!(games.len() >= 2, "{games:?}");
}

#[test]
fn standing_answers_match_enumeration_and_vary() {
    let (mut answers, mut games, mut checked) = (BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..150 {
        let Some(p) = trump_standing_position(seed * 65) else {
            continue;
        };
        let PracticeQuestion::TrumpfStanding {
            action: Action::Play(card),
        } = p.position().question()
        else {
            panic!("question")
        };
        let view = views(&p);
        let PracticeFeedback::TrumpfStanding(Some(s)) = p.position().feedback() else {
            panic!("feedback")
        };
        assert!(view.legal_actions.contains(&Action::Play(card)));
        games.insert(format!("{:?}", view.contract.unwrap().game));
        answers.insert(s.max);
        let Some((lo, hi)) = standing_reference(view, card) else {
            continue; // too many distributions to enumerate
        };
        assert_eq!((s.min, s.max), (lo, hi), "seed {seed}");
        checked += 1;
    }
    assert!(checked >= 20, "{checked}");
    assert!(answers.len() >= 3, "{answers:?}");
    assert!(games.len() >= 2, "{games:?}");
}
