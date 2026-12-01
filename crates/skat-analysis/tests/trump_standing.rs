// SPDX-License-Identifier: EUPL-1.2

//! Exact bounds for higher Trumpf above an own Trumpf before a lead.

mod common;

use common::{c, deal};
use skat_analysis::{Knowledge, trump_standing::outstanding_higher_trump};
use skat_core::{
    Action, Announcement, Card, CardSet, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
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
    let mut checked = 0;
    for seed in 0..40 {
        for (kind, plays) in [
            (GameType::Grand, 0),
            (GameType::Grand, 12),
            (GameType::Farbe(Suit::Kreuz), 12),
            (GameType::Farbe(Suit::Kreuz), 24),
            (GameType::Farbe(Suit::Herz), 27),
        ] {
            for hand in [false, true] {
                let game = game(seed, kind, hand, plays);
                let Some(seat) = game.current_seat() else {
                    continue;
                };
                let view = game.view(seat);
                for card in view.hand.iter().filter(|c| kind.is_trump(*c)) {
                    let Some(result) = outstanding_higher_trump(&view, card) else {
                        assert!(!view.current_trick.is_empty());
                        continue;
                    };
                    let k = Knowledge::from_view(&view);
                    let expected: CardSet = k
                        .unseen()
                        .iter()
                        .filter(|&c| kind.is_trump(c) && kind.beats(c, card, card))
                        .collect();
                    assert_eq!(result.unseen, expected);
                    assert_eq!(
                        (result.min, result.max),
                        enumerate(&view, expected),
                        "seed {seed}, hand {hand}, {kind:?}"
                    );
                    assert_eq!(result.none_above, result.max == 0);
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} positions checked");
}

fn start(deal: skat_core::Deal, kind: GameType) -> Game {
    let mut g = Game::from_deal(deal, RuleConfig::default());
    for action in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::Hand,
        Action::Announce(Announcement::plain(kind)),
    ] {
        g.apply(action).unwrap();
    }
    g
}

#[test]
fn boundary_single_higher_trump_may_lie_in_the_unknown_skat() {
    // Own SJ; only CJ is higher. Both defenders still hold Kreuz-free
    // cards, so CJ may sit in either hand or in the Skat.
    let g = start(
        deal(
            "SJ HJ DJ CA CT CK SA ST HA HT",
            "CQ C9 C8 C7 SK SQ S9 S8 S7 HK",
            "HQ H9 H8 H7 DA DT DK DQ D9 D8",
            "CJ D7",
        ),
        GameType::Grand,
    );
    let r = outstanding_higher_trump(&g.view(Seat::Vorhand), c("SJ")).unwrap();
    assert_eq!(r.unseen, CardSet::single(c("CJ")));
    assert_eq!((r.min, r.max, r.none_above), (0, 1, false));
    // The highest Trumpf has nothing above it.
    let top = outstanding_higher_trump(&g.view(Seat::Vorhand), c("HJ")).unwrap();
    assert_eq!(top.unseen, CardSet::single(c("CJ")));
}

#[test]
fn farbspiel_order_puts_bubes_above_the_suit_and_discard_is_known() {
    let mut g = Game::from_deal(
        deal(
            "CJ HJ CA CT CK C9 SA ST HA HT",
            "SJ DJ CQ C8 C7 SK SQ S9 S8 S7",
            "HQ H9 H8 H7 DA DT DK DQ D9 D8",
            "HK D7",
        ),
        RuleConfig::default(),
    );
    for action in [Action::Bid(18), Action::Hold, Action::Pass, Action::Pass] {
        g.apply(action).unwrap();
    }
    g.apply(Action::TakeSkat).unwrap();
    g.apply(Action::Discard([c("HK"), c("D7")].into_iter().collect()))
        .unwrap();
    g.apply(Action::Announce(Announcement::plain(GameType::Farbe(
        Suit::Kreuz,
    ))))
    .unwrap();
    let v = g.view(Seat::Vorhand);
    // Own CK: unseen higher are SJ, DJ (Buben) and nothing else (CA, CT own).
    let r = outstanding_higher_trump(&v, c("CK")).unwrap();
    assert_eq!(r.unseen, [c("SJ"), c("DJ")].into_iter().collect());
    assert_eq!((r.min, r.max), (2, 2));
    // Own CJ is the highest Trumpf.
    let r = outstanding_higher_trump(&v, c("CJ")).unwrap();
    assert!(r.unseen.is_empty() && r.none_above);
    // Own HJ: CJ is own, so only the unseen SJ is above.
    let r = outstanding_higher_trump(&v, c("HJ")).unwrap();
    assert_eq!(r.unseen, CardSet::single(c("SJ")));
    assert_eq!((r.min, r.max), (1, 1));
}

#[test]
fn refusals() {
    let g = start(
        deal(
            "SJ HJ DJ CA CT CK SA ST HA HT",
            "CQ C9 C8 C7 SK SQ S9 S8 S7 HK",
            "HQ H9 H8 H7 DA DT DK DQ D9 D8",
            "CJ D7",
        ),
        GameType::Grand,
    );
    let view = g.view(Seat::Vorhand);
    // Side card, card not in hand.
    assert!(outstanding_higher_trump(&view, c("CA")).is_none());
    assert!(outstanding_higher_trump(&view, c("CJ")).is_none());
    // Not to lead.
    assert!(outstanding_higher_trump(&g.view(Seat::Mittelhand), c("CQ")).is_none());
    let mut changed = view.clone();
    changed.contract.as_mut().unwrap().game = GameType::Null;
    assert!(outstanding_higher_trump(&changed, c("SJ")).is_none());
    changed.contract.as_mut().unwrap().game = GameType::Grand;
    changed.contract.as_mut().unwrap().ouvert = true;
    assert!(outstanding_higher_trump(&changed, c("SJ")).is_none());
    // Not at the lead: a card is already in the trick.
    let mut g2 = g.clone();
    g2.apply(Action::Play(c("SJ"))).unwrap();
    assert!(outstanding_higher_trump(&g2.view(Seat::Mittelhand), c("CQ")).is_none());
    assert!(outstanding_higher_trump(&g2.view(Seat::Mittelhand), c("SJ")).is_none());
    // Outside card play.
    let mut early = view.clone();
    early.phase = Phase::Ansage;
    assert!(outstanding_higher_trump(&early, c("SJ")).is_none());
}

#[test]
fn hidden_deals_do_not_change_the_answer() {
    let make = |mh: &str, skat: &str| {
        start(
            deal(
                "SJ HJ DJ CA CT CK SA ST HA HT",
                mh,
                "HQ H9 H8 H7 DA DT DK DQ D9 D8",
                skat,
            ),
            GameType::Grand,
        )
    };
    let a = make("CQ C9 C8 C7 SK SQ S9 S8 S7 HK", "CJ D7");
    let b = make("CJ C9 C8 C7 SK SQ S9 S8 S7 HK", "CQ D7");
    let ra = outstanding_higher_trump(&a.view(Seat::Vorhand), c("DJ")).unwrap();
    let rb = outstanding_higher_trump(&b.view(Seat::Vorhand), c("DJ")).unwrap();
    assert_eq!(ra, rb);
}
