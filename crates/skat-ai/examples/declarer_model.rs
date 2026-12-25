// SPDX-License-Identifier: EUPL-1.2

//! Paired measurement of the declarer models (`skat_analysis::declarer`,
//! protocol in `docs/analysis.md`): every model sees the same seeded deals,
//! contracts and decisions.
//!
//! ```sh
//! # card reading of a defender against the real deal
//! cargo run --locked --release -p skat-ai --example declarer_model -- reading 1500 easy
//! # card play: both defenders with one model or the other, same declarer
//! cargo run --locked --release -p skat-ai --example declarer_model -- play 600 medium strong
//! ```
//!
//! Arguments: `reading <deals> <pre-play level> [first] [threads]` and `play
//! <deals> <defender level> <declarer level> [first] [threads]`. Bidding,
//! Hand or pickup and announcement are those of the app's level (Easy,
//! Medium or Strong), not only the continuation policy the model assumes.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_ai::{Budget, Level, Opponent, utility};
use skat_analysis::declarer::HiddenModel;
use skat_analysis::reading::{Likelihood, locations};
use skat_analysis::sampling::Place;
use skat_analysis::{analyze_modelled, with_max_threads};
use skat_core::{Action, Game, GameType, Phase, PlayerView, RuleConfig, Seat};

/// Key of the deal seeds, apart from the calibration suites.
const KEY: u64 = 0x6465_636c_6d65_6173;
/// Distributions the likelihoods are read from, as the coach's reading.
const SAMPLES: usize = 400;
/// Probabilities below this count as this in the log loss.
const FLOOR: f64 = 1.0 / (2.0 * SAMPLES as f64);
const MODELS: [HiddenModel; 2] = [HiddenModel::Kontra, HiddenModel::Play];

fn level(name: &str) -> Level {
    match name {
        "easy" => Level::Easy,
        "medium" => Level::Medium,
        "strong" => Level::Strong,
        _ => panic!("level: easy, medium or strong"),
    }
}

fn deal_seed(index: u64) -> u64 {
    let mut rng = ChaCha8Rng::seed_from_u64(KEY);
    rng.set_stream(index);
    rng.next_u64()
}

fn opponents(level: Level, seed: u64) -> [Opponent; 3] {
    [0, 1, 2].map(|i| Opponent::new(level, seed.rotate_left(17) ^ (i + 1)))
}

/// The game of `seed` at the start of card play; `None` if thrown in.
fn contract(seed: u64, level: Level) -> Option<Game> {
    let players = opponents(level, seed);
    let mut game = Game::new(seed, RuleConfig { kontra_re: true });
    while game.phase() != Phase::Spiel {
        let seat = game.current_seat()?;
        let d = players[seat.index()].decide(&game.view(seat), None)?;
        game.apply(d.action).expect("legal");
    }
    Some(game)
}

/// Runs `job` for every deal index on `threads` threads, one analysis
/// thread each, and returns the results in deal order.
fn each_deal<T: Send>(
    first: u64,
    deals: u64,
    threads: usize,
    job: impl Fn(u64) -> T + Sync,
) -> Vec<T> {
    let next = AtomicU64::new(0);
    let out = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= deals {
                        break;
                    }
                    let value = with_max_threads(std::num::NonZeroUsize::MIN, || job(first + i));
                    out.lock().unwrap().push((i, value));
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, v)| v).collect()
}

/// Mean and standard error.
fn mean_se(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, (var / n).sqrt())
}

/// Sums over the hidden cards of some positions under one model.
#[derive(Clone, Copy, Default)]
struct Tally {
    cards: u32,
    log_loss: f64,
    brier: f64,
    /// (right, said) for "very likely" and "rather".
    words: [(u32, u32); 2],
}

impl Tally {
    fn add(&mut self, other: &Tally) {
        self.cards += other.cards;
        self.log_loss += other.log_loss;
        self.brier += other.brier;
        for i in 0..2 {
            self.words[i].0 += other.words[i].0;
            self.words[i].1 += other.words[i].1;
        }
    }

    fn row(&self) -> String {
        let n = f64::from(self.cards.max(1));
        let word = |(right, said): (u32, u32)| {
            format!(
                "{:.1} % of {said}",
                100.0 * f64::from(right) / f64::from(said.max(1))
            )
        };
        format!(
            "{:.4} | {:.4} | {} | {}",
            self.log_loss / n,
            self.brier / n,
            word(self.words[0]),
            word(self.words[1])
        )
    }
}

/// One measured position: its kind and the tally of every model.
struct Position {
    trick: usize,
    game: GameType,
    tallies: [Tally; 2],
}

fn truth(game: &Game, card: skat_core::Card) -> Place {
    let all = game.omniscient_view();
    Seat::ALL
        .into_iter()
        .find(|s| all.hands[s.index()].contains(card))
        .map_or(Place::Skat, Place::Seat)
}

/// Adds how `model` reads the hidden cards of `view` to `t`.
fn tally(game: &Game, view: &PlayerView, seed: u64, model: HiddenModel, t: &mut Tally) {
    for (card, places) in locations(view, SAMPLES, seed, model) {
        let real = truth(game, card);
        let p_real = places.iter().find(|p| p.0 == real).map_or(0.0, |p| p.1);
        t.cards += 1;
        t.log_loss -= p_real.max(FLOOR).ln();
        t.brier += places
            .iter()
            .map(|&(place, p)| (p - f64::from(u8::from(place == real))).powi(2))
            .sum::<f64>();
        let (best, chance) = places
            .iter()
            .copied()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("a place");
        let proven = places.iter().filter(|p| p.1 > 0.0).count() == 1;
        let slot = match Likelihood::of(chance, false) {
            _ if proven => continue,
            Some(Likelihood::VeryLikely) => 0,
            Some(_) => 1,
            None => continue,
        };
        t.words[slot].1 += 1;
        t.words[slot].0 += u32::from(best == real);
    }
}

/// Every defender decision of one deal, played on by the rules of thumb.
fn read_deal(index: u64, level: Level) -> Vec<Position> {
    let seed = deal_seed(index);
    let Some(mut game) = contract(seed, level) else {
        return Vec::new();
    };
    let cards = opponents(Level::Easy, seed);
    let mut out = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let trick = view.tricks.len() + 1;
        // Two decisions in three are enough; the last trick has no choice.
        if HiddenModel::Play.conditions(&view) && trick < 10 {
            let tallies = MODELS.map(|model| {
                let mut t = Tally::default();
                tally(&game, &view, seed, model, &mut t);
                t
            });
            out.push(Position {
                trick,
                game: view.contract.expect("contract").game,
                tallies,
            });
        }
        let d = cards[seat.index()].decide(&view, None).expect("a card");
        game.apply(d.action).expect("legal");
    }
    out
}

fn reading(deals: u64, level_name: &str, first: u64, threads: usize) {
    let pre = level(level_name);
    let results = each_deal(first, deals, threads, |i| read_deal(i, pre));
    let results: Vec<Vec<Position>> = results.into_iter().filter(|r| !r.is_empty()).collect();
    println!(
        "Reading of a defender; pre-play {level_name}, deals {first}..{}, {} played, {SAMPLES} samples\n",
        first + deals,
        results.len()
    );
    println!("| positions | model | log loss | Brier | very likely right | rather right |");
    println!("|---|---|---|---|---|---|");
    type Filter = fn(&Position) -> bool;
    let groups: [(&str, Filter); 7] = [
        ("all", |_| true),
        ("tricks 1-3", |p| p.trick <= 3),
        ("tricks 4-6", |p| (4..=6).contains(&p.trick)),
        ("tricks 7-9", |p| p.trick >= 7),
        ("suit", |p| matches!(p.game, GameType::Farbe(_))),
        ("Grand", |p| p.game == GameType::Grand),
        ("Null", |p| p.game == GameType::Null),
    ];
    for (name, keep) in groups {
        let mut sums = [Tally::default(); 2];
        // Per deal mean log-loss difference: deals are independent.
        let mut diffs = Vec::new();
        for deal in &results {
            let mut own = [Tally::default(); 2];
            for p in deal.iter().filter(|p| keep(p)) {
                for (o, t) in own.iter_mut().zip(&p.tallies) {
                    o.add(t);
                }
            }
            if own[0].cards == 0 {
                continue;
            }
            diffs.push((own[1].log_loss - own[0].log_loss) / f64::from(own[0].cards));
            for (s, o) in sums.iter_mut().zip(&own) {
                s.add(o);
            }
        }
        if diffs.len() < 2 {
            continue;
        }
        for (model, sum) in MODELS.iter().zip(&sums) {
            println!("| {name} | {model:?} | {} |", sum.row());
        }
        let (mean, se) = mean_se(&diffs);
        println!(
            "| {name} | log loss Play - Kontra, per deal | {mean:+.4} ± {:.4} (95 %) | {} deals | | |",
            1.96 * se,
            diffs.len()
        );
    }
}

/// One card-play game: the declarer's Seeger-Fabian points, whether it won,
/// and the defenders' estimated declarer win chance with each decision.
fn play_cards(
    mut game: Game,
    seed: u64,
    declarer_level: Level,
    defender_level: Level,
    model: HiddenModel,
) -> (f64, bool, Vec<f64>) {
    let declarers = opponents(declarer_level, seed);
    let mut defenders = opponents(defender_level, seed ^ KEY);
    for d in &mut defenders {
        d.profile.declarer_model = model;
    }
    let declarer = game.view(Seat::Vorhand).declarer.expect("declarer");
    let mut estimates = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let player = if seat == declarer {
            &declarers[seat.index()]
        } else {
            &defenders[seat.index()]
        };
        let (d, analysis) = player.decide_analysed(&view, None).expect("a card");
        if seat != declarer
            && view.legal_actions.len() > 1
            && let Some(estimate) = analysis.and_then(|a| {
                a.options
                    .iter()
                    .find(|o| o.action == d.action)
                    .and_then(|o| o.estimate)
            })
        {
            estimates.push(1.0 - estimate.win_chance);
        }
        game.apply(d.action).expect("legal");
    }
    let result = game.result().expect("finished");
    (
        f64::from(result.seeger_fabian()[declarer.index()]),
        result.won,
        estimates,
    )
}

fn play(deals: u64, defender: &str, declarer: &str, first: u64, threads: usize) {
    let (defender_level, declarer_level) = (level(defender), level(declarer));
    let results = each_deal(first, deals, threads, |i| {
        let seed = deal_seed(i);
        let game = contract(seed, declarer_level)?;
        let null = game.view(Seat::Vorhand).contract?.game == GameType::Null;
        let pair = MODELS
            .map(|model| play_cards(game.clone(), seed, declarer_level, defender_level, model));
        Some((null, pair))
    });
    let results: Vec<_> = results.into_iter().flatten().collect();
    println!(
        "Card play: {defender} defenders against a {declarer} declarer, deals {first}..{}, {} played\n",
        first + deals,
        results.len()
    );
    println!(
        "| model | declarer points per game | declarer wins | estimated declarer wins | Brier of the estimate |"
    );
    println!("|---|---|---|---|---|");
    let n = results.len() as f64;
    for (m, model) in MODELS.iter().enumerate() {
        let points = results.iter().map(|r| r.1[m].0).sum::<f64>() / n;
        let won = results.iter().filter(|r| r.1[m].1).count() as f64 / n;
        let (mut estimate, mut brier, mut count) = (0.0, 0.0, 0.0);
        for (_, pair) in &results {
            let (_, won, estimates) = &pair[m];
            for &e in estimates {
                estimate += e;
                brier += (e - f64::from(u8::from(*won))).powi(2);
                count += 1.0;
            }
        }
        println!(
            "| {model:?} | {points:.2} | {:.1} % | {:.1} % | {:.4} |",
            100.0 * won,
            100.0 * estimate / count,
            brier / count
        );
    }
    let points: Vec<f64> = results.iter().map(|r| r.1[1].0 - r.1[0].0).collect();
    let wins: Vec<f64> = results
        .iter()
        .map(|r| 100.0 * (f64::from(u8::from(r.1[1].1)) - f64::from(u8::from(r.1[0].1))))
        .collect();
    let (p, pse) = mean_se(&points);
    let (w, wse) = mean_se(&wins);
    let differ = results.iter().filter(|r| r.1[0].0 != r.1[1].0).count();
    println!(
        "\nPlay - Kontra, paired: declarer points {p:+.2} ± {:.2}, declarer wins {w:+.2} ± {:.2} points of percent (95 %; negative favours the defenders); {differ} games differ, {} Null games",
        1.96 * pse,
        1.96 * wse,
        results.iter().filter(|r| r.0).count()
    );
}

/// Reading tallies, whether the declarer won, and per model its estimated
/// win chance and whether it says Re.
type ReDeal = ([Tally; 2], bool, [(f64, bool); 2]);

/// The declarer after a Kontra: its Re decision and reading of the defenders.
fn re_deal(index: u64, level: Level) -> Option<ReDeal> {
    let seed = deal_seed(index);
    let mut game = contract(seed, level)?;
    let cards = opponents(Level::Easy, seed);
    let mut tallies = [Tally::default(); 2];
    let mut calls = None;
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if HiddenModel::Play.conditions(&view) && view.declarer == Some(seat) {
            for (m, model) in MODELS.into_iter().enumerate() {
                if view.tricks.len() < 9 {
                    tally(&game, &view, seed, model, &mut tallies[m]);
                }
            }
            if view.legal_actions.contains(&Action::Re) {
                calls = Some(MODELS.map(|model| {
                    let a = analyze_modelled(&view, Budget::INTERACTIVE, seed, None, model)
                        .expect("analysis");
                    let option = |action| {
                        a.options
                            .iter()
                            .find(|o| o.action == action)
                            .and_then(|o| o.estimate)
                            .expect("estimate")
                    };
                    let (re, no) = (option(Action::Re), option(Action::KeinRe));
                    (no.win_chance, utility(&view, &re) > utility(&view, &no))
                }));
            }
        }
        let d = cards[seat.index()].decide(&view, None).expect("a card");
        game.apply(d.action).expect("legal");
    }
    Some((tallies, game.result()?.won, calls?))
}

fn re(deals: u64, level_name: &str, first: u64, threads: usize) {
    let pre = level(level_name);
    let results: Vec<_> = each_deal(first, deals, threads, |i| re_deal(i, pre))
        .into_iter()
        .flatten()
        .collect();
    let n = results.len() as f64;
    println!(
        "Declarer after a Kontra: pre-play {level_name}, deals {first}..{}, {} Re decisions\n",
        first + deals,
        results.len()
    );
    let won = results.iter().filter(|r| r.1).count() as f64 / n;
    println!("declarer wins {:.1} %\n", 100.0 * won);
    println!(
        "| model | log loss | Brier | very likely right | rather right | estimated win | Brier of it | Re said | Re right |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    for (m, model) in MODELS.iter().enumerate() {
        let mut sum = Tally::default();
        for r in &results {
            sum.add(&r.0[m]);
        }
        let estimate = results.iter().map(|r| r.2[m].0).sum::<f64>() / n;
        let brier = results
            .iter()
            .map(|r| (r.2[m].0 - f64::from(u8::from(r.1))).powi(2))
            .sum::<f64>()
            / n;
        let said = results.iter().filter(|r| r.2[m].1).count();
        let right = results.iter().filter(|r| r.2[m].1 && r.1).count();
        println!(
            "| {model:?} | {} | {:.1} % | {brier:.4} | {said} | {right} |",
            sum.row(),
            100.0 * estimate
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, default: u64| {
        args.get(i)
            .map_or(default, |v| v.parse().expect("a number"))
    };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    match args.first().map(String::as_str) {
        Some("reading") => reading(
            arg(1, 1500),
            args.get(2).map_or("easy", String::as_str),
            arg(3, 0),
            arg(4, threads) as usize,
        ),
        Some("play") => play(
            arg(1, 600),
            args.get(2).map_or("medium", String::as_str),
            args.get(3).map_or("strong", String::as_str),
            arg(4, 0),
            arg(5, threads) as usize,
        ),
        Some("re") => re(
            arg(1, 3000),
            args.get(2).map_or("easy", String::as_str),
            arg(3, 0),
            arg(4, threads) as usize,
        ),
        _ => panic!("command: reading, play or re"),
    }
}
