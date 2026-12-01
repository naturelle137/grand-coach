// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
use skat_analysis::mechanism::Staying;
use skat_analysis::null_exposure::Exposure;
use skat_analysis::sampling::{HiddenCards, World};
use skat_core::{Card, CardSet, Rank, Suit};
use std::collections::BTreeSet;

/// Null order, written out: 7 8 9 10 Bube Dame König Ass.
fn order(card: Card) -> u8 {
    match card.rank() {
        Rank::Sieben => 0,
        Rank::Acht => 1,
        Rank::Neun => 2,
        Rank::Zehn => 3,
        Rank::Bube => 4,
        Rank::Dame => 5,
        Rank::Koenig => 6,
        Rank::Ass => 7,
    }
}

fn worlds(view: &PlayerView) -> Option<Vec<World>> {
    HiddenCards::from_view(view).ok()?.enumerate(20_000)
}

fn staying(n: usize, total: usize) -> Staying {
    match n {
        0 => Staying::Never,
        n if n == total => Staying::Certain,
        _ => Staying::Possible,
    }
}

/// Specification in plain code: in every compatible distribution, does the
/// declarer hold a legal card that does not win the trick, after every legal
/// reply of a partner playing between (`.0`) and after some reply (`.1`)?
fn stay_reference(view: &PlayerView, card: Card) -> Option<(Staying, Staying)> {
    let ws = worlds(view)?;
    let declarer = view.declarer?;
    let before: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    let led = before.first().copied().unwrap_or(card);
    let leader = if before.is_empty() {
        view.seat
    } else {
        view.current_trick.leader?
    };
    let partner_between = (declarer.index() + 3 - leader.index()) % 3 == 2 && before.is_empty();
    let partner = (0..3)
        .map(Seat::from_index)
        .find(|&s| s != view.seat && s != declarer)?;
    let suit = led.suit();
    let high = |played: &[Card]| {
        played
            .iter()
            .filter(|c| c.suit() == suit)
            .map(|&c| order(c))
            .max()
    };
    let stays = |hand: CardSet, played: &[Card]| {
        let own: Vec<u8> = hand
            .iter()
            .filter(|c| c.suit() == suit)
            .map(order)
            .collect();
        own.is_empty() || own.iter().any(|&o| Some(o) < high(played))
    };
    let mut table = before.clone();
    table.push(card);
    let (mut every, mut some) = (0, 0);
    for w in &ws {
        let d = w.hands[declarer.index()];
        let (e, s) = if partner_between {
            let ph = w.hands[partner.index()];
            let follow: Vec<Card> = ph.iter().filter(|c| c.suit() == suit).collect();
            let replies: Vec<Option<Card>> = if follow.is_empty() {
                ph.iter().map(Some).collect()
            } else {
                follow.into_iter().map(Some).collect()
            };
            let after = |r: Option<Card>| {
                let mut t = table.clone();
                t.extend(r);
                stays(d, &t)
            };
            (
                replies.iter().all(|&r| after(r)),
                replies.iter().any(|&r| after(r)),
            )
        } else {
            let v = stays(d, &table);
            (v, v)
        };
        every += usize::from(e);
        some += usize::from(s);
    }
    Some((staying(every, ws.len()), staying(some, ws.len())))
}

/// Specification in plain code: can a defender hold an unseen card of `suit`
/// below every own card of it? Every distribution when few enough; for the
/// opening lead (about 43 million) the Skat is any two of the 22 unseen cards.
fn exposure_reference(view: &PlayerView, suit: Suit) -> Option<Exposure> {
    let lowest = view
        .hand
        .iter()
        .filter(|c| c.suit() == suit)
        .map(order)
        .min()?;
    let played: CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
    let unseen = CardSet::ALL - view.hand - played;
    let lower: CardSet = unseen
        .iter()
        .filter(|c| c.suit() == suit && order(*c) < lowest)
        .collect();
    let (n, total) = match worlds(view) {
        Some(ws) => {
            let d = view.declarer?.index();
            let n = ws
                .iter()
                .filter(|w| (0..3).any(|s| s != d && !(w.hands[s] & lower).is_empty()))
                .count();
            (n, ws.len())
        }
        None if view.tricks.is_empty() && view.hand.len() == 10 => {
            let cards: Vec<Card> = unseen.iter().collect();
            let (mut with, mut total) = (0, 0);
            for (i, &a) in cards.iter().enumerate() {
                for &b in &cards[i + 1..] {
                    total += 1;
                    let defenders = unseen - CardSet::single(a) - CardSet::single(b);
                    with += usize::from(!(defenders & lower).is_empty());
                }
            }
            (with, total)
        }
        None => return None,
    };
    Some(match n {
        0 => Exposure::Absent,
        n if n == total => Exposure::Certain,
        _ => Exposure::Possible,
    })
}

#[test]
fn same_seed_same_position_and_permitted_view_only() {
    let mut found = [0; 2];
    for seed in 0..24 {
        for (i, (f, family)) in [
            (
                null_stay_under_position as fn(u64) -> Option<FreshPosition>,
                PracticeFamily::NullDefender,
            ),
            (null_exposure_position, PracticeFamily::NullExposure),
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
            assert_eq!(v.contract.unwrap().game, GameType::Null);
            assert!(!v.contract.unwrap().ouvert);
            assert!(v.declarer_cards.is_none());
            assert!(v.own_skat.is_none());
            assert_eq!((v.declarer == Some(v.seat)), i == 1);
            assert!(serde_json::to_string(&p).is_ok());
        }
    }
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
fn stay_under_matches_enumeration_and_varies() {
    let (mut answers, mut between) = (BTreeSet::new(), BTreeSet::new());
    for seed in 0..3000 {
        let Some(p) = null_stay_under_position(seed * 64) else {
            continue;
        };
        let PracticeQuestion::NullStay {
            action: Action::Play(card),
        } = p.position().question()
        else {
            panic!("question")
        };
        let Some((every, some)) = stay_reference(p.position().view(), card) else {
            continue; // too many distributions to enumerate
        };
        let PracticeFeedback::NullStay(Some(found)) = p.position().feedback() else {
            panic!("feedback")
        };
        assert_eq!(
            (found.outcome, found.outcome_some_reply),
            (every, some),
            "seed {seed}"
        );
        answers.insert(every as u8);
        answers.insert(some as u8);
        between.insert(found.partner_between);
    }
    assert_eq!(answers.len(), 3, "{answers:?}");
    assert_eq!(between.len(), 2, "{between:?}");
}

#[test]
fn exposure_matches_enumeration_and_varies() {
    let (mut answers, mut suits) = (BTreeSet::new(), BTreeSet::new());
    for seed in 0..400 {
        let Some(p) = null_exposure_position(seed * 64) else {
            continue;
        };
        let PracticeQuestion::NullExposure { suit } = p.position().question() else {
            panic!("question")
        };
        let v = p.position().view();
        let Some(expected) = exposure_reference(v, suit) else {
            continue; // too many distributions to enumerate
        };
        let PracticeFeedback::NullExposure(Some(found)) = p.position().feedback() else {
            panic!("feedback")
        };
        assert_eq!(found.exposure, expected, "seed {seed}");
        answers.insert(expected as u8);
        suits.insert(suit as u8);
    }
    assert_eq!(answers.len(), 3, "{answers:?}");
    assert!(suits.len() >= 3, "{suits:?}");
}
