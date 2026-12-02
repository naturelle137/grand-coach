// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
use crate::{FocusAnswer, focus_expected};
use skat_analysis::following::Following;
use skat_analysis::sampling::{HiddenCards, World};
use skat_core::{CardSet, Follow, GameType, Trick};
use std::collections::BTreeSet;

fn worlds(view: &PlayerView, limit: usize) -> Option<Vec<World>> {
    HiddenCards::from_view(view).ok()?.enumerate(limit)
}

/// The fewest and most Trumpf each seat holds over all `worlds`.
fn trumpf_ranges(ws: &[World], trumps: CardSet) -> [(usize, usize); 3] {
    [0, 1, 2].map(|s| {
        let n = |w: &World| (w.hands[s] & trumps).len();
        (
            ws.iter().map(n).min().unwrap(),
            ws.iter().map(n).max().unwrap(),
        )
    })
}

/// Specification in plain code: for how many other seats did the last trick
/// newly prove a void, or move the Trumpf range beyond the seat's own Trumpf
/// play? Voids come from the cards of the tricks, ranges from enumeration
/// before and after the trick.
fn news_reference(view: &PlayerView) -> Option<u8> {
    let game = view.contract?.game;
    let trumps = game.trumps();
    let last = *view.tricks.last()?;
    let earlier = &view.tricks[..view.tricks.len() - 1];
    let led = game.follow(last.cards[0]);
    let mut before = view.clone();
    before.tricks.pop();
    before.current_trick = Trick {
        leader: Some(last.leader),
        cards: [None; 3],
    };
    for size in &mut before.hand_sizes {
        *size += 1;
    }
    let own = (0..3).find(|&i| last.seat_of(i) == view.seat)?;
    before.hand.insert(last.cards[own]);
    let (after_ws, before_ws) = (worlds(view, 60_000)?, worlds(&before, 60_000)?);
    let (after_r, before_r) = (
        trumpf_ranges(&after_ws, trumps),
        trumpf_ranges(&before_ws, trumps),
    );
    let mut count = 0;
    for i in 1..3 {
        let seat = Seat::from_index(view.seat.index() + i);
        let pos = (0..3).find(|&p| last.seat_of(p) == seat)?;
        let class = game.follow(last.cards[pos]);
        let showed_before = |c: Follow| {
            earlier.iter().any(|t| {
                let p = (0..3).find(|&p| t.seat_of(p) == seat).unwrap();
                p != 0
                    && game.follow(t.cards[p]) != game.follow(t.cards[0])
                    && game.follow(t.cards[0]) == c
            })
        };
        let new_void = pos != 0 && class != led && !showed_before(led);
        let played = usize::from(trumps.contains(last.cards[pos]));
        let (b, a) = (before_r[seat.index()], after_r[seat.index()]);
        let moved = a.0 != b.0.saturating_sub(played) || a.1 != b.1.saturating_sub(played);
        count += u8::from(new_void || moved);
    }
    Some(count)
}

fn news_question(p: &FreshPosition) -> u8 {
    let PracticeQuestion::TrickNews { completed } = p.position().question() else {
        panic!("question")
    };
    completed
}

fn follow_question(p: &FreshPosition) -> (Suit, Seat) {
    let PracticeQuestion::FollowSuit { suit, seat } = p.position().question() else {
        panic!("question")
    };
    (suit, seat)
}

#[test]
fn same_seed_same_position_and_only_the_permitted_view() {
    for seed in 0..20 {
        for (a, b, family) in [
            (
                trick_news_position(seed),
                trick_news_position(seed),
                PracticeFamily::TrickNews,
            ),
            (
                follow_suit_position(seed),
                follow_suit_position(seed),
                PracticeFamily::FollowSuit,
            ),
        ] {
            assert_eq!(a, b);
            let p = a.expect("a position");
            assert_eq!(p.family(), family);
            let v = p.position().view();
            assert_eq!(v.current_seat, Some(v.seat));
            assert!(v.current_trick.is_empty());
            let json = serde_json::to_string(&p).unwrap();
            assert!(!json.contains("seed"));
        }
    }
}

#[test]
fn trick_news_answers_match_enumeration_and_vary() {
    let (mut answers, mut games, mut checked) = (BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..150 {
        let p = trick_news_position(seed * 64).expect("a position");
        let view = p.position().view();
        assert_eq!(news_question(&p) as usize, view.tricks.len());
        assert!(!view.tricks.is_empty());
        let PracticeFeedback::TrickNews(Some(_)) = p.position().feedback() else {
            panic!("seed {seed}: unsupported")
        };
        let Some(FocusAnswer::Count(got)) = focus_expected(&p.position().feedback()) else {
            panic!("seed {seed}: no answer")
        };
        let Some(expected) = news_reference(view) else {
            continue; // too many distributions to enumerate
        };
        assert_eq!(got, expected, "seed {seed}");
        checked += 1;
        answers.insert(expected);
        games.insert(matches!(view.contract.unwrap().game, GameType::Grand));
    }
    assert!(checked >= 20, "{checked}");
    assert!(answers.len() >= 2, "{answers:?}");
    assert!(!games.is_empty());
}

#[test]
fn follow_suit_answers_match_enumeration_and_vary() {
    let (mut answers, mut suits, mut seats, mut checked) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..150 {
        let p = follow_suit_position(seed * 64).expect("a position");
        let view = p.position().view();
        let (suit, seat) = follow_question(&p);
        assert_ne!(seat, view.seat);
        let PracticeFeedback::FollowSuit(Some(ev)) = p.position().feedback() else {
            panic!("seed {seed}: unsupported")
        };
        let Some(ws) = worlds(view, 100_000) else {
            continue;
        };
        let class = view.contract.unwrap().game.cards_of(Follow::Farbe(suit));
        let n = ws
            .iter()
            .filter(|w| !(w.hands[seat.index()] & class).is_empty())
            .count();
        let expected = match n {
            0 => Following::Absent,
            n if n == ws.len() => Following::Certain,
            _ => Following::Possible,
        };
        assert_eq!(ev.answer(), expected, "seed {seed}");
        checked += 1;
        answers.insert(format!("{expected:?}"));
        suits.insert(suit);
        seats.insert(seat);
    }
    assert!(checked >= 20, "{checked}");
    assert!(answers.len() >= 2, "{answers:?}");
    assert!(suits.len() >= 3 && seats.len() == 3, "{suits:?} {seats:?}");
}
