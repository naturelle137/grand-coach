// SPDX-License-Identifier: EUPL-1.2

//! Exact exposure of a Null declarer suit to a low lead.

mod common;

use common::{c, cards, deal};
use skat_analysis::{
    Knowledge,
    null_exposure::{Exposure, null_low_lead_exposure},
};
use skat_core::{
    Action, Announcement, Card, CardSet, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
};

fn start(deal: skat_core::Deal, hand: bool) -> Game {
    let mut g = Game::from_deal(deal, RuleConfig::default());
    for action in [Action::Bid(23), Action::Hold, Action::Pass, Action::Pass] {
        g.apply(action).unwrap();
    }
    if hand {
        g.apply(Action::Hand).unwrap();
    } else {
        g.apply(Action::TakeSkat).unwrap();
        let skat: CardSet = g.view(Seat::Vorhand).hand.iter().skip(8).take(2).collect();
        g.apply(Action::Discard(skat)).unwrap();
    }
    g.apply(Action::Announce(Announcement::plain(GameType::Null)))
        .unwrap();
    g
}

fn random_game(seed: u64, hand: bool, plays: usize) -> Game {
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
            Phase::Ansage => Action::Announce(Announcement::plain(GameType::Null)),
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
            _ => return game,
        };
        game.apply(action).unwrap();
        if game.phase() == Phase::Beendet {
            return game;
        }
    }
    game
}

fn declarer_view(g: &Game) -> PlayerView {
    g.view(Seat::Vorhand)
}

// Independently enumerate assignments of the unseen cards to both defenders
// and the unknown Skat; return the (min, max) number of `lower` in the hands.
fn enumerate(view: &PlayerView, lower: CardSet) -> Option<(u8, u8)> {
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
        lower: CardSet,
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
            let add = u8::from(place < 2 && lower.contains(card));
            walk(rest, lower, k, seats, caps, count + add, bounds);
            caps[place] += 1;
        }
    }
    walk(&cards, lower, &k, &seats, &mut caps, 0, &mut bounds);
    (bounds.0 != u8::MAX).then_some(bounds)
}

#[test]
fn matches_full_enumeration_on_random_late_positions() {
    let mut checked = 0;
    for seed in 0..80 {
        for hand in [false, true] {
            for plays in [12, 15, 18, 21, 24, 27] {
                let game = random_game(seed, hand, plays);
                if game.phase() != Phase::Spiel {
                    continue;
                }
                let Some(declarer) = game.view(Seat::Vorhand).declarer else {
                    continue;
                };
                let view = game.view(declarer);
                let Some(result) = null_low_lead_exposure(&view) else {
                    assert!(!view.current_trick.is_empty());
                    continue;
                };
                for s in &result {
                    let lowest = view
                        .hand
                        .iter()
                        .filter(|x| x.suit() == s.suit)
                        .min_by_key(|x| null_order(*x))
                        .unwrap();
                    assert_eq!(s.lowest, lowest);
                    let k = Knowledge::from_view(&view);
                    let expected: CardSet = k
                        .unseen()
                        .iter()
                        .filter(|x| x.suit() == s.suit && null_order(*x) < null_order(lowest))
                        .collect();
                    assert_eq!(s.lower, expected);
                    let (min, max) = enumerate(&view, expected).expect("consistent");
                    let want = if min > 0 {
                        Exposure::Certain
                    } else if max > 0 {
                        Exposure::Possible
                    } else {
                        Exposure::Absent
                    };
                    assert_eq!(s.exposure, want, "seed {seed}, hand {hand}, plays {plays}");
                    checked += 1;
                }
                let suits: Vec<Suit> = result.iter().map(|s| s.suit).collect();
                let held: Vec<Suit> = Suit::ALL
                    .into_iter()
                    .filter(|su| view.hand.iter().any(|x| x.suit() == *su))
                    .collect();
                assert_eq!(suits, held);
            }
        }
    }
    assert!(checked > 100, "only {checked} suits checked");
}

// Null order: 7 8 9 T J Q K A.
fn null_order(card: Card) -> u8 {
    card.rank() as u8
}

#[test]
fn null_rank_order_puts_zehn_between_neun_and_bube() {
    // Own D T J: the lowest is the Zehn; D7 D8 D9 are lower, held elsewhere.
    let g = start(
        deal(
            "DT DJ CA CK C9 SA SK S9 HA H9",
            "D7 D8 CQ C8 SQ S8 HK H8 HT HJ",
            "D9 DA DK DQ C7 CT S7 ST SJ HQ",
            "H7 CJ",
        ),
        true,
    );
    let r = null_low_lead_exposure(&declarer_view(&g)).unwrap();
    let d = r.iter().find(|s| s.suit == Suit::Karo).unwrap();
    assert_eq!(d.lowest, c("DT"));
    assert_eq!(d.lower, cards("D7 D8 D9"));
    assert_eq!(d.exposure, Exposure::Certain);
    // Kreuz: lowest own C9; C7 C8 lower, in defender hands, C8/C7 certain.
    let k = r.iter().find(|s| s.suit == Suit::Kreuz).unwrap();
    assert_eq!(k.lowest, c("C9"));
    assert_eq!(k.lower, cards("C7 C8"));
    assert_eq!(k.exposure, Exposure::Possible);
}

#[test]
fn own_seven_leaves_the_suit_absent() {
    let g = start(
        deal(
            "D7 DJ CA CK C7 SA SK S9 HA H9",
            "D8 D9 CQ C8 SQ S8 HK H8 HT HJ",
            "DT DA DK DQ C9 CT S7 ST SJ HQ",
            "H7 CJ",
        ),
        true,
    );
    let r = null_low_lead_exposure(&declarer_view(&g)).unwrap();
    for s in &r {
        if s.suit == Suit::Karo || s.suit == Suit::Kreuz {
            assert_eq!(s.exposure, Exposure::Absent);
            assert!(s.lower.is_empty());
        }
    }
}

#[test]
fn boundary_lower_card_may_lie_in_the_unknown_skat() {
    // Own Karo 8..: only D7 is lower and may be in the Skat or a defender hand.
    let g = start(
        deal(
            "D8 DJ CA CK C7 SA SK S9 HA H9",
            "D9 DT CQ C8 SQ S8 HK H8 HT HJ",
            "DA DK DQ C9 CT S7 ST SJ HQ H7",
            "D7 CJ",
        ),
        true,
    );
    let r = null_low_lead_exposure(&declarer_view(&g)).unwrap();
    let d = r.iter().find(|s| s.suit == Suit::Karo).unwrap();
    assert_eq!(d.lower, cards("D7"));
    assert_eq!(d.exposure, Exposure::Possible);
}

#[test]
fn refusals() {
    let g = start(
        deal(
            "DT DJ CA CK C9 SA SK S9 HA H9",
            "D7 D8 CQ C8 SQ S8 HK H8 HT HJ",
            "D9 DA DK DQ C7 CT S7 ST SJ HQ",
            "H7 CJ",
        ),
        true,
    );
    let view = declarer_view(&g);
    assert!(null_low_lead_exposure(&view).is_some());
    // Defenders.
    assert!(null_low_lead_exposure(&g.view(Seat::Mittelhand)).is_none());
    assert!(null_low_lead_exposure(&g.view(Seat::Hinterhand)).is_none());
    // Ouvert, other contract, other phase.
    let mut v = view.clone();
    v.contract.as_mut().unwrap().ouvert = true;
    assert!(null_low_lead_exposure(&v).is_none());
    let mut v = view.clone();
    v.contract.as_mut().unwrap().game = GameType::Grand;
    assert!(null_low_lead_exposure(&v).is_none());
    let mut v = view.clone();
    v.phase = Phase::Ansage;
    assert!(null_low_lead_exposure(&v).is_none());
    // Within a trick.
    let mut g2 = g.clone();
    let lead = view.hand.iter().next().unwrap();
    g2.apply(Action::Play(lead)).unwrap();
    assert!(null_low_lead_exposure(&g2.view(Seat::Vorhand)).is_none());
}

#[test]
fn hidden_deals_do_not_change_the_answer() {
    let make =
        |mh: &str, hh: &str| start(deal("DT DJ CA CK C9 SA SK S9 HA H9", mh, hh, "H7 CJ"), true);
    let a = make(
        "D7 D8 CQ C8 SQ S8 HK H8 HT HJ",
        "D9 DA DK DQ C7 CT S7 ST SJ HQ",
    );
    let b = make(
        "D9 DA CQ C8 SQ S8 HK H8 HT HJ",
        "D7 D8 DK DQ C7 CT S7 ST SJ HQ",
    );
    assert_eq!(
        null_low_lead_exposure(&declarer_view(&a)),
        null_low_lead_exposure(&declarer_view(&b))
    );
}
