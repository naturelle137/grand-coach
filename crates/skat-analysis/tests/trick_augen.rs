// SPDX-License-Identifier: EUPL-1.2

//! Which Augen the trick can still bring for the second seat
//! (`trick_augen::trick_augen`, `docs/analysis.md`).
//!
//! Expected ranges are worked out by hand from the deal in the comments.
//! `trick_augen_matches_an_exhaustive_reference` compares the function with
//! plain code over every hidden distribution consistent with the view of many
//! random legal positions.

mod common;

use common::*;
use skat_analysis::sampling::{HiddenCards, World};
use skat_analysis::trick_augen::{AugenRange, TrickAugen, trick_augen};
use skat_core::{
    Action, Announcement, Card, Deal, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
};

const VH_AT_18: [Action; 4] = [Action::Bid(18), Action::Hold, Action::Pass, Action::Pass];
const KREUZ: GameType = GameType::Farbe(Suit::Kreuz);
const GRAND: GameType = GameType::Grand;

fn announce(game: GameType) -> Action {
    Action::Announce(Announcement::plain(game))
}

fn decline_kontra(g: &mut Game) {
    loop {
        let legal = g.legal_actions();
        match [Action::KeinKontra, Action::KeinRe]
            .into_iter()
            .find(|a| legal.contains(a))
        {
            Some(a) => g.apply(a).unwrap(),
            None => return,
        };
    }
}

/// VH declarer at 18, then `setup`, then the cards.
fn play(deal: Deal, setup: &[Action], cards: &[&str]) -> Game {
    let mut g = Game::from_deal(deal, RuleConfig::default());
    let moves = setup
        .iter()
        .copied()
        .chain(cards.iter().map(|s| Action::Play(c(s))));
    for a in VH_AT_18.into_iter().chain(moves) {
        decline_kontra(&mut g);
        g.apply(a).unwrap_or_else(|e| panic!("{a:?}: {e:?}"));
    }
    decline_kontra(&mut g);
    g
}

fn to_move(g: &Game) -> PlayerView {
    g.view(g.current_seat().expect("a decision"))
}

fn range(min: u8, max: u8) -> Option<AugenRange> {
    Some(AugenRange { min, max })
}

/// Grand Hand by VH, who holds all Buben and CA CT CK CQ C9 C8; MH holds C7.
/// HH holds no Kreuz.
fn grand_mh_c7() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ C9 C8",
        "C7 ST SK SQ S9 HA HT HK HQ H9",
        "SA S8 S7 H8 H7 DA DT DK DQ D9",
        "D8 D7",
    )
}

/// The same view for MH with other concealed cards.
fn grand_mh_c7_swapped() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ C9 C8",
        "C7 ST SK SQ S9 HA HT HK HQ H9",
        "SA S8 S7 H8 H7 DA DQ D9 D8 D7",
        "DT DK",
    )
}

/// Kreuz Hand by VH; MH holds one Trumpf (C9) and no Pik.
fn kreuz_low() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ SA SK",
        "C9 HA HT HK HQ H9 DA DK DQ D7",
        "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        "C8 C7",
    )
}

#[test]
fn declarer_always_wins_a_grand_trick_led_with_the_ass() {
    // VH leads CA (11); MH must follow with C7 (0). Every Kreuz is accounted
    // for, so HH has none and may reply with any of the 12 unseen cards from
    // 0 (H8) to 11 (SA, DA), or a Bube (2, Trumpf in Grand) that beats CA.
    let g = play(grand_mh_c7(), &[Action::Hand, announce(GRAND)], &["CA"]);
    let view = to_move(&g);
    assert_eq!(view.seat, Seat::Mittelhand);
    let got = trick_augen(&view, c("C7")).unwrap();
    assert_eq!(got.last, Seat::Hinterhand);
    assert_eq!(got.trick, AugenRange { min: 11, max: 22 });
    assert_eq!(got.declarer, range(11, 22));
    assert_eq!(got.defenders, range(13, 13));
    // Only the legal card is answered.
    assert_eq!(trick_augen(&view, c("ST")), None);
}

#[test]
fn trumping_second_seat_leaves_only_the_defenders_winning() {
    // VH leads SK (4), MH has no Pik and trumps with C9 (0, legal). HH is a
    // defender: whether its reply beats C9 or not, a defender wins. Any
    // unseen card may be the reply (HH may hold no Pik and any card, or a Pik
    // it must follow with): 0 (H8) to 11 (SA, CA).
    let g = play(kreuz_low(), &[Action::Hand, announce(KREUZ)], &["SK"]);
    let view = to_move(&g);
    let got = trick_augen(&view, c("C9")).unwrap();
    assert_eq!(got.trick, AugenRange { min: 4, max: 15 });
    assert_eq!(got.declarer, None);
    assert_eq!(got.defenders, range(4, 15));
}

#[test]
fn second_seat_defender_with_declarer_last() {
    // Hinterhand declares: VH (defender) leads, MH second, HH declarer last.
    let mut g = Game::from_deal(
        deal(
            "CA CK CQ C9 C8 C7 SA SK SQ S9",
            "CJ SJ HJ DJ HA HT HK HQ H9 H8",
            "CT ST S8 S7 H7 DA DT DK DQ D9",
            "D8 D7",
        ),
        RuleConfig::default(),
    );
    for a in [
        Action::Pass,
        Action::Bid(18),
        Action::Pass,
        Action::Hand,
        announce(GRAND),
    ] {
        decline_kontra(&mut g);
        g.apply(a).unwrap_or_else(|e| panic!("{a:?}: {e:?}"));
    }
    decline_kontra(&mut g);
    g.apply(Action::Play(c("CA"))).unwrap();
    decline_kontra(&mut g);
    let view = to_move(&g);
    assert_eq!(view.seat, Seat::Mittelhand);
    assert_eq!(view.declarer, Some(Seat::Hinterhand));
    // MH holds all Buben, so no Trumpf is unseen: nothing beats the led CA
    // (11) and VH, a defender, wins. HH may reply with any card from 0 to 11
    // (SA, DA, CT): 22 to 33 with HA (11).
    let got = trick_augen(&view, c("HA")).unwrap();
    assert_eq!(got.last, Seat::Hinterhand);
    assert_eq!(got.declarer, None);
    assert_eq!(got.defenders, range(22, 33));
    assert_eq!(got.trick, AugenRange { min: 22, max: 33 });
}

#[test]
fn refuses_other_seats_null_ouvert_and_illegal_cards() {
    let setup = [Action::Hand, announce(GRAND)];
    // Leader: nothing on the table.
    let g = play(grand_mh_c7(), &setup, &[]);
    assert_eq!(trick_augen(&to_move(&g), c("CA")), None);
    // Last seat: two cards on the table.
    let g = play(grand_mh_c7(), &setup, &["CA", "C7"]);
    assert_eq!(trick_augen(&to_move(&g), c("SA")), None);
    // A seat that is not to move.
    let g = play(grand_mh_c7(), &setup, &["CA"]);
    assert_eq!(trick_augen(&g.view(Seat::Hinterhand), c("SA")), None);
    // Before card play.
    let g = Game::from_deal(grand_mh_c7(), RuleConfig::default());
    assert_eq!(trick_augen(&g.view(Seat::Mittelhand), c("C7")), None);
    // Ouvert.
    let ouvert = Announcement {
        game: GRAND,
        schneider: true,
        schwarz: true,
        ouvert: true,
    };
    let g = play(
        grand_mh_c7(),
        &[Action::Hand, Action::Announce(ouvert)],
        &["CA"],
    );
    assert_eq!(trick_augen(&to_move(&g), c("C7")), None);
    // Null.
    let g = play(
        grand_mh_c7(),
        &[Action::Hand, announce(GameType::Null)],
        &["CA"],
    );
    assert_eq!(trick_augen(&to_move(&g), c("C7")), None);
}

#[test]
fn trick_augen_does_not_depend_on_hidden_deal() {
    let setup = [Action::Hand, announce(GRAND)];
    let a = to_move(&play(grand_mh_c7(), &setup, &["CA"]));
    let b = to_move(&play(grand_mh_c7_swapped(), &setup, &["CA"]));
    assert_eq!(a, b);
    let got = trick_augen(&a, c("C7"));
    assert!(got.is_some());
    assert_eq!(got, trick_augen(&b, c("C7")));
}

// --- Exhaustive reference ------------------------------------------------

/// A seeded random game announced as `game` by MH (Hand, or with Skat pick
/// up and a first-legal discard) and played with random legal cards until
/// `cards` have been played.
fn random_position(seed: u64, game: GameType, hand: bool, cards: usize) -> Option<Game> {
    let mut g = Game::new(seed, RuleConfig::default());
    let mut played = 0;
    let mut step = seed;
    while played < cards {
        decline_kontra(&mut g);
        let action = match g.phase() {
            Phase::Reizen if g.bid() == 0 && g.legal_actions().contains(&Action::Bid(23)) => {
                Action::Bid(23)
            }
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme if hand => Action::Hand,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => *g
                .legal_actions()
                .iter()
                .find(|a| matches!(a, Action::Discard(_)))?,
            Phase::Ansage => announce(game),
            Phase::Spiel => {
                let legal = g.legal_actions();
                step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                played += 1;
                legal[(step >> 33) as usize % legal.len()]
            }
            _ => return None,
        };
        g.apply(action).ok()?;
    }
    decline_kontra(&mut g);
    (g.phase() == Phase::Spiel).then_some(g)
}

/// The specification in plain code over every consistent distribution and
/// every legal reply of the last seat.
fn reference(view: &PlayerView, card: Card, worlds: &[World]) -> Option<TrickAugen> {
    let game = view.contract?.game;
    let declarer = view.declarer?;
    let leader = view.current_trick.leader?;
    let led = view.current_trick.led()?;
    let first = view.current_trick.cards[0]?;
    let last = Seat::from_index(leader.index() + 2);
    let class = game.cards_of(game.follow(led));
    let (best, best_seat) = if game.beats(card, first, led) {
        (card, view.seat)
    } else {
        (first, leader)
    };
    let mut trick: Option<AugenRange> = None;
    let (mut dec, mut def) = (None, None);
    let widen = |r: &mut Option<AugenRange>, v: u8| {
        let r = r.get_or_insert(AugenRange { min: v, max: v });
        r.min = r.min.min(v);
        r.max = r.max.max(v);
    };
    for w in worlds {
        let hand = w.hands[last.index()];
        let legal = if (hand & class).is_empty() {
            hand
        } else {
            hand & class
        };
        for reply in legal.iter() {
            let winner = if game.beats(reply, best, led) {
                last
            } else {
                best_seat
            };
            let v = first.augen() + card.augen() + reply.augen();
            widen(&mut trick, v);
            widen(
                if winner == declarer {
                    &mut dec
                } else {
                    &mut def
                },
                v,
            );
        }
    }
    Some(TrickAugen {
        card,
        last,
        trick: trick?,
        declarer: dec,
        defenders: def,
    })
}

fn compare(seeds: std::ops::Range<u64>) -> [usize; 3] {
    let games = [GameType::Null, GRAND, KREUZ, GameType::Farbe(Suit::Herz)];
    // Found: answered positions, declarer cannot win, defenders cannot win.
    let mut found = [0usize; 3];
    for seed in seeds {
        for game in games {
            for hand in [true, false] {
                for cards in [1, 4, 7, 10, 13, 16, 19, 22, 25, 28] {
                    let Some(g) = random_position(seed, game, hand, cards) else {
                        continue;
                    };
                    let view = to_move(&g);
                    let Ok(hidden) = HiddenCards::from_view(&view) else {
                        panic!("seed {seed}: inconsistent view");
                    };
                    let Some(worlds) = hidden.enumerate(20_000) else {
                        continue;
                    };
                    for action in &view.legal_actions {
                        let Action::Play(card) = *action else {
                            continue;
                        };
                        let got = trick_augen(&view, card);
                        if game == GameType::Null {
                            assert_eq!(got, None);
                            continue;
                        }
                        assert_eq!(
                            got,
                            reference(&view, card, &worlds),
                            "seed {seed}, {game:?}, hand {hand}, {cards} cards, {card:?}"
                        );
                        let got = got.expect("answered");
                        found[0] += 1;
                        found[1] += usize::from(got.declarer.is_none());
                        found[2] += usize::from(got.defenders.is_none());
                    }
                }
            }
        }
    }
    found
}

#[test]
fn trick_augen_matches_an_exhaustive_reference() {
    let found = compare(0..10);
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn trick_augen_matches_an_exhaustive_reference_on_many_positions() {
    let found = compare(0..400);
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}
