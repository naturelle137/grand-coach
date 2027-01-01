// SPDX-License-Identifier: EUPL-1.2

//! Contract mix of one profile without card play (#804): the three seats bid
//! and declare on seeded deals of the tuning suite, so bidding thresholds can
//! be compared in minutes. The ladder's whole games are the evidence; this is
//! the tuning aid.
//!
//! ```sh
//! cargo run --locked --release -p skat-ai --example bid_mix -- <profile> <deals> <parallel>
//! ```

#[path = "support/specs.rs"]
mod specs;

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_ai::Opponent;
use skat_core::{Game, Phase, RuleConfig};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [spec, deals, parallel] = &args[..] else {
        panic!("usage: <profile> <deals> <parallel>");
    };
    let profile = specs::profile(spec);
    let deals: usize = deals.parse().expect("deals");
    let parallel: usize = parallel.parse().expect("parallel");
    let mut rng = ChaCha8Rng::seed_from_u64(specs::TUNING);
    let seeds: Vec<u64> = (0..deals).map(|_| rng.next_u64()).collect();
    let next = AtomicUsize::new(0);
    let counts = Mutex::new(BTreeMap::<&'static str, usize>::new());
    let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let workers = NonZeroUsize::new((cores / parallel.max(1)).max(1)).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..parallel {
            scope.spawn(|| {
                loop {
                    let d = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&seed) = seeds.get(d) else { return };
                    let game = skat_analysis::with_max_threads(workers, || {
                        let mut game = Game::new(seed, RuleConfig { kontra_re: true });
                        while game.phase() != Phase::Spiel {
                            let Some(seat) = game.current_seat() else {
                                break;
                            };
                            let player = Opponent {
                                profile,
                                seed: specs::mix(d as u64, seat.index() as u64),
                            };
                            let view = game.view(seat);
                            let action = player.decide(&view, None).expect("turn").action;
                            game.apply(action).expect("legal");
                        }
                        game
                    });
                    let mut counts = counts.lock().unwrap();
                    let Some(c) = game.contract() else {
                        *counts.entry("passed").or_default() += 1;
                        continue;
                    };
                    let mut add = |k, b: bool| *counts.entry(k).or_default() += usize::from(b);
                    add("declared", true);
                    add("null", c.game == skat_core::GameType::Null);
                    add("grand", c.game == skat_core::GameType::Grand);
                    add("hand", c.hand);
                    add("ouvert", c.ouvert);
                    add("schneider", c.schneider);
                }
            });
        }
    });
    println!("{spec}: {:?}", counts.into_inner().unwrap());
}
