// SPDX-License-Identifier: EUPL-1.2

//! Exact trick safety against fully enumerated late distributions.

mod common;

use common::*;
use skat_analysis::sampling::HiddenCards;
use skat_analysis::trick_safety::{Safety, trick_safety};
use skat_core::{Action, Announcement, Game, GameType, Phase, RuleConfig, Seat, Suit, legal_cards};

fn decline(g: &mut Game) {
    while let Some(a) = [Action::KeinKontra, Action::KeinRe]
        .into_iter()
        .find(|a| g.legal_actions().contains(a))
    {
        g.apply(a).unwrap();
    }
}

fn position(seed: u64, count: usize) -> Option<Game> {
    let mut g = Game::new(seed, RuleConfig::default());
    let mut played = 0;
    let mut step = seed;
    while played < count {
        decline(&mut g);
        let a = match g.phase() {
            Phase::Reizen if g.bid() == 0 && g.legal_actions().contains(&Action::Bid(18)) => {
                Action::Bid(18)
            }
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(Announcement::plain(if seed.is_multiple_of(2) {
                GameType::Grand
            } else {
                GameType::Farbe(Suit::Herz)
            })),
            Phase::Spiel => {
                let legal = g.legal_actions();
                step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                played += 1;
                legal[(step >> 33) as usize % legal.len()]
            }
            _ => return None,
        };
        g.apply(a).ok()?;
    }
    decline(&mut g);
    (g.phase() == Phase::Spiel).then_some(g)
}

fn status(values: &[bool]) -> Safety {
    if values.iter().all(|&x| x) {
        Safety::Certain
    } else if values.iter().any(|&x| x) {
        Safety::Possible
    } else {
        Safety::Absent
    }
}

#[test]
fn matches_every_compatible_late_distribution() {
    let mut compared = 0;
    for seed in 0..100 {
        for count in [21, 22, 24, 25] {
            let Some(g) = position(seed, count) else {
                continue;
            };
            let view = g.view(g.current_seat().unwrap());
            if view.declarer != Some(view.seat) {
                continue;
            }
            let Some(worlds) = HiddenCards::from_view(&view).unwrap().enumerate(20_000) else {
                continue;
            };
            for action in &view.legal_actions {
                let Action::Play(card) = *action else {
                    continue;
                };
                let Some(actual) = trick_safety(&view, card) else {
                    continue;
                };
                let game = view.contract.unwrap().game;
                let led = view.current_trick.led().unwrap_or(card);
                let class = game.cards_of(game.follow(led));
                let leader = view.current_trick.leader.unwrap_or(view.seat);
                let later: Vec<_> = (view.current_trick.len() + 1..3)
                    .map(|i| Seat::from_index(leader.index() + i))
                    .collect();
                let mut h = Vec::new();
                let mut t = Vec::new();
                let mut any = Vec::new();
                for world in &worlds {
                    let mut higher = false;
                    let mut trumping = false;
                    for seat in &later {
                        for c in legal_cards(game, world.hands[seat.index()], Some(led)) {
                            if game.beats(c, card, led) {
                                if class.contains(c) {
                                    higher = true;
                                } else {
                                    trumping = true;
                                }
                            }
                        }
                    }
                    h.push(higher);
                    t.push(trumping);
                    any.push(higher || trumping);
                }
                assert_eq!(
                    (actual.higher, actual.trumping, actual.any),
                    (status(&h), status(&t), status(&any)),
                    "seed {seed} count {count} card {card:?}"
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 30, "{compared}");
}

#[test]
fn grand_lead_and_refusals() {
    let deal = deal(
        "CJ SJ HJ DJ CA CT CK S7 DA DT",
        "SA ST HA HT HK D7 D8 C7 C8 C9",
        "SK SQ S9 S8 HQ H9 H8 H7 DK DQ",
        "CQ D9",
    );
    let mut g = Game::from_deal(deal, RuleConfig::default());
    for a in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::Hand,
        Action::Announce(Announcement::plain(GameType::Grand)),
    ] {
        decline(&mut g);
        g.apply(a).unwrap();
    }
    decline(&mut g);
    let view = g.view(Seat::Vorhand);
    let answer = trick_safety(&view, c("S7")).unwrap();
    assert_eq!(answer.higher, Safety::Certain);
    assert_eq!(answer.trumping, Safety::Absent);
    assert_eq!(trick_safety(&view, c("SA")), None);
    let mut invalid = view.clone();
    invalid.contract.as_mut().unwrap().ouvert = true;
    assert_eq!(trick_safety(&invalid, c("S7")), None);
    invalid = view.clone();
    invalid.contract.as_mut().unwrap().game = GameType::Null;
    assert_eq!(trick_safety(&invalid, c("S7")), None);
    invalid = view.clone();
    invalid.declarer = Some(Seat::Mittelhand);
    assert_eq!(trick_safety(&invalid, c("S7")), None);
}

#[test]
fn one_higher_card_may_be_in_unknown_skat() {
    let make = |first, skat| {
        let deal = deal(
            "CJ SJ HJ DJ SA ST SK SQ S8 S7",
            first,
            "HK HQ H9 H8 H7 DA DT DK DQ D9",
            skat,
        );
        let mut g = Game::from_deal(deal, RuleConfig::default());
        for a in [
            Action::Bid(18),
            Action::Hold,
            Action::Pass,
            Action::Pass,
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Grand)),
        ] {
            decline(&mut g);
            g.apply(a).unwrap();
        }
        decline(&mut g);
        g.view(Seat::Vorhand)
    };
    let defender_has_nine = make("S9 CA CT CK CQ C9 C8 C7 HA HT", "D8 D7");
    let skat_has_nine = make("D8 CA CT CK CQ C9 C8 C7 HA HT", "S9 D7");
    assert_eq!(defender_has_nine, skat_has_nine);
    let answer = trick_safety(&defender_has_nine, c("S8")).unwrap();
    assert_eq!(answer.higher, Safety::Possible);
    assert_eq!(answer.trumping, Safety::Absent);
    assert_eq!(answer.any, Safety::Possible);
    assert_eq!(Some(answer), trick_safety(&skat_has_nine, c("S8")));
}

#[test]
fn farbspiel_following_and_trumping() {
    let deal = deal(
        "CJ SJ HJ DJ CA CT CK CQ SA SK",
        "C9 HA HT HK HQ H9 DA DK DQ D7",
        "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        "C8 C7",
    );
    let mut g = Game::from_deal(deal, RuleConfig::default());
    for a in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::Hand,
        Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
    ] {
        decline(&mut g);
        g.apply(a).unwrap();
    }
    decline(&mut g);
    let answer = trick_safety(&g.view(Seat::Vorhand), c("SA")).unwrap();
    assert_eq!(answer.higher, Safety::Absent);
    assert_eq!(answer.trumping, Safety::Possible);
    assert_eq!(answer.any, Safety::Possible);
}

#[test]
fn refuses_last_seat_and_cards_that_do_not_win() {
    let mut last = 0;
    let mut losing = 0;
    for seed in 0..100 {
        for count in 20..27 {
            let Some(g) = position(seed, count) else {
                continue;
            };
            let view = g.view(g.current_seat().unwrap());
            if view.declarer != Some(view.seat) {
                continue;
            }
            for action in &view.legal_actions {
                let Action::Play(card) = *action else {
                    continue;
                };
                if view.current_trick.len() == 2 {
                    assert_eq!(trick_safety(&view, card), None);
                    last += 1;
                } else if !skat_analysis::TrickState::of(
                    view.contract.unwrap().game,
                    &view.current_trick,
                )
                .beaten_by(view.contract.unwrap().game, card)
                {
                    assert_eq!(trick_safety(&view, card), None);
                    losing += 1;
                }
            }
        }
    }
    assert!(last > 0 && losing > 0, "last={last}, losing={losing}");
}

#[test]
fn known_discard_removes_the_only_higher_card() {
    let deal = deal(
        "CJ SJ HJ DJ SA ST SK SQ S8 S7",
        "D8 CA CT CK CQ C9 C8 C7 HA HT",
        "HK HQ H9 H8 H7 DA DT DK DQ D9",
        "S9 D7",
    );
    let mut g = Game::from_deal(deal, RuleConfig::default());
    for a in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::TakeSkat,
        Action::Discard(cards("S9 D7")),
        Action::Announce(Announcement::plain(GameType::Grand)),
    ] {
        decline(&mut g);
        g.apply(a).unwrap();
    }
    decline(&mut g);
    let answer = trick_safety(&g.view(Seat::Vorhand), c("S8")).unwrap();
    assert_eq!(answer.higher, Safety::Absent);
    assert_eq!(answer.any, Safety::Absent);
}
