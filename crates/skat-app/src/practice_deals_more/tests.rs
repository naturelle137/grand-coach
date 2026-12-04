// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
use skat_analysis::preplay::{Reach, game_values, structures};
use skat_core::{CardSet, Rank, Seat, trick_winner};
use std::collections::BTreeSet;

fn value(card: Card) -> u8 {
    match card.rank() {
        Rank::Ass => 11,
        Rank::Zehn => 10,
        Rank::Koenig => 4,
        Rank::Dame => 3,
        Rank::Bube => 2,
        _ => 0,
    }
}

fn common(p: &FreshPosition, family: PracticeFamily) {
    assert_eq!(p.family(), family);
    assert!(serde_json::to_string(p).is_ok());
}

#[test]
fn same_seed_same_position_and_permitted_view_only() {
    let mut found = [0; 5];
    for seed in 0..12 {
        for (i, f) in [
            augen_balance_position,
            next_lead_position,
            druecken_position,
            hand_structure_position,
            game_value_position,
        ]
        .into_iter()
        .enumerate()
        {
            let a = f(seed);
            assert_eq!(a, f(seed));
            let Some(p) = a else { continue };
            found[i] += 1;
            let v = p.position().view();
            assert!(v.hand.len() <= 12);
        }
    }
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

/// Independent calculation of the Augen balance from the public tricks.
fn balance_reference(view: &PlayerView, card: Card) -> (u8, u8, u8) {
    let declarer = view.declarer.unwrap();
    let game = view.contract.unwrap().game;
    let t = &view.current_trick;
    let cards = [t.cards[0].unwrap(), t.cards[1].unwrap(), card];
    let winner = Seat::from_index(t.leader.unwrap().index() + trick_winner(game, cards));
    let (mut decl, mut def) = (0u8, 0u8);
    let mut add = |w: Seat, cs: &[Card]| {
        let s: u8 = cs.iter().map(|&c| value(c)).sum();
        if w == declarer {
            decl += s;
        } else {
            def += s;
        }
    };
    for tr in &view.tricks {
        add(tr.winner, &tr.cards);
    }
    add(winner, &cards);
    if view.seat == declarer && !view.contract.unwrap().hand {
        decl += view.own_skat.map_or(0, |s| s.iter().map(value).sum());
    }
    (
        61u8.saturating_sub(decl),
        60u8.saturating_sub(def),
        31u8.saturating_sub(def),
    )
}

#[test]
fn augen_balance_matches_independent_sums_and_varies() {
    let mut answers = BTreeSet::new();
    let mut targets = BTreeSet::new();
    let mut seats = BTreeSet::new();
    for seed in 0..120 {
        let Some(p) = augen_balance_position(seed * 7) else {
            continue;
        };
        common(&p, PracticeFamily::AugenBalance);
        let PracticeQuestion::Balance {
            action: Action::Play(card),
            target,
        } = p.position().question()
        else {
            panic!("question")
        };
        let v = p.position().view();
        let (d61, e60, e31) = balance_reference(v, card);
        let expected = match target {
            BalanceTarget::DeclarerTo61 => d61,
            BalanceTarget::DefendersTo60 => e60,
            BalanceTarget::DefendersTo31 => e31,
        };
        let PracticeFeedback::Balance {
            balance: Some(b), ..
        } = p.position().feedback()
        else {
            panic!("feedback")
        };
        assert_eq!(target.count(&b), Some(expected), "seed {seed}");
        answers.insert(expected);
        targets.insert(target as u8);
        seats.insert(v.seat == v.declarer.unwrap());
    }
    assert!(answers.len() >= 8, "{answers:?}");
    assert_eq!((targets.len(), seats.len()), (3, 2));
}

#[test]
fn next_lead_matches_independent_seat_order_and_varies() {
    let mut leaders = BTreeSet::new();
    let mut positions = BTreeSet::new();
    for seed in 0..120 {
        let Some(p) = next_lead_position(seed * 7) else {
            continue;
        };
        common(&p, PracticeFamily::NextLead);
        let PracticeQuestion::NextLead {
            action: Action::Play(card),
        } = p.position().question()
        else {
            panic!("question")
        };
        let v = p.position().view();
        let game = v.contract.unwrap().game;
        let t = &v.current_trick;
        let cards = [t.cards[0].unwrap(), t.cards[1].unwrap(), card];
        let leader = (t.leader.unwrap().index() + trick_winner(game, cards)) % 3;
        let pos = (v.declarer.unwrap().index() + 3 - leader) % 3 + 1;
        let PracticeFeedback::NextLead(Some(found)) = p.position().feedback() else {
            panic!("feedback")
        };
        assert_eq!(
            (found.leader.index(), usize::from(found.declarer_position)),
            (leader, pos),
            "seed {seed}"
        );
        leaders.insert(leader == v.seat.index());
        positions.insert(pos);
    }
    assert_eq!((leaders.len(), positions.len()), (2, 3));
}

#[test]
fn druecken_matches_independent_count_and_real_discard() {
    let (mut augen, mut games, mut facts) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for seed in 0..120 {
        let Some(p) = druecken_position(seed * 7) else {
            continue;
        };
        common(&p, PracticeFamily::Druecken);
        let PracticeQuestion::Discard {
            action: Action::Discard(cards),
            game,
            fact,
        } = p.position().question()
        else {
            panic!("question")
        };
        let v = p.position().view();
        assert_eq!((v.phase, v.hand.len()), (Phase::Druecken, 12));
        let rest: CardSet = v.hand - cards;
        let open = Suit::ALL
            .into_iter()
            .filter(|&s| game != GameType::Farbe(s))
            .filter(|&s| rest.iter().all(|c| c.suit() != s || c.rank() == Rank::Bube))
            .count() as u8;
        let expected = match fact {
            DiscardFact::Augen => cards.iter().map(value).sum(),
            DiscardFact::OpenSuits => open,
        };
        let PracticeFeedback::Discard {
            effect: Some(e), ..
        } = p.position().feedback()
        else {
            panic!("feedback")
        };
        let got = match fact {
            DiscardFact::Augen => e.augen,
            DiscardFact::OpenSuits => e.open_suits.len() as u8,
        };
        assert_eq!(got, expected, "seed {seed}");
        augen.insert(expected);
        games.insert(format!("{game:?}"));
        facts.insert(fact as u8);
    }
    assert!(augen.len() >= 5, "{augen:?}");
    assert_eq!((games.len(), facts.len()), (5, 2));
}

/// ISkO 2.4 by hand: the unbroken run from the Kreuz Bube down the Trumpf
/// order that `cards` hold ("mit") or miss ("ohne").
fn spitzen_reference(game: GameType, cards: CardSet) -> (bool, u16) {
    let mut order: Vec<Card> = [Suit::Kreuz, Suit::Pik, Suit::Herz, Suit::Karo]
        .map(|s| Card::new(s, Rank::Bube))
        .to_vec();
    if let GameType::Farbe(s) = game {
        order.extend(
            [
                Rank::Ass,
                Rank::Zehn,
                Rank::Koenig,
                Rank::Dame,
                Rank::Neun,
                Rank::Acht,
                Rank::Sieben,
            ]
            .map(|r| Card::new(s, r)),
        );
    }
    let mit = cards.contains(order[0]);
    let run = order
        .iter()
        .take_while(|&&c| cards.contains(c) == mit)
        .count();
    (mit, run as u16)
}

/// Farbspiel or Grand, "mit" or "ohne", and a "mit" run ended by a missing
/// Bube although a lower Bube is held.
fn spitzen_shape(game: GameType, hand: CardSet) -> (bool, bool, bool) {
    let (mit, run) = spitzen_reference(game, hand);
    let buben = (hand & GameType::BUBEN).len() as u16;
    (game == GameType::Grand, mit, mit && run < 4 && buben > run)
}

fn assert_covered(shapes: &BTreeSet<(bool, bool, bool)>) {
    for grand in [false, true] {
        for mit in [false, true] {
            assert!(
                shapes.iter().any(|s| (s.0, s.1) == (grand, mit)),
                "{shapes:?}"
            );
        }
    }
    assert!(shapes.iter().any(|s| s.2), "{shapes:?}");
}

#[test]
fn hand_structure_matches_shared_analysis_and_hand_count() {
    let (mut shapes, mut facts) = (BTreeSet::new(), BTreeSet::new());
    for seed in 0..200 {
        let Some(p) = hand_structure_position(seed * 7) else {
            continue;
        };
        common(&p, PracticeFamily::HandStructure);
        let PracticeQuestion::Structure { game, fact } = p.position().question() else {
            panic!("question")
        };
        let v = p.position().view();
        assert_eq!(
            (v.phase, v.hand.len(), v.own_skat),
            (Phase::Reizen, 10, None)
        );
        let shared = structures(v).into_iter().find(|s| s.game == game).unwrap();
        let expected = match fact {
            HandFact::Trumpf => {
                let own = v
                    .hand
                    .iter()
                    .filter(|c| c.rank() == Rank::Bube || game == GameType::Farbe(c.suit()))
                    .count() as u8;
                assert_eq!(usize::from(own), shared.trumpf.len() as usize);
                own
            }
            HandFact::Spitzen => {
                let (mit, run) = spitzen_reference(game, v.hand);
                assert_eq!(
                    (mit, run),
                    (shared.spitzen.mit, shared.spitzen.count.into())
                );
                shapes.insert(spitzen_shape(game, v.hand));
                run as u8
            }
        };
        assert_eq!(
            crate::focus_expected(&p.position().feedback()),
            Some(crate::FocusAnswer::Count(expected)),
            "seed {seed}"
        );
        facts.insert(fact as u8);
    }
    assert_eq!(facts.len(), 2);
    assert_covered(&shapes);
}

#[test]
fn game_value_matches_shared_analysis_and_every_skat() {
    let mut shapes = BTreeSet::new();
    // Seeds from the review of #685, where Hand with Schneider announced was
    // lower than the expected Ouvert value.
    let reported = [7128, 9816, 10200, 11416, 11608];
    // The fresh seed windows (7000, 7064, ...) contain them.
    let windows = (0..80).map(|k| 7000 + 64 * k);
    for seed in (0..200).map(|s| s * 7).chain(windows).chain(reported) {
        let Some(p) = game_value_position(seed) else {
            continue;
        };
        common(&p, PracticeFamily::GameValue);
        let PracticeQuestion::LowestValue { game } = p.position().question() else {
            panic!("question")
        };
        let v = p.position().view();
        assert_eq!(
            (v.phase, v.hand.len(), v.own_skat),
            (Phase::Ansage, 10, None)
        );
        assert_eq!((v.declarer, v.hand_game), (Some(v.seat), Some(true)));
        // Every pair of unseen cards may be the Skat.
        let unseen: Vec<Card> = (CardSet::ALL - v.hand).iter().collect();
        let mut fewest = u16::MAX;
        for (i, &a) in unseen.iter().enumerate() {
            for &b in &unseen[i + 1..] {
                let cards = v.hand | CardSet::single(a) | CardSet::single(b);
                fewest = fewest.min(spitzen_reference(game, cards).1);
            }
        }
        // Base value x (Spitzen + levels), levels counting game and Hand: 2
        // for Hand, 4 with Schneider announced, 6 with Schwarz announced, 7
        // for Ouvert (ISkO 5.1, 5.2.6).
        let base = game.base_value().unwrap();
        let expected = [2, 4, 6, 7]
            .map(|k| base * (fewest + k))
            .into_iter()
            .find(|&value| value >= v.bid)
            .expect("a Hand contract reaches the bid");
        let shared = game_values(v).into_iter().find(|g| g.game == game).unwrap();
        let lowest = shared
            .against(v.bid)
            .into_iter()
            .filter(|c| c.reach == Reach::Reached)
            .map(|c| c.range.low)
            .min();
        assert_eq!(lowest, Some(expected), "seed {seed}");
        assert_eq!(
            crate::focus_expected(&p.position().feedback()),
            Some(crate::FocusAnswer::Value(expected)),
            "seed {seed}"
        );
        shapes.insert(spitzen_shape(game, v.hand));
    }
    assert_covered(&shapes);
}
