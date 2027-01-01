// SPDX-License-Identifier: EUPL-1.2

//! Reasons of the post-game review over 64 seeded games, half of them played
//! carelessly and half sensibly (#895). With `GRAND_COACH_REASON_TRACE` the
//! views are written for `godot/tests/post_game_reasons.gd`, which counts the
//! general sentences in the text the table shows.

use skat_analysis::debrief::Reason;
use skat_app::{
    Action, Budget, CoachLevel, CoachSettings, Command, GameType, Level, Opponents, Phase,
    PlayerId, PostGameItem, PrePlayAdvice, SeriesLength, Session, SessionConfig, TableView,
};
use skat_coach::declaration::ContrastKind;
use skat_core::{Card, CardSet, Rank};

const GAMES: u64 = 64;
const BUDGET: Budget = Budget {
    samples: 24,
    nodes_per_task: 50_000_000,
};

fn session(seed: u64) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Free,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.set_coach_budget(BUDGET);
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: false,
        show_figures: false,
        focus: None,
    }))
    .unwrap();
    s
}

fn drain(s: &mut Session) {
    while let Some(job) = s.coach_review_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

/// Plays on without a plan; bids high now and then.
fn careless(seed: u64, step: usize, v: &TableView) -> Action {
    let legal = &v.legal_actions;
    let pick = (seed as usize).wrapping_mul(7).wrapping_add(step * 3);
    let pass = legal.contains(&Action::Pass);
    match v.phase {
        Phase::Reizen if pass && step > (seed % 5) as usize => Action::Pass,
        Phase::Reizen => *legal
            .iter()
            .find(|a| **a != Action::Pass)
            .unwrap_or(&legal[0]),
        Phase::SkatAufnahme if seed.is_multiple_of(4) => Action::Hand,
        Phase::SkatAufnahme => Action::TakeSkat,
        _ => legal[pick % legal.len()],
    }
}

/// A casual club player's rules of thumb: bids up to 24, leads Asses, takes
/// tricks cheaply, gives points to the partner and keeps them otherwise.
fn sensible(seed: u64, v: &TableView) -> Action {
    let legal = &v.legal_actions;
    match v.phase {
        Phase::Reizen => {
            let keep = legal.iter().find(|a| {
                matches!(a, Action::Hold) && v.bid <= 24
                    || matches!(a, Action::Bid(value) if *value <= 24)
            });
            *keep.unwrap_or(&Action::Pass)
        }
        Phase::SkatAufnahme => Action::TakeSkat,
        // Every third sensible game takes the second-ranked announcement.
        Phase::Ansage => {
            let plain: Vec<_> = legal
                .iter()
                .filter(|a| {
                    matches!(a, Action::Announce(a) if !a.schneider && !a.schwarz && !a.ouvert
                        && a.game != GameType::Null)
                })
                .collect();
            let strength = |a: &Action| match a {
                Action::Announce(a) => {
                    v.hand.iter().filter(|&&c| a.game.is_trump(c)).count() * 10
                        + usize::from(a.game == GameType::Grand) * 25
                }
                _ => 0,
            };
            let mut ranked = plain;
            ranked.sort_by_key(|a| std::cmp::Reverse(strength(a)));
            *ranked[usize::from(seed.is_multiple_of(3))]
        }
        Phase::Spiel => {
            let game = v.contract.expect("card play has a contract").game;
            let cards: Vec<_> = legal
                .iter()
                .filter_map(|a| match a {
                    Action::Play(c) => Some(*c),
                    _ => None,
                })
                .collect();
            if cards.is_empty() {
                return legal[0];
            }
            let low = |cs: &[Card]| {
                cs.iter()
                    .copied()
                    .min_by_key(|c| (c.augen(), game.is_trump(*c)))
                    .unwrap()
            };
            let trick = &v.current_trick;
            let card = if game == GameType::Null {
                low(&cards)
            } else if trick.is_empty() {
                cards
                    .iter()
                    .copied()
                    .find(|c| !game.is_trump(*c) && c.augen() == 11)
                    .unwrap_or_else(|| low(&cards))
            } else {
                let led = trick[0].card;
                let mut top = &trick[0];
                for p in &trick[1..] {
                    if game.beats(p.card, top.card, led) {
                        top = p;
                    }
                }
                let partner = v.declarer != Some(PlayerId::HUMAN) && Some(top.player) != v.declarer;
                if partner {
                    cards.iter().copied().max_by_key(|c| c.augen()).unwrap()
                } else {
                    let winners: Vec<_> = cards
                        .iter()
                        .copied()
                        .filter(|c| game.beats(*c, top.card, led))
                        .collect();
                    if winners.is_empty() {
                        low(&cards)
                    } else {
                        low(&winners)
                    }
                }
            };
            Action::Play(card)
        }
        _ => legal[0],
    }
}

/// Whether the item's sentence names no fact about the later play or the own
/// cards; `None` for an item that is neither a card nor an announcement.
fn general(item: &PostGameItem) -> Option<bool> {
    match item.context.action {
        Action::Play(_) => Some(
            item.fact.is_none()
                && item.null.is_none()
                && item.reading.is_none()
                && item.reason.is_none_or(|r| r.is_general()),
        ),
        Action::Announce(chosen) => match &item.advice {
            Some(PrePlayAdvice::Declaration(a)) => Some(
                chosen.game != a.announcement.game
                    && a.contrast.is_none_or(|c| {
                        matches!(c.kind, ContrastKind::WinsMore | ContrastKind::PointsMore)
                    }),
            ),
            _ => Some(true),
        },
        _ => None,
    }
}

/// Every card and count a listed reason names, against the view the decision
/// was made from.
fn check(seed: u64, item: &PostGameItem) {
    let own: CardSet = item.context.hand.iter().copied().collect();
    if let Some(reason) = item.fact {
        let better = item.better.expect("a fact explains a card");
        let (card, named) = match reason {
            Reason::OwnCardKept {
                card, own: kept, ..
            } => (card, vec![kept]),
            Reason::LaterRuff { card, trumpf, .. } => {
                let game = item.context.contract.expect("card play").game;
                assert!(game.is_trump(trumpf), "seed {seed}: {item:?}");
                (card, vec![trumpf])
            }
            Reason::NullCaught { card, own } | Reason::NullCatches { card, own } => {
                (card, vec![own])
            }
            Reason::ThisTrick { card, .. } => (card, Vec::new()),
            other => panic!("seed {seed}: not a fact: {other:?}"),
        };
        assert_eq!(card, better, "seed {seed}: {item:?}");
        for c in named {
            assert!(own.contains(c), "seed {seed}: foreign card: {item:?}");
        }
    }
    let Some(PrePlayAdvice::Declaration(advice)) = &item.advice else {
        return;
    };
    let Action::Announce(chosen) = item.context.action else {
        panic!("seed {seed}: {item:?}");
    };
    let Some(contrast) = advice.contrast else {
        assert_eq!(
            chosen.game, advice.announcement.game,
            "seed {seed}: another game without a comparison: {item:?}"
        );
        return;
    };
    let jacks = own.iter().filter(|c| c.rank() == Rank::Bube).count();
    for (game, cards) in [
        (contrast.chosen, contrast.own),
        (advice.announcement.game, contrast.better),
    ] {
        let trumps = own.iter().filter(|&c| game.is_trump(c)).count();
        assert_eq!(usize::from(cards.trumps), trumps, "seed {seed}: {item:?}");
        assert_eq!(usize::from(cards.jacks), jacks, "seed {seed}: {item:?}");
        assert!(cards.losers.is_subset(own), "seed {seed}: {item:?}");
        // A side Ass or Zehn stands only with every higher card of its suit.
        let tops = own
            .iter()
            .filter(|&c| !game.is_trump(c) && game != GameType::Null)
            .filter(|c| {
                c.rank() == Rank::Ass
                    || c.rank() == Rank::Zehn && own.contains(Card::new(c.suit(), Rank::Ass))
            })
            .count();
        assert_eq!(usize::from(cards.tops), tops, "seed {seed}: {item:?}");
    }
    assert_eq!(contrast.chosen, chosen.game);
    // The measure named is one in which the better game is ahead.
    let (mine, better) = (contrast.own, contrast.better);
    assert!(
        match contrast.kind {
            ContrastKind::Trumps => better.trumps > mine.trumps,
            ContrastKind::Losers => better.losers.len() < mine.losers.len(),
            ContrastKind::SuitOverGrand => better.trumps > mine.jacks,
            ContrastKind::GrandCards => mine.trumps <= 4 && (better.jacks >= 2 || better.tops >= 2),
            ContrastKind::GrandAsSafe => better.jacks >= 2 && better.tops >= 2,
            ContrastKind::NullSafe => better.losers.len() <= 2,
            ContrastKind::NullRisk => !mine.losers.is_empty(),
            ContrastKind::LosesLess => better.lost < mine.lost,
            ContrastKind::WinsMore | ContrastKind::PointsMore => true,
        },
        "seed {seed}: {item:?}"
    );
    assert!(!contrast.loses_less || better.lost < mine.lost);
}

fn game(seed: u64) -> (serde_json::Value, Vec<bool>) {
    let mut s = session(seed);
    let mut actions = Vec::new();
    for step in 0..80 {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        let action = if seed.is_multiple_of(2) {
            sensible(seed, &view)
        } else {
            careless(seed, step, &view)
        };
        actions.push(action);
        s.execute(Command::Act(action)).unwrap();
        drain(&mut s);
    }
    drain(&mut s);
    let view = s.view();
    let review = view.coach.post_game.as_ref().expect("complete review");
    for item in &review.items {
        check(seed, item);
    }
    let general = review.items.iter().filter_map(general).collect();
    let record = serde_json::json!({ "seed": seed, "actions": actions, "view": view });
    (record, general)
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn reviews_over_sixty_four_mixed_games() {
    let games: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|worker| {
                scope.spawn(move || {
                    (1..=GAMES)
                        .filter(|s| s / 2 % 4 == worker)
                        .map(game)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    assert_eq!(games.len(), GAMES as usize);
    let (records, general): (Vec<_>, Vec<_>) = games.into_iter().unzip();
    if let Some(path) = std::env::var_os("GRAND_COACH_REASON_TRACE") {
        std::fs::write(path, serde_json::to_vec(&records).unwrap()).unwrap();
    }
    // At most one in ten listed card and announcement mistakes may end in a
    // general sentence (#895).
    let listed: Vec<bool> = general.into_iter().flatten().collect();
    let without = listed.iter().filter(|g| **g).count();
    println!("general reasons: {without} of {}", listed.len());
    assert!(
        listed.len() >= 25,
        "too few listed mistakes: {}",
        listed.len()
    );
    assert!(
        without * 10 <= listed.len(),
        "{without} of {}",
        listed.len()
    );
}
