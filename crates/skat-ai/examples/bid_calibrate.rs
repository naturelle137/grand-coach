// SPDX-License-Identifier: EUPL-1.2

//! Calibration data for the bidding by hand value (#804): on tuning deals one
//! seat is forced to declare each plausible game of its hand evaluation, the
//! game is played out by the Medium card play, and the outcome is written as
//! one TSV row next to the evaluation's figures.
//!
//! ```sh
//! cargo run --locked --release -p skat-ai --example bid_calibrate -- <deals> <parallel> <first> [null] > rows.tsv
//! ```
//!
//! Null hands are rare: `null` skips every deal whose ten cards have more
//! than three suits or risks against a Null and writes Null rows only.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_ai::{Level, Opponent};
use skat_analysis::hand::{null_risks, strength, trump_count};
use skat_analysis::policy;
use skat_analysis::{declaration_plan, hand_plan};
use skat_core::{
    Action, Announcement, Game, GameType, Phase, RuleConfig, Seat, reizwerte, spitzen,
};

/// Key of the calibration deals: apart from the ladder's tuning and
/// validation suites.
const KEY: u64 = 0x6269_6463_616c;

/// Forces `seat` to declare: it bids 18, everybody else passes.
fn auction(game: &mut Game, seat: Seat) {
    while game.phase() == Phase::Reizen {
        let current = game.current_seat().expect("bidding turn");
        let legal = game.view(current).legal_actions;
        let action = if current != seat {
            Action::Pass
        } else if legal.contains(&Action::Hold) {
            Action::Hold
        } else if game.bidding_history().iter().any(|r| r.seat == seat) {
            Action::Pass
        } else {
            Action::Bid(reizwerte()[0])
        };
        let action = if legal.contains(&action) {
            action
        } else {
            Action::Pass
        };
        game.apply(action).expect("legal bid");
    }
}

fn rows(deal: usize, seed: u64, null_only: bool) -> Vec<String> {
    let seat = Seat::from_index(deal % 3);
    let rules = RuleConfig { kontra_re: false };
    // The clean view of the seat's first bidding turn after passes.
    let mut probe = Game::new(seed, rules);
    while probe.current_seat() != Some(seat) {
        probe.apply(Action::Pass).expect("pass");
    }
    let view = probe.view(seat);
    if null_only && null_risks(view.hand) > 2 {
        return Vec::new();
    }
    let plan = hand_plan::evaluate(
        &view,
        Opponent::new(Level::Strong, 0).profile.plan.unwrap(),
        seed ^ 1,
        None,
    )
    .expect("plan");
    let (rule_game, rule_limit) = policy::choose_game(view.hand);
    let mut out = Vec::new();
    for c in &plan.candidates {
        if null_only && c.game != GameType::Null {
            continue;
        }
        for hand in [false, true] {
            let Some(m) = c.mode(hand).copied() else {
                continue;
            };
            let ouverts: &[bool] = if c.game == GameType::Null {
                &[false, true]
            } else {
                &[false]
            };
            for &ouvert in ouverts {
                let ruled = c.game == rule_game && rule_limit > 0 && !hand;
                // Null is rare and cheap to play: keep every plausible one.
                let floor = if c.game == GameType::Null {
                    0.1
                } else if hand {
                    0.4
                } else {
                    0.3
                };
                if !ruled && m.win_chance < floor {
                    continue;
                }
                // Only the best suit of each mode: the others are never chosen.
                let better = plan.candidates.iter().any(|o| {
                    matches!((o.game, c.game), (GameType::Farbe(_), GameType::Farbe(_)))
                        && o.mode(hand)
                            .is_some_and(|x| x.expected_score > m.expected_score)
                });
                if better && !ruled {
                    continue;
                }
                let mut game = Game::new(seed, rules);
                auction(&mut game, seat);
                if game.declarer() != Some(seat) {
                    continue;
                }
                let players =
                    Seat::ALL.map(|s| Opponent::new(Level::Medium, seed ^ s.index() as u64));
                game.apply(if hand { Action::Hand } else { Action::TakeSkat })
                    .expect("hand or pickup");
                if !hand {
                    let twelve = game.view(seat).hand;
                    game.apply(Action::Discard(policy::discard_for(c.game, twelve)))
                        .expect("discard");
                }
                let announcement = Announcement {
                    ouvert,
                    schneider: false,
                    schwarz: false,
                    ..Announcement::plain(c.game)
                };
                // The declarer's own view before announcing: its ten cards
                // after Drücken and the evaluation the announcement uses.
                let before = game.view(seat);
                let declared = declaration_plan::declare(
                    &before,
                    Opponent::new(Level::Strong, 0).profile.plan.unwrap(),
                    seed ^ 2,
                    None,
                )
                .expect("declaration plan");
                let Some(option) = declared
                    .options
                    .iter()
                    .find(|o| o.announcement == announcement)
                    .cloned()
                else {
                    continue;
                };
                if game.apply(Action::Announce(announcement)).is_err() {
                    continue;
                }
                while let Some(s) = game.current_seat() {
                    let d = players[s.index()]
                        .decide(&game.view(s), None)
                        .expect("decision");
                    game.apply(d.action).expect("legal");
                }
                let r = game.result().expect("played");
                let others = |g: GameType| {
                    if g == GameType::Null {
                        0
                    } else {
                        strength(g, view.hand)
                    }
                };
                out.push(format!(
                    "{deal}\t{}\t{:?}\t{}\t{}\t{:.3}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}",
                    seat.index(),
                    c.game,
                    u8::from(hand),
                    u8::from(ouvert),
                    m.win_chance,
                    m.expected_score,
                    m.limit,
                    m.value.low,
                    others(c.game),
                    if c.game == GameType::Null { 0 } else { trump_count(c.game, view.hand) },
                    null_risks(view.hand),
                    spitzen(c.game, view.hand).map_or(0, |s| s.count),
                    u8::from(ruled),
                    rule_limit,
                    u8::from(r.won),
                    r.game_value,
                    option.win_chance,
                    if c.game == GameType::Null { 0 } else { strength(c.game, before.hand) },
                    if c.game == GameType::Null { 0 } else { trump_count(c.game, before.hand) },
                    null_risks(before.hand),
                ));
            }
        }
    }
    out
}

fn main() {
    let null_only = std::env::args().nth(4).as_deref() == Some("null");
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .take(3)
        .map(|a| a.parse().expect("number"))
        .collect();
    let [deals, parallel, first] = args[..] else {
        panic!("usage: <deals> <parallel> <first> [null]");
    };
    let mut rng = ChaCha8Rng::seed_from_u64(KEY);
    let seeds: Vec<u64> = (0..first + deals).map(|_| rng.next_u64()).collect();
    let next = AtomicUsize::new(first);
    let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let workers = NonZeroUsize::new((cores / parallel.max(1)).max(1)).unwrap();
    println!(
        "deal\tseat\tgame\thand\touvert\tdd_win\tdd_score\tlimit\tlow\tstrength\ttrumps\tnull_risks\tspitzen\truled\trule_limit\twon\tvalue\tpost_win\tpost_strength\tpost_trumps\tpost_risks"
    );
    std::thread::scope(|scope| {
        for _ in 0..parallel {
            scope.spawn(|| {
                loop {
                    let d = next.fetch_add(1, Ordering::Relaxed);
                    if d >= first + deals {
                        return;
                    }
                    for row in
                        skat_analysis::with_max_threads(workers, || rows(d, seeds[d], null_only))
                    {
                        println!("{row}");
                    }
                }
            });
        }
    });
}
