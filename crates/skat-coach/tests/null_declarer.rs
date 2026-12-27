// SPDX-License-Identifier: EUPL-1.2

//! The card and reason of a Null declarer over 40 seeded Null and Null Ouvert
//! games chosen by the rules of thumb (#865). The defenders play the card of
//! the Null defence.
//!
//! `GRAND_COACH_NULL_TRACE=1` prints every position for the strong player's
//! reading.

use skat_analysis::double_dummy::{Position, Solver, TrickClass};
use skat_analysis::null_declarer::{Outlook, Why};
use skat_analysis::{Budget, Meter};
use skat_core::{Action, Card, Game, GameType};

#[path = "support/null_game.rs"]
mod support;
use support::null_game;

const BUDGET: Budget = Budget {
    samples: 48,
    nodes_per_task: 50_000_000,
};

/// Whether the Null survives double-dummy on the real deal after `card`.
fn survives(game: &Game, card: Card) -> bool {
    let mut pos = Position::from_omniscient(&game.omniscient_view()).unwrap();
    let declarer = pos.declarer;
    pos.play(card);
    pos.declarer_tricks == 0
        && Solver::new(GameType::Null, declarer)
            .solve(&pos, &mut Meter::new(u64::MAX, None))
            .unwrap()
            .tricks
            == TrickClass::None
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn forty_seeded_null_games_name_a_card_with_a_reason() {
    let mut games = 0;
    let (mut requests, mut named, mut saveable, mut thrown) = (0, 0, 0, 0);
    let mut kinds = std::collections::BTreeMap::<String, u32>::new();
    let mut times = Vec::new();
    let trace = std::env::var_os("GRAND_COACH_NULL_TRACE").is_some();
    for seed in 8_650_000.. {
        let Some((mut game, declarer, ouvert)) = null_game(seed) else {
            continue;
        };
        games += 1;
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let action = if seat == declarer {
                let start = std::time::Instant::now();
                let ranking = skat_coach::null_declarer(&view, None, seed, None)
                    .expect("advice at every declarer decision");
                times.push(start.elapsed());
                let advice = ranking.advice;
                assert!(view.legal_actions.contains(&Action::Play(advice.card)));
                if view.legal_actions.len() > 1 {
                    requests += 1;
                    named += u32::from(advice.why != Why::TakesTrick);
                    let kind = format!("{:?}", advice.why);
                    let kind = kind.split([' ', '{']).next().unwrap().to_string();
                    *kinds.entry(kind).or_default() += 1;
                    let can = view
                        .legal_actions
                        .iter()
                        .any(|a| matches!(a, Action::Play(c) if survives(&game, *c)));
                    let kept = survives(&game, advice.card);
                    saveable += u32::from(can);
                    thrown += u32::from(can && !kept);
                    // A Null called safe is safe on the real deal.
                    if advice.outlook == Outlook::Safe && advice.certain {
                        assert!(kept, "seed {seed}: {advice:?} called safe");
                    }
                    if trace {
                        let all = game.omniscient_view();
                        eprintln!(
                            "seed {seed} ouvert={ouvert} declarer={declarer:?} hands={:?} \
                             trick={:?} -> {:?} {:?} danger={:?} {:?}{} can={can} kept={kept} \
                             scores={:?}",
                            all.hands,
                            view.current_trick.cards,
                            advice.card,
                            advice.why,
                            advice.danger,
                            advice.outlook,
                            if advice.certain { "!" } else { "" },
                            ranking
                                .scores
                                .iter()
                                .map(|s| format!("{:?} {:.2}/{:.2}", s.card, s.survives, s.tries))
                                .collect::<Vec<_>>()
                        );
                    }
                }
                Action::Play(advice.card)
            } else {
                let advice = skat_coach::null_defence(&view, None, BUDGET, seed, None).unwrap();
                Action::Play(advice.card)
            };
            game.apply(action).unwrap();
        }
        if games == 40 {
            break;
        }
    }
    times.sort();
    let (median, slowest) = (times[times.len() / 2], times[times.len() - 1]);
    eprintln!(
        "games={games} requests={requests} named={named} saveable={saveable} thrown={thrown} \
         median={median:?} slowest={slowest:?} {kinds:?}"
    );
    assert!(named * 10 >= requests * 9);
    assert!(thrown * 20 <= saveable.max(1));
}
