// SPDX-License-Identifier: EUPL-1.2

//! Exact side-card bounds on legal ISkO positions.

mod common;

use common::{c, deal};
use skat_analysis::{Knowledge, standing::outstanding_higher};
use skat_core::{
    Action, Announcement, Card, CardSet, Game, GameType, Phase, PlayerView, Rank, RuleConfig, Seat,
    Suit,
};

fn game(seed: u64, kind: GameType, hand: bool, plays: usize) -> Game {
    let mut game = Game::new(seed, RuleConfig::default());
    let mut played = 0;
    while game.phase() != Phase::Spiel || played < plays {
        let legal = game.legal_actions();
        let action = match game.phase() {
            Phase::Reizen if game.current_seat() == Some(Seat::Vorhand) => legal
                .iter()
                .copied()
                .find(|a| *a == Action::Bid(18))
                .unwrap_or(Action::Hold),
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme if hand => Action::Hand,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => {
                Action::Discard(game.view(Seat::Vorhand).hand.iter().take(2).collect())
            }
            Phase::Ansage => Action::Announce(Announcement::plain(kind)),
            Phase::Spiel => {
                let a = *legal
                    .iter()
                    .find(|a| matches!(a, Action::Play(_)))
                    .unwrap_or(&legal[0]);
                if matches!(a, Action::Play(_)) {
                    played += 1;
                }
                a
            }
            _ => panic!("game ended early"),
        };
        game.apply(action).unwrap();
    }
    game
}

// Independently enumerate assignments to both hands and the unknown Skat.
fn enumerate(view: &PlayerView, higher: CardSet) -> (u8, u8) {
    let k = Knowledge::from_view(view);
    let cards: Vec<_> = k.unseen().iter().collect();
    let seats: Vec<_> = Seat::ALL.into_iter().filter(|s| *s != view.seat).collect();
    let mut caps = [
        view.hand_sizes[seats[0].index()],
        view.hand_sizes[seats[1].index()],
        if view.own_skat.is_some() { 0 } else { 2 },
    ];
    let mut bounds = (u8::MAX, 0);
    fn walk(
        cards: &[Card],
        higher: CardSet,
        k: &Knowledge,
        seats: &[Seat],
        caps: &mut [u8; 3],
        count: u8,
        bounds: &mut (u8, u8),
    ) {
        let Some((&card, rest)) = cards.split_first() else {
            if caps == &[0, 0, 0] {
                bounds.0 = bounds.0.min(count);
                bounds.1 = bounds.1.max(count);
            }
            return;
        };
        for place in 0..3 {
            if caps[place] == 0 || (place < 2 && k.voids[seats[place].index()].contains(card)) {
                continue;
            }
            caps[place] -= 1;
            walk(
                rest,
                higher,
                k,
                seats,
                caps,
                count + u8::from(place < 2 && higher.contains(card)),
                bounds,
            );
            caps[place] += 1;
        }
    }
    walk(&cards, higher, &k, &seats, &mut caps, 0, &mut bounds);
    bounds
}

#[test]
fn exact_bounds_match_all_compatible_late_distributions() {
    for seed in 0..30 {
        for hand in [false, true] {
            let game = game(seed, GameType::Grand, hand, 24);
            for seat in Seat::ALL {
                let view = game.view(seat);
                for card in view.hand.iter().filter(|c| !GameType::Grand.is_trump(*c)) {
                    let result = outstanding_higher(&view, card).unwrap();
                    let k = Knowledge::from_view(&view);
                    let expected: CardSet = k
                        .unseen()
                        .iter()
                        .filter(|&c| {
                            c.suit() == card.suit()
                                && c.rank() != Rank::Bube
                                && GameType::Grand.beats(c, card, card)
                        })
                        .collect();
                    assert_eq!(result.unseen, expected);
                    assert_eq!(
                        (result.min, result.max),
                        enumerate(&view, expected),
                        "seed {seed}, hand {hand}, seat {seat:?}"
                    );
                    assert_eq!(result.none_above, result.max == 0);
                }
            }
        }
    }
}

#[test]
fn order_and_refusals() {
    let game = game(3, GameType::Grand, true, 0);
    let view = game.view(Seat::Vorhand);
    for card in view.hand {
        if card.rank() == Rank::Koenig {
            let result = outstanding_higher(&view, card).unwrap();
            let ten = Card::new(card.suit(), Rank::Zehn);
            assert_eq!(result.unseen.contains(ten), !view.hand.contains(ten));
        }
        if card.rank() == Rank::Bube {
            assert!(outstanding_higher(&view, card).is_none());
        }
    }
    let missing = (CardSet::ALL - view.hand).iter().next().unwrap();
    assert!(outstanding_higher(&view, missing).is_none());
    let mut changed = view.clone();
    changed.contract.as_mut().unwrap().game = GameType::Null;
    assert!(outstanding_higher(&changed, view.hand.iter().next().unwrap()).is_none());
    changed.contract.as_mut().unwrap().game = GameType::Farbe(Suit::Herz);
    if let Some(card) = view.hand.iter().find(|c| c.suit() == Suit::Herz) {
        assert!(outstanding_higher(&changed, card).is_none());
    }
    changed.contract.as_mut().unwrap().ouvert = true;
    assert!(outstanding_higher(&changed, view.hand.iter().next().unwrap()).is_none());
}

#[test]
fn hand_game_both_other_seats_void_forces_the_unseen_ace_into_skat() {
    let d = deal(
        "CJ SJ HJ DJ CT CK CQ C9 C8 C7",
        "SA ST SK SQ S9 S8 S7 HA HT HK",
        "HQ H9 H8 H7 DA DT DK DQ D9 D8",
        "CA D7",
    );
    let mut g = Game::from_deal(d, RuleConfig::default());
    for action in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::Hand,
        Action::Announce(Announcement::plain(GameType::Grand)),
    ] {
        g.apply(action).unwrap();
    }
    let before = outstanding_higher(&g.view(Seat::Vorhand), c("CK")).unwrap();
    assert_eq!(before.unseen, CardSet::single(c("CA")));
    assert_eq!((before.min, before.max), (0, 1));
    for card in ["C7", "S7", "H7"] {
        g.apply(Action::Play(c(card))).unwrap();
    }
    let after = outstanding_higher(&g.view(Seat::Vorhand), c("CK")).unwrap();
    assert_eq!(after.unseen, CardSet::single(c("CA")));
    assert_eq!((after.min, after.max, after.none_above), (0, 0, true));
}

#[test]
fn ten_ranks_above_king_and_hidden_deals_do_not_change_the_answer() {
    let a = deal(
        "CJ SJ HJ DJ CK CQ C9 C8 C7 D7",
        "SA ST SK SQ S9 S8 S7 HA HT HK",
        "HQ H9 H8 H7 DA DT DK DQ D9 D8",
        "CA CT",
    );
    let b = deal(
        "CJ SJ HJ DJ CK CQ C9 C8 C7 D7",
        "CA ST SK SQ S9 S8 S7 HA HT HK",
        "HQ H9 H8 H7 DA DT DK DQ D9 D8",
        "SA CT",
    );
    let view = |deal| {
        let mut g = Game::from_deal(deal, RuleConfig::default());
        for action in [
            Action::Bid(18),
            Action::Hold,
            Action::Pass,
            Action::Pass,
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Grand)),
        ] {
            g.apply(action).unwrap();
        }
        g.view(Seat::Vorhand)
    };
    let first = outstanding_higher(&view(a), c("CK")).unwrap();
    let second = outstanding_higher(&view(b), c("CK")).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.unseen, [c("CA"), c("CT")].into_iter().collect());
    assert_eq!((first.min, first.max), (0, 2));
}
