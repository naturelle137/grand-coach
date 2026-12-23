// SPDX-License-Identifier: EUPL-1.2

//! Requested Kontra and Re advice (#754): 20 seeded positions over every
//! game type (Ouvert included) and both roles. Each answer names specific own
//! cards of the permitted view and a reason; a position within the noise
//! margin is stated as uncertain; the call follows the shared analysis.

use skat_analysis::Budget;
use skat_coach::kontra::{
    KontraCall, KontraConfidence, KontraReason, advise as advise_kontra, debrief, is_requestable,
};
use skat_coach::{Status, advise};
use skat_core::{
    Action, Announcement, Deal, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
};

const BUDGET: Budget = Budget {
    samples: 4,
    nodes_per_task: 20_000_000,
};

/// Enough distributions for the debrief to count the analysis as reliable.
const DEBRIEF_BUDGET: Budget = Budget {
    samples: 24,
    nodes_per_task: 20_000_000,
};

/// Plays the scripted bidding (every defender bids once, so each may say
/// Kontra) with the seat chosen by the seed declaring a Hand game of the
/// given type, and returns the game at the first card-play state.
fn start(seed: u64, game: GameType, ouvert: bool) -> Option<(Game, Seat)> {
    let mut g = Game::from_deal(Deal::from_seed(seed), RuleConfig { kontra_re: true });
    let declarer = Seat::from_index((seed / 7) as usize % 3);
    let mut bid_once = [false; 3];
    let announcement = match (ouvert, game) {
        (false, _) => Announcement::plain(game),
        (true, GameType::Null) => Announcement {
            ouvert: true,
            ..Announcement::plain(game)
        },
        (true, _) => Announcement {
            schneider: true,
            schwarz: true,
            ouvert: true,
            ..Announcement::plain(game)
        },
    };
    while g.phase() != Phase::Spiel {
        let legal = g.legal_actions();
        let seat = g.current_seat()?;
        let action = match g.phase() {
            Phase::Reizen if seat == declarer => *legal
                .iter()
                .find(|a| matches!(a, Action::Hold))
                .or_else(|| legal.iter().find(|a| matches!(a, Action::Bid(_))))
                .or_else(|| legal.iter().find(|a| matches!(a, Action::Pass)))?,
            Phase::Reizen if !bid_once[seat.index()] => {
                bid_once[seat.index()] = true;
                *legal
                    .iter()
                    .find(|a| matches!(a, Action::Bid(_)))
                    .or_else(|| legal.iter().find(|a| matches!(a, Action::Pass)))?
            }
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(announcement),
            Phase::Beendet | Phase::Eingepasst => return None,
            _ => legal[0],
        };
        if !legal.contains(&action) {
            return None;
        }
        g.apply(action).ok()?;
    }
    (g.declarer() == Some(declarer)).then_some((g, declarer))
}

/// Kontra and Re positions of one start: the first defender's Kontra
/// decision, and the declarer's Re decision after a Kontra.
fn positions(game: &Game) -> Vec<PlayerView> {
    let mut out = Vec::new();
    // Until a defender's own Kontra decision: the declarer leads first.
    let mut game = game.clone();
    for _ in 0..3 {
        if game.legal_actions().contains(&Action::Kontra) {
            break;
        }
        let Some(first) = game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Play(_)))
        else {
            break;
        };
        if game.apply(first).is_err() {
            break;
        }
    }
    let game = &game;
    let Some(seat) = game.current_seat() else {
        return out;
    };
    let view = game.view(seat);
    if is_requestable(&view) {
        out.push(view);
    }
    if let Some(&kontra) = game
        .legal_actions()
        .iter()
        .find(|a| matches!(a, Action::Kontra))
    {
        let mut g = game.clone();
        if g.apply(kontra).is_ok()
            && let Some(d) = g.current_seat()
        {
            let v = g.view(d);
            if is_requestable(&v) {
                out.push(v);
            }
        }
    }
    out
}

fn types() -> Vec<(GameType, bool)> {
    let mut v: Vec<(GameType, bool)> = Suit::ALL
        .iter()
        .map(|&s| (GameType::Farbe(s), false))
        .collect();
    v.extend([
        (GameType::Grand, false),
        (GameType::Grand, true),
        (GameType::Null, false),
        (GameType::Null, true),
        (GameType::Farbe(Suit::ALL[0]), true),
    ]);
    v
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn every_kontra_and_re_position_names_cards_and_a_reason() {
    let mut seen = 0;
    let (mut defenders, mut declarers, mut uncertain, mut said, mut not_said) = (0, 0, 0, 0, 0);
    let mut games = std::collections::BTreeSet::new();
    'outer: for seed in 1..200u64 {
        for (i, (game, ouvert)) in types().into_iter().enumerate() {
            if !(seed as usize + i).is_multiple_of(3) {
                continue;
            }
            let Some((g, _)) = start(seed, game, ouvert) else {
                continue;
            };
            for view in positions(&g) {
                let e = advise(&view, BUDGET, seed, None).expect("analysis");
                assert_eq!(e.status, Status::Complete);
                let a = advise_kontra(&view, &e).expect("advice at a Kontra decision");
                // Names specific own cards.
                let c = &a.cards;
                let named: Vec<_> = c
                    .trumpf
                    .iter()
                    .chain(&c.heavy)
                    .chain(&c.null)
                    .chain(&c.strongest)
                    .collect();
                assert!(!named.is_empty(), "no card named: {a:?}");
                assert!(named.iter().all(|card| view.hand.contains(**card)));
                // The call matches the role and the offered action.
                assert_eq!(a.declarer, view.declarer == Some(view.seat));
                match a.call {
                    KontraCall::Re => {
                        assert!(a.declarer && view.legal_actions.contains(&Action::Re))
                    }
                    KontraCall::Kontra => {
                        assert!(!a.declarer && view.legal_actions.contains(&Action::Kontra));
                    }
                }
                // A reason matching the shown share.
                assert!(a.declarer_percent <= 100);
                match a.reason {
                    KontraReason::DeclarerLoses => assert!(a.declarer_percent < 45),
                    KontraReason::DeclarerWins => assert!(a.declarer_percent > 55),
                    KontraReason::Even => assert!((45..=55).contains(&a.declarer_percent)),
                }
                // The call follows the shared analysis: its sign decides, and
                // an uncertain call is one within the noise margin.
                let say_action = if a.call == KontraCall::Re {
                    Action::Re
                } else {
                    Action::Kontra
                };
                let without = if a.call == KontraCall::Re {
                    e.option(Action::KeinRe)
                } else {
                    e.options
                        .iter()
                        .filter(|o| {
                            matches!(o.action, Action::Play(_)) || o.action == Action::KeinKontra
                        })
                        .max_by(|a, b| a.value.unwrap().total_cmp(&b.value.unwrap()))
                }
                .unwrap();
                let diff = e.option(say_action).unwrap().value.unwrap() - without.value.unwrap();
                assert_eq!(a.say, diff > 0.0, "{a:?} diff {diff}");
                if a.confidence == KontraConfidence::Uncertain {
                    uncertain += 1;
                }
                if a.say {
                    said += 1;
                } else {
                    not_said += 1;
                }
                if a.declarer {
                    declarers += 1;
                } else {
                    defenders += 1;
                }
                games.insert((format!("{:?}", a.game), a.ouvert));
                seen += 1;
            }
            if seen >= 24 && games.len() >= 7 {
                break 'outer;
            }
        }
    }
    assert!(seen >= 20, "only {seen} positions");
    assert!(
        defenders > 0 && declarers > 0,
        "both roles: {defenders}/{declarers}"
    );
    assert!(games.len() >= 6, "game types: {games:?}");
    eprintln!(
        "positions {seen}: defenders {defenders}, declarers {declarers}, said {said}, not {not_said}, uncertain {uncertain}, games {games:?}"
    );
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_clear_gap_after_the_game_names_the_better_call() {
    let mut found = 0;
    for seed in 1..60u64 {
        for (game, ouvert) in types() {
            let Some((g, _)) = start(seed, game, ouvert) else {
                continue;
            };
            for view in positions(&g) {
                let e = advise(&view, DEBRIEF_BUDGET, seed, None).expect("analysis");
                let a = advise_kontra(&view, &e).unwrap();
                let said = if a.call == KontraCall::Re {
                    Action::Re
                } else {
                    Action::Kontra
                };
                let other = view
                    .legal_actions
                    .iter()
                    .copied()
                    .find(|x| *x != said)
                    .unwrap();
                // Whichever call the learner did not make: a debrief appears
                // only if that choice is clearly worse.
                let wrong = if a.say { other } else { said };
                let d = debrief(&view, &e, wrong);
                if a.confidence != KontraConfidence::Clear {
                    assert!(d.is_none(), "uncertain position debriefed: {a:?}");
                }
                if let Some(d) = d {
                    assert_eq!(d.better_say, a.say);
                    assert_eq!(d.call, a.call);
                    found += 1;
                }
                // The advised call itself is never a mistake.
                let right = if a.say { said } else { other };
                assert!(debrief(&view, &e, right).is_none());
            }
        }
    }
    assert!(found > 0, "no clear gap in the sampled positions");
}

#[test]
fn a_defender_and_a_declarer_get_advice_quickly() {
    let (g, _) = start(3, GameType::Grand, false)
        .or_else(|| start(5, GameType::Grand, false))
        .or_else(|| start(10, GameType::Grand, false))
        .expect("a start");
    let views = positions(&g);
    assert!(!views.is_empty());
    let quick = Budget {
        samples: 2,
        nodes_per_task: 20_000_000,
    };
    for view in views {
        let e = advise(&view, quick, 1, None).expect("analysis");
        let a = advise_kontra(&view, &e).expect("advice");
        assert!(
            !a.cards.trumpf.is_empty()
                || !a.cards.heavy.is_empty()
                || !a.cards.strongest.is_empty()
        );
    }
}
