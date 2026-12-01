// SPDX-License-Identifier: EUPL-1.2

//! Reachable Augen range to 31, 61 and 90 before a lead.

mod common;

use common::{c, deal};
use skat_analysis::augen_target::{AugenTarget, Settled, augen_target};
use skat_analysis::{Knowledge, mechanism::augen_balance};
use skat_core::{
    Action, Announcement, Card, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
};

use Settled::{Missed, Open, Reached};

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

fn start(deal: skat_core::Deal, kind: GameType, hand: bool) -> Game {
    let mut g = Game::from_deal(deal, RuleConfig::default());
    for action in [Action::Bid(18), Action::Hold, Action::Pass, Action::Pass] {
        g.apply(action).unwrap();
    }
    if hand {
        g.apply(Action::Hand).unwrap();
    } else {
        g.apply(Action::TakeSkat).unwrap();
        let skat = g
            .view(Seat::Vorhand)
            .hand
            .iter()
            .filter(|c| ["HT", "D7", "HK"].iter().any(|s| *c == common::c(s)));
        g.apply(Action::Discard(skat.take(2).collect())).unwrap();
    }
    g.apply(Action::Announce(Announcement::plain(kind)))
        .unwrap();
    g
}

// Independent enumeration of every assignment of the unseen cards to both
// hands and the unknown Skat; every remaining Auge may go to either side.
fn enumerate(view: &PlayerView) -> AugenTarget {
    let k = Knowledge::from_view(view);
    let declarer = view.declarer.unwrap();
    let (won_d, won_f) = k.party_augen().unwrap();
    let cards: Vec<Card> = k.unseen().iter().collect();
    let seats: Vec<_> = Seat::ALL.into_iter().filter(|s| *s != view.seat).collect();
    let known = view.seat == declarer && !view.contract.unwrap().hand;
    let skat_known = known.then(|| view.own_skat.unwrap().augen());
    let caps = [
        view.hand_sizes[seats[0].index()],
        view.hand_sizes[seats[1].index()],
        if known { 0 } else { 2 },
    ];
    // (smallest declarer, largest declarer, smallest defenders, largest defenders)
    let mut out = (u8::MAX, 0u8, u8::MAX, 0u8);
    #[allow(clippy::too_many_arguments)]
    fn walk(
        cards: &[Card],
        k: &Knowledge,
        seats: &[Seat],
        caps: &mut [u8; 3],
        skat: u8,
        hands: u8,
        sides: (u8, u8),
        skat_known: Option<u8>,
        out: &mut (u8, u8, u8, u8),
    ) {
        let Some((&card, rest)) = cards.split_first() else {
            if caps == &[0, 0, 0] {
                let s = skat_known.unwrap_or(skat);
                let (d, f) = sides;
                out.0 = out.0.min(d + s);
                out.1 = out.1.max(d + s + hands);
                out.2 = out.2.min(f);
                out.3 = out.3.max(f + hands);
            }
            return;
        };
        for place in 0..3 {
            if caps[place] == 0 || (place < 2 && k.voids[seats[place].index()].contains(card)) {
                continue;
            }
            caps[place] -= 1;
            let (s, h) = if place == 2 {
                (skat + card.augen(), hands)
            } else {
                (skat, hands + card.augen())
            };
            walk(rest, k, seats, caps, s, h, sides, skat_known, out);
            caps[place] += 1;
        }
    }
    let mut caps = caps;
    walk(
        &cards,
        &k,
        &seats,
        &mut caps,
        0,
        view.hand.augen(),
        (won_d, won_f),
        skat_known,
        &mut out,
    );
    let (dmin, dmax, fmin, fmax) = out;
    let proven = won_d + skat_known.unwrap_or(0);
    AugenTarget {
        declarer: range(proven, dmin, dmax),
        defenders: range(won_f, fmin, fmax),
    }
}

fn range(proven: u8, min: u8, max: u8) -> skat_analysis::augen_target::AugenRange {
    let settled = [31, 61, 90].map(|t| {
        if min >= t {
            Reached
        } else if max < t {
            Missed
        } else {
            Open
        }
    });
    skat_analysis::augen_target::AugenRange {
        proven,
        min,
        max,
        settled,
    }
}

#[test]
fn matches_full_enumeration_of_compatible_distributions() {
    let mut checked = 0;
    for seed in 0..40 {
        for (kind, plays) in [
            (GameType::Grand, 12),
            (GameType::Grand, 18),
            (GameType::Farbe(Suit::Kreuz), 21),
            (GameType::Farbe(Suit::Kreuz), 24),
            (GameType::Farbe(Suit::Herz), 27),
        ] {
            for hand in [false, true] {
                let game = game(seed, kind, hand, plays);
                let Some(seat) = game.current_seat() else {
                    continue;
                };
                let view = game.view(seat);
                let result = augen_target(&view).expect("lead position");
                assert_eq!(
                    result,
                    enumerate(&view),
                    "seed {seed}, hand {hand}, {kind:?}, {plays}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 300, "only {checked} positions checked");
}

#[test]
fn proven_totals_match_augen_balance() {
    let mut checked = 0;
    for seed in 0..60 {
        for hand in [false, true] {
            let mut g = game(seed, GameType::Grand, hand, 0);
            while let Some(seat) = g.current_seat().filter(|_| g.phase() == Phase::Spiel) {
                let view = g.view(seat);
                let card = view.legal_actions.iter().find_map(|a| match a {
                    Action::Play(card) => Some(*card),
                    _ => None,
                });
                let balance = card.and_then(|card| augen_balance(&view, card));
                g.apply(view.legal_actions[0]).unwrap();
                let (Some(balance), Some(next)) = (balance, g.current_seat()) else {
                    continue;
                };
                if next != seat {
                    continue;
                }
                let target = augen_target(&g.view(seat)).expect("same seat leads");
                assert_eq!(target.declarer.proven, balance.declarer_augen);
                assert_eq!(target.defenders.proven, balance.defenders_augen);
                checked += 1;
            }
        }
    }
    assert!(checked > 20, "only {checked} positions compared");
}

fn grand_hand() -> Game {
    start(
        deal(
            "CJ SJ HJ DJ CA CT CK SA ST HA",
            "CQ C9 C8 C7 SK SQ S9 S8 S7 HK",
            "HQ H9 H8 H7 DA DT DK DQ D9 D8",
            "HT D7",
        ),
        GameType::Grand,
        true,
    )
}

#[test]
fn fresh_position_leaves_everything_open() {
    let t = augen_target(&grand_hand().view(Seat::Vorhand)).unwrap();
    for side in [t.declarer, t.defenders] {
        assert_eq!((side.min, side.max), (0, 120));
        assert_eq!(side.settled, [Open; 3]);
    }
}

#[test]
fn reached_and_missed_after_two_tricks() {
    let mut g = grand_hand();
    for (card, mh, hh) in [("CJ", "SK", "DA"), ("SJ", "HK", "DT")] {
        for play in [card, mh, hh] {
            g.apply(Action::Play(c(play))).unwrap();
        }
    }
    // 2 + 4 + 11 and 2 + 4 + 10 for the declarer.
    let t = augen_target(&g.view(Seat::Vorhand)).unwrap();
    assert_eq!(t.declarer.proven, 33);
    assert_eq!((t.declarer.min, t.declarer.max), (33, 120));
    assert_eq!(t.declarer.settled, [Reached, Open, Open]);
    assert_eq!((t.defenders.min, t.defenders.max), (0, 87));
    assert_eq!(t.defenders.settled, [Open, Open, Missed]);
}

#[test]
fn known_discard_counts_for_the_declarer() {
    let g = start(
        deal(
            "CJ SJ HJ DJ CA CT CK SA ST HA",
            "CQ C9 C8 C7 SK SQ S9 S8 S7 HQ",
            "H9 H8 H7 DA DT DK DQ D9 D8 D7",
            "HT HK",
        ),
        GameType::Grand,
        false,
    );
    let d = augen_target(&g.view(Seat::Vorhand)).unwrap();
    assert_eq!(d.declarer.proven, 14); // HT + HK
    assert_eq!((d.declarer.min, d.declarer.max), (14, 120));
    assert_eq!((d.defenders.min, d.defenders.max), (0, 106));
    assert!(augen_target(&g.view(Seat::Mittelhand)).is_none());
}

#[test]
fn refusals() {
    let g = grand_hand();
    let view = g.view(Seat::Vorhand);
    assert!(augen_target(&g.view(Seat::Mittelhand)).is_none());
    let mut changed = view.clone();
    changed.contract.as_mut().unwrap().game = GameType::Null;
    assert!(augen_target(&changed).is_none());
    changed.contract.as_mut().unwrap().game = GameType::Grand;
    changed.contract.as_mut().unwrap().ouvert = true;
    assert!(augen_target(&changed).is_none());
    let mut early = view.clone();
    early.phase = Phase::Ansage;
    assert!(augen_target(&early).is_none());
    // Within a trick.
    let mut g2 = g.clone();
    g2.apply(Action::Play(c("CJ"))).unwrap();
    assert!(augen_target(&g2.view(Seat::Mittelhand)).is_none());
    assert!(augen_target(&g2.view(Seat::Vorhand)).is_none());
}

#[test]
fn hidden_deals_do_not_change_the_answer() {
    let make = |mh: &str, skat: &str| {
        start(
            deal(
                "CJ SJ HJ DJ CA CT CK SA ST HA",
                mh,
                "HQ H9 H8 H7 DA DT DK DQ D9 D8",
                skat,
            ),
            GameType::Grand,
            true,
        )
    };
    // Swap an Auge-free card in MH with one in the Skat, and a Zehn.
    let a = make("CQ C9 C8 C7 SK SQ S9 S8 S7 HK", "HT D7");
    let b = make("CQ C9 C8 C7 SK SQ S9 S8 S7 HT", "HK D7");
    let seat = Seat::Vorhand;
    assert_eq!(augen_target(&a.view(seat)), augen_target(&b.view(seat)));
}
