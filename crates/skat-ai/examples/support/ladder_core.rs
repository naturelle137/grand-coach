// SPDX-License-Identifier: EUPL-1.2

//! Whole-game strength ladder (#722): every engine pair plays complete games
//! (Reizen to the last trick) on the same seeded deals with all six seat
//! rotations, in resumable chunks. Shared by the `ladder` example and its
//! smoke test. Protocol: `docs/ai.md` (ladder).

#![allow(dead_code)]

use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use serde_json::{Value, json};
use skat_ai::arena::{Interval, Tally, compare_within};
use skat_core::{RuleConfig, Seat};

use super::specs::{AI_KEY, Side, TUNING, VALIDATION, mix};

pub const RULES: RuleConfig = RuleConfig { kontra_re: true };

pub struct Engine {
    pub name: String,
    pub spec: String,
    pub side: Side,
    pub description: String,
}

impl Engine {
    /// Parses `NAME=SPEC` (specs as in `calibrate`).
    pub fn parse(arg: &str) -> Result<Engine, String> {
        let (name, spec) = arg
            .split_once('=')
            .ok_or_else(|| format!("engine `{arg}`: expected NAME=SPEC"))?;
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(format!(
                "engine name `{name}`: use letters, digits, - and _"
            ));
        }
        let side = Side::parse(spec);
        let description = side.describe();
        Ok(Engine {
            name: name.into(),
            spec: spec.into(),
            side,
            description,
        })
    }

    /// Search engines (analysis in the loop) are slow: their pairs may run
    /// at a reduced number of deals. Rules of thumb (Rookie, `easy-rules`; Easy
    /// and Goldfish analyse) and learned models with a rules-of-thumb fallback
    /// are not.
    pub fn is_search(&self) -> bool {
        let spec = self.spec.strip_suffix("+ak").unwrap_or(&self.spec);
        !(["rookie", "easy-rules"].contains(&spec)
            || spec.starts_with("nn:")
            || spec.starts_with("nnq:"))
    }
}

pub struct Plan {
    pub suite: String,
    /// Index of the suite's first deal, to take a range no earlier run saw.
    pub first: usize,
    pub engines: Vec<Engine>,
    /// Deals of a pair of non-search engines.
    pub deals: usize,
    /// Deals of a pair with a search engine.
    pub search_deals: usize,
    /// `(engine A, engine B, deals)` overrides, either order.
    pub overrides: Vec<(String, String, usize)>,
    pub chunk: usize,
    pub threads: usize,
    /// Restricts the ladder to these pairs (either order); empty = every pair.
    pub only_pairs: Vec<(String, String)>,
    /// Wall-clock limit of one deal (six games).
    pub limit: Option<Duration>,
}

impl Plan {
    fn key(&self) -> u64 {
        if self.suite == "tuning" {
            TUNING
        } else {
            VALIDATION
        }
    }

    pub fn pairs(&self) -> Vec<(usize, usize)> {
        let n = self.engines.len();
        (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
            .filter(|&(i, j)| {
                let (a, b) = (&self.engines[i].name, &self.engines[j].name);
                self.only_pairs.is_empty()
                    || self
                        .only_pairs
                        .iter()
                        .any(|(x, y)| (x == a && y == b) || (x == b && y == a))
            })
            .collect()
    }

    pub fn pair_deals(&self, i: usize, j: usize) -> usize {
        let (a, b) = (&self.engines[i], &self.engines[j]);
        for (x, y, n) in &self.overrides {
            if (x == &a.name && y == &b.name) || (x == &b.name && y == &a.name) {
                return *n;
            }
        }
        if a.is_search() || b.is_search() {
            self.search_deals
        } else {
            self.deals
        }
    }

    pub fn pair_name(&self, i: usize, j: usize) -> String {
        format!("{}--{}", self.engines[i].name, self.engines[j].name)
    }

    /// Everything that changes results; the number of deals does not.
    pub fn fingerprint(&self) -> String {
        let mut s = format!(
            "ladder-run 3\nsuite={}\nrules=kontra_re\nchunk={}\n",
            self.suite, self.chunk
        );
        if self.first > 0 {
            let _ = writeln!(s, "first={}", self.first);
        }
        for e in &self.engines {
            let _ = writeln!(s, "engine {} = {} => {}", e.name, e.spec, e.description);
        }
        s
    }

    fn deal_seeds(&self, count: usize) -> Vec<u64> {
        let mut rng = ChaCha8Rng::seed_from_u64(self.key());
        (0..self.first + count)
            .map(|_| rng.next_u64())
            .skip(self.first)
            .collect()
    }

    /// Analysis workers each concurrent deal may use: the cores shared
    /// evenly over the deal threads. Without this limit every deal thread
    /// starts an analysis on all cores and `threads` × cores workers fight
    /// over the machine, which stretched the wall time of a heavy deal until
    /// it hit the per-deal limit (the #758 timeouts). Results do not depend
    /// on the worker count.
    fn analysis_threads(&self) -> NonZeroUsize {
        let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
        NonZeroUsize::new((cores / self.threads.max(1)).max(1)).expect("at least one")
    }

    /// Plays one deal; a deal over the limit is retried once, as a stuck
    /// first attempt may only have lost the race for cores. `None` after
    /// the second timeout (reported with its seed).
    fn play_deal(
        &self,
        i: usize,
        j: usize,
        d: usize,
        seed: u64,
    ) -> Option<skat_ai::arena::DealComparison> {
        (0..2).find_map(|_| self.play_deal_once(i, j, d, seed))
    }

    fn play_deal_once(
        &self,
        i: usize,
        j: usize,
        d: usize,
        seed: u64,
    ) -> Option<skat_ai::arena::DealComparison> {
        let key = self.key();
        let ai =
            |g: usize, s: Seat| mix(mix(mix(AI_KEY ^ key, d as u64), g as u64), s.index() as u64);
        skat_analysis::with_max_threads(self.analysis_threads(), || {
            compare_within(
                seed,
                RULES,
                |g, s| self.engines[i].side.seat(ai(g, s)),
                |g, s| self.engines[j].side.seat(ai(g, s)),
                self.limit,
            )
        })
    }
}

/// One deal of one pair; `None` outcome = timed out.
#[derive(Clone, Debug, PartialEq)]
pub struct DealRecord {
    pub deal: usize,
    pub outcome: Option<(Tally, Tally, u32)>,
}

fn chunk_path(out: &Path, pair: &str, start: usize) -> PathBuf {
    out.join("chunks")
        .join(pair)
        .join(format!("{start:08}.tsv"))
}

fn encode(pair: &str, start: usize, len: usize, records: &[DealRecord]) -> String {
    let mut s = format!("ladder-chunk 4\t{pair}\t{start}\t{len}\n");
    for r in records {
        match &r.outcome {
            None => {
                let _ = writeln!(s, "{}\ttimeout", r.deal);
            }
            Some((a, b, thrown)) => {
                let join = |t: &Tally| {
                    t.to_fields()
                        .iter()
                        .map(i64::to_string)
                        .collect::<Vec<_>>()
                        .join("\t")
                };
                let _ = writeln!(s, "{}\tok\t{thrown}\t{}\t{}", r.deal, join(a), join(b));
            }
        }
    }
    s.push_str("end\n");
    s
}

fn decode(text: &str, pair: &str, start: usize, len: usize) -> Option<Vec<DealRecord>> {
    let mut lines = text.lines();
    if lines.next()? != format!("ladder-chunk 4\t{pair}\t{start}\t{len}") {
        return None;
    }
    let mut out = Vec::new();
    loop {
        let line = lines.next()?;
        if line == "end" {
            break;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let deal = f.first()?.parse().ok()?;
        if f.get(1) == Some(&"timeout") {
            out.push(DealRecord {
                deal,
                outcome: None,
            });
            continue;
        }
        if f.len() != 3 + 2 * Tally::FIELDS || f[1] != "ok" {
            return None;
        }
        let thrown = f[2].parse().ok()?;
        let tally = |s: &[&str]| -> Option<Tally> {
            let mut a = [0i64; Tally::FIELDS];
            for (slot, v) in a.iter_mut().zip(s) {
                *slot = v.parse().ok()?;
            }
            Tally::from_fields(&a)
        };
        out.push(DealRecord {
            deal,
            outcome: Some((
                tally(&f[3..3 + Tally::FIELDS])?,
                tally(&f[3 + Tally::FIELDS..])?,
                thrown,
            )),
        });
    }
    let expected: Vec<usize> = (start..start + len).collect();
    (out.iter().map(|r| r.deal).collect::<Vec<_>>() == expected).then_some(out)
}

fn load_chunk(out: &Path, pair: &str, start: usize, len: usize) -> Option<Vec<DealRecord>> {
    let text = std::fs::read_to_string(chunk_path(out, pair, start)).ok()?;
    decode(&text, pair, start, len)
}

/// Writes or checks `run.txt`; a different engine set or protocol refuses.
pub fn init_run(plan: &Plan, out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let path = out.join("run.txt");
    let fp = plan.fingerprint();
    match std::fs::read_to_string(&path) {
        Ok(old) if old == fp => Ok(()),
        Ok(_) => Err(format!(
            "{} describes a different run (engines, models, suite or chunk size); use a new output directory",
            path.display()
        )),
        Err(_) => std::fs::write(&path, fp).map_err(|e| format!("{}: {e}", path.display())),
    }
}

/// `(pair, start, len)` of every chunk the plan needs.
fn chunk_units(plan: &Plan) -> Vec<(usize, usize, usize, usize)> {
    let mut units = Vec::new();
    for (i, j) in plan.pairs() {
        let n = plan.pair_deals(i, j);
        for start in (0..n).step_by(plan.chunk.max(1)) {
            units.push((i, j, start, plan.chunk.min(n - start)));
        }
    }
    units
}

/// Plays every chunk that is not complete yet; at most `max_chunks` when
/// given (tests simulate an interruption with it). Returns the chunks played.
pub fn run(plan: &Plan, out: &Path, max_chunks: Option<usize>, verbose: bool) -> usize {
    let mut todo: Vec<_> = chunk_units(plan)
        .into_iter()
        .filter(|&(i, j, start, len)| load_chunk(out, &plan.pair_name(i, j), start, len).is_none())
        .collect();
    if let Some(m) = max_chunks {
        todo.truncate(m);
    }
    let max_n = plan
        .pairs()
        .iter()
        .map(|&(i, j)| plan.pair_deals(i, j))
        .max()
        .unwrap_or(0);
    let seeds = plan.deal_seeds(max_n);
    let next = AtomicUsize::new(0);
    let start_time = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..plan.threads.max(1) {
            scope.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(i, j, start, len)) = todo.get(k) else {
                        break;
                    };
                    let pair = plan.pair_name(i, j);
                    let records: Vec<DealRecord> = (start..start + len)
                        .map(|d| DealRecord {
                            deal: d,
                            outcome: plan
                                .play_deal(i, j, d, seeds[d])
                                .map(|c| (c.a, c.b, c.thrown_in)),
                        })
                        .collect();
                    let path = chunk_path(out, &pair, start);
                    std::fs::create_dir_all(path.parent().unwrap()).expect("chunk dir");
                    let tmp = path.with_extension("tmp");
                    std::fs::write(&tmp, encode(&pair, start, len, &records)).expect("write chunk");
                    std::fs::rename(&tmp, &path).expect("publish chunk");
                    if verbose {
                        eprintln!(
                            "chunk {} of {} done: {pair} deals {start}..{} ({:.0} s)",
                            k + 1,
                            todo.len(),
                            start + len,
                            start_time.elapsed().as_secs_f64()
                        );
                    }
                }
            });
        }
    });
    todo.len()
}

#[derive(Clone, Debug, PartialEq)]
pub struct PilotRow {
    pub pair: String,
    pub deals: usize,
    pub timeouts: usize,
    pub seconds: f64,
}

impl PilotRow {
    pub fn rate(&self) -> f64 {
        self.deals as f64 / self.seconds.max(1e-9)
    }
}

/// Plays the first `deals` deals of every pair (nothing is stored) and
/// measures deals per second on this machine at `plan.threads` threads.
pub fn pilot(plan: &Plan, deals: usize, verbose: bool) -> Vec<PilotRow> {
    let seeds = plan.deal_seeds(deals);
    plan.pairs()
        .into_iter()
        .map(|(i, j)| {
            let next = AtomicUsize::new(0);
            let timeouts = AtomicUsize::new(0);
            let t = Instant::now();
            std::thread::scope(|scope| {
                for _ in 0..plan.threads.max(1) {
                    scope.spawn(|| {
                        loop {
                            let d = next.fetch_add(1, Ordering::Relaxed);
                            if d >= deals {
                                break;
                            }
                            if plan.play_deal(i, j, d, seeds[d]).is_none() {
                                timeouts.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                    });
                }
            });
            let row = PilotRow {
                pair: plan.pair_name(i, j),
                deals,
                timeouts: timeouts.into_inner(),
                seconds: t.elapsed().as_secs_f64(),
            };
            if verbose {
                eprintln!("pilot {}: {:.2} deals/s", row.pair, row.rate());
            }
            row
        })
        .collect()
}

fn duration(seconds: f64) -> String {
    let s = seconds.round() as u64;
    format!("{}h {:02}m {:02}s", s / 3600, s % 3600 / 60, s % 60)
}

/// Estimated wall time per pair and in total for the declared deals.
/// `(pair, deals, deals/s, seconds)`; a pair the pilot did not measure has
/// no estimate.
/// One pair of an estimate: name, deals, deals/s, seconds.
pub type PairEstimate = (String, usize, Option<f64>, Option<f64>);

pub fn estimate(plan: &Plan, rows: &[PilotRow]) -> (Vec<PairEstimate>, Option<f64>) {
    let mut all = Some(0.0);
    let list = plan
        .pairs()
        .into_iter()
        .map(|(i, j)| {
            let name = plan.pair_name(i, j);
            let n = plan.pair_deals(i, j);
            let rate = rows.iter().find(|r| r.pair == name).map(PilotRow::rate);
            let secs = rate.map(|r| n as f64 / r);
            all = all.zip(secs).map(|(a, s)| a + s);
            (name, n, rate, secs)
        })
        .collect();
    (list, all)
}

pub fn pilot_markdown(plan: &Plan, rows: &[PilotRow]) -> String {
    let (list, total) = estimate(plan, rows);
    let mut s = format!(
        "# Ladder pilot\n\nSuite `{}`, {} threads, per-deal limit {}. Rates are measured on this machine; the estimate assumes the full run goes at the same rate.\n\n| Pair | Pilot deals | Timeouts | Deals/s | Declared deals | Estimated time |\n|---|---|---|---|---|---|\n",
        plan.suite,
        plan.threads,
        plan.limit
            .map_or("none".into(), |l| format!("{} s", l.as_secs())),
    );
    for (row, (_, n, rate, secs)) in rows.iter().zip(&list) {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {:.3} | {n} | {} |",
            row.pair,
            row.deals,
            row.timeouts,
            rate.unwrap_or(0.0),
            secs.map_or("unknown".into(), duration)
        );
    }
    let _ = writeln!(
        s,
        "\nEstimated wall time of the full run: **{}**",
        total.map_or("unknown (pair missing in pilot)".into(), duration)
    );
    s
}

pub fn write_pilot(plan: &Plan, out: &Path, rows: &[PilotRow]) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let markdown = pilot_markdown(plan, rows);
    let rows: Vec<Value> = rows
        .iter()
        .map(|r| json!({"pair": r.pair, "deals": r.deals, "timeouts": r.timeouts, "seconds": r.seconds}))
        .collect();
    let doc = json!({"fingerprint": plan.fingerprint(), "threads": plan.threads, "rows": rows});
    std::fs::write(out.join("pilot.json"), doc.to_string()).map_err(|e| e.to_string())?;
    std::fs::write(out.join("pilot.md"), markdown).map_err(|e| e.to_string())
}

pub fn read_pilot(plan: &Plan, out: &Path) -> Result<Vec<PilotRow>, String> {
    let text = std::fs::read_to_string(out.join("pilot.json")).map_err(|_| {
        "no pilot.json in the output directory: run `ladder pilot` first (or pass --no-pilot)"
            .to_string()
    })?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if v["fingerprint"] != plan.fingerprint() {
        return Err(
            "pilot.json belongs to different engines or settings; run the pilot again".into(),
        );
    }
    v["rows"]
        .as_array()
        .ok_or("pilot.json: rows")?
        .iter()
        .map(|r| {
            Ok(PilotRow {
                pair: r["pair"].as_str().ok_or("pair")?.into(),
                deals: r["deals"].as_u64().ok_or("deals")? as usize,
                timeouts: r["timeouts"].as_u64().ok_or("timeouts")? as usize,
                seconds: r["seconds"].as_f64().ok_or("seconds")?,
            })
        })
        .collect::<Result<_, &str>>()
        .map_err(String::from)
}

struct PairData {
    i: usize,
    j: usize,
    declared: usize,
    records: Vec<DealRecord>,
}

fn load(plan: &Plan, out: &Path) -> Vec<PairData> {
    plan.pairs()
        .into_iter()
        .map(|(i, j)| {
            let declared = plan.pair_deals(i, j);
            let name = plan.pair_name(i, j);
            let mut records = Vec::new();
            for start in (0..declared).step_by(plan.chunk.max(1)) {
                let len = plan.chunk.min(declared - start);
                if let Some(r) = load_chunk(out, &name, start, len) {
                    records.extend(r);
                }
            }
            PairData {
                i,
                j,
                declared,
                records,
            }
        })
        .collect()
}

fn pct(part: u32, all: u32) -> String {
    if all == 0 {
        "–".into()
    } else {
        format!("{:.1} %", 100.0 * f64::from(part) / f64::from(all))
    }
}

fn iv(i: &Interval) -> Value {
    json!({"n": i.n, "mean": i.mean, "std_error": i.std_error, "low": i.low(), "high": i.high()})
}

/// The "Kontra and Re" figures of one engine's pooled tally.
pub fn kontra_row(engine: &str, t: &Tally) -> Value {
    let rate = |part: u32, all: u32| (all > 0).then(|| f64::from(part) / f64::from(all));
    json!({
        "engine": engine,
        "kontra_said": t.kontra_said,
        "defender_games": t.defender_games,
        "kontra_rate_per_defender_game": rate(t.kontra_said, t.defender_games),
        "kontra_faced": t.kontra_faced,
        "declarer_won_after_kontra": t.kontra_declarer_won,
        "declarer_win_rate_after_kontra": rate(t.kontra_declarer_won, t.kontra_faced),
        "re_said": t.re_said,
        "re_rate": rate(t.re_said, t.kontra_faced),
        "mean_swing_with_kontra": (t.kontra_faced > 0)
            .then(|| t.kontra_declarer_swing as f64 / f64::from(t.kontra_faced)),
    })
}

/// Markdown and JSON report of every complete chunk found in `out`.
pub fn report(plan: &Plan, out: &Path) -> (String, Value) {
    let data = load(plan, out);
    let n = plan.engines.len();
    let mut tallies = vec![Tally::default(); n];
    let mut thrown = vec![0u32; n];
    // Per engine: (mean, std error) of its points per seat-game against each opponent.
    let mut per_engine: Vec<Vec<(f64, f64)>> = vec![Vec::new(); n];
    let mut pair_json = Vec::new();
    let mut pair_rows = String::new();
    let mut missing = Vec::new();
    let mut incomplete = false;
    for p in &data {
        let name = plan.pair_name(p.i, p.j);
        let ok: Vec<&(Tally, Tally, u32)> = p
            .records
            .iter()
            .filter_map(|r| r.outcome.as_ref())
            .collect();
        let timeouts = p.records.len() - ok.len();
        let done = p.records.len();
        let a_pts: Vec<f64> = ok.iter().map(|r| r.0.mean()).collect();
        let b_pts: Vec<f64> = ok.iter().map(|r| r.1.mean()).collect();
        let diff: Vec<f64> = a_pts.iter().zip(&b_pts).map(|(a, b)| a - b).collect();
        let (ia, ib, id) = (
            Interval::of(&a_pts),
            Interval::of(&b_pts),
            Interval::of(&diff),
        );
        let status = if done == 0 {
            missing.push(name.clone());
            incomplete = true;
            "missing"
        } else if done < p.declared {
            incomplete = true;
            "partial"
        } else {
            "complete"
        };
        if !ok.is_empty() {
            per_engine[p.i].push((ia.mean, ia.std_error));
            per_engine[p.j].push((ib.mean, ib.std_error));
            for r in &ok {
                tallies[p.i].merge(&r.0);
                tallies[p.j].merge(&r.1);
                thrown[p.i] += r.2;
                thrown[p.j] += r.2;
            }
        }
        let _ = writeln!(
            pair_rows,
            "| {} | {} | {done} / {} | {timeouts} | {} | {:+.2} [{:+.2}, {:+.2}] |",
            plan.engines[p.i].name,
            plan.engines[p.j].name,
            p.declared,
            status,
            id.mean,
            id.low(),
            id.high()
        );
        pair_json.push(json!({
            "a": plan.engines[p.i].name, "b": plan.engines[p.j].name,
            "declared_deals": p.declared, "deals_done": done, "timeouts": timeouts,
            "status": status, "games_per_deal": 6,
            "points_a": iv(&ia), "points_b": iv(&ib), "difference_a_minus_b": iv(&id),
        }));
    }
    // Ranking: mean over opponents of the pair means; errors combine in quadrature.
    let mut rank: Vec<(usize, f64, f64, usize)> = (0..n)
        .filter(|&e| !per_engine[e].is_empty())
        .map(|e| {
            let k = per_engine[e].len();
            let mean = per_engine[e].iter().map(|x| x.0).sum::<f64>() / k as f64;
            let se = per_engine[e].iter().map(|x| x.1 * x.1).sum::<f64>().sqrt() / k as f64;
            (e, mean, se, k)
        })
        .collect();
    rank.sort_by(|a, b| b.1.total_cmp(&a.1));
    let unranked: Vec<&str> = (0..n)
        .filter(|&e| per_engine[e].is_empty())
        .map(|e| plan.engines[e].name.as_str())
        .collect();

    let mut md = format!(
        "# Strength ladder\n\nSuite `{}`, whole games (Reizen to the last trick), Kontra/Re on, {} games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.\n\n",
        plan.suite, 6
    );
    if incomplete {
        md.push_str("**Incomplete run:** pairs below marked `missing` or `partial` lack deals; nothing is imputed.\n\n");
    }
    md.push_str("## Engines\n\n");
    for e in &plan.engines {
        let _ = writeln!(md, "- `{}`: `{}` – {}", e.name, e.spec, e.description);
    }
    md.push_str("\n## Ranking\n\nPoints per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.\n\n| Rank | Engine | Points/seat-game | 95 % interval | Opponents |\n|---|---|---|---|---|\n");
    let mut rank_json = Vec::new();
    for (r, &(e, mean, se, k)) in rank.iter().enumerate() {
        let _ = writeln!(
            md,
            "| {} | {} | {mean:+.2} | [{:+.2}, {:+.2}] | {k} |",
            r + 1,
            plan.engines[e].name,
            mean - 1.96 * se,
            mean + 1.96 * se
        );
        rank_json.push(
            json!({"rank": r + 1, "engine": plan.engines[e].name, "points_per_seat_game": mean,
            "std_error": se, "low": mean - 1.96 * se, "high": mean + 1.96 * se, "opponents": k}),
        );
    }
    if !unranked.is_empty() {
        let _ = writeln!(
            md,
            "\nNot ranked (no complete deal): {}",
            unranked.join(", ")
        );
    }
    md.push_str("\n## Pairs\n\nDifference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.\n\n| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |\n|---|---|---|---|---|---|\n");
    md.push_str(&pair_rows);
    if missing.is_empty() {
        md.push_str("\nMissing pairs: none.\n");
    } else {
        let _ = writeln!(md, "\nMissing pairs: {}.", missing.join(", "));
    }
    md.push_str("\n## Declarer and defender\n\nPooled over all pairs of the engine.\n\n| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |\n|---|---|---|---|---|---|---|\n");
    let per = |p: i64, g: u32| {
        if g == 0 {
            "–".to_string()
        } else {
            format!("{:.1}", p as f64 / f64::from(g))
        }
    };
    for (e, t) in tallies
        .iter()
        .enumerate()
        .filter(|(e, _)| !per_engine[*e].is_empty())
    {
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} |",
            plan.engines[e].name,
            t.declarer_games,
            pct(t.declarer_won, t.declarer_games),
            per(t.declarer_points, t.declarer_games),
            t.defender_games,
            pct(t.defender_won, t.defender_games),
            per(t.defender_points, t.defender_games),
        );
    }
    md.push_str("\n## Contract mix and passes\n\nContract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.\n\n| Engine | Declarer games | Null | Null won | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let mut engine_json = Vec::new();
    for (e, t) in tallies
        .iter()
        .enumerate()
        .filter(|(e, _)| !per_engine[*e].is_empty())
    {
        let suit: u32 = t.contracts[..4].iter().sum();
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} ({}) | {} / {} |",
            plan.engines[e].name,
            t.declarer_games,
            pct(t.contracts[5], t.declarer_games),
            pct(t.null_won, t.contracts[5]),
            pct(t.contracts[4], t.declarer_games),
            pct(suit, t.declarer_games),
            pct(t.hand, t.declarer_games),
            pct(t.ouvert, t.declarer_games),
            pct(t.schneider_announced, t.declarer_games),
            pct(t.schwarz_announced, t.declarer_games),
            pct(t.overbid, t.declarer_games),
            t.passes,
            pct(t.passes, t.bidding_actions()),
            thrown[e],
            t.seat_games,
        );
        let t = t.to_fields();
        engine_json.push(
            json!({"engine": plan.engines[e].name, "tally_fields": t.to_vec(),
            "thrown_in_games": thrown[e]}),
        );
    }
    md.push_str("\n## Kontra and Re\n\nPooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.\n\n| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |\n|---|---|---|---|---|---|---|---|---|\n");
    let mut kontra_json = Vec::new();
    for (e, t) in tallies
        .iter()
        .enumerate()
        .filter(|(e, _)| !per_engine[*e].is_empty())
    {
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            plan.engines[e].name,
            t.kontra_said,
            t.defender_games,
            pct(t.kontra_said, t.defender_games),
            t.kontra_faced,
            pct(t.kontra_declarer_won, t.kontra_faced),
            t.re_said,
            pct(t.re_said, t.kontra_faced),
            if t.kontra_faced == 0 {
                "–".to_string()
            } else {
                format!(
                    "{:.1}",
                    t.kontra_declarer_swing as f64 / f64::from(t.kontra_faced)
                )
            },
        );
        kontra_json.push(kontra_row(&plan.engines[e].name, t));
    }
    let mut timed_out = Vec::new();
    let seeds = plan.deal_seeds(data.iter().map(|p| p.declared).max().unwrap_or(0));
    for p in &data {
        for r in p.records.iter().filter(|r| r.outcome.is_none()) {
            timed_out.push((plan.pair_name(p.i, p.j), r.deal, seeds[r.deal]));
        }
    }
    let timeouts = timed_out.len();
    let _ = writeln!(md, "\nTimed-out deals in total: {timeouts}.");
    if !timed_out.is_empty() {
        md.push_str("\nEach was retried once and timed out again; excluded from the statistics.\n\n| Pair | Deal | Seed |\n|---|---|---|\n");
        for (pair, deal, seed) in &timed_out {
            let _ = writeln!(md, "| {pair} | {deal} | {seed} |");
        }
    }
    let timed_out_json: Vec<Value> = timed_out
        .iter()
        .map(|(pair, deal, seed)| json!({"pair": pair, "deal": deal, "seed": seed}))
        .collect();
    let json = json!({
        "suite": plan.suite, "complete": !incomplete, "timeouts": timeouts,
        "missing_pairs": missing, "ranking": rank_json, "unranked": unranked,
        "pairs": pair_json, "engines": engine_json,
        "kontra_re": kontra_json, "timed_out_deals": timed_out_json,
        "tally_field_order": "seat_games, points, declarer_games, declarer_won, declarer_points, defender_games, defender_won, defender_points, bids, holds, passes, contracts[kreuz,pik,herz,karo,grand,null], hand, schneider_announced, schwarz_announced, ouvert, kontra_said, kontra_faced, re_said, kontra_declarer_won, kontra_declarer_swing, overbid, null_won",
    });
    (md, json)
}

pub fn write_report(plan: &Plan, out: &Path) -> Result<(String, Value), String> {
    let (md, json) = report(plan, out);
    std::fs::write(out.join("report.md"), &md).map_err(|e| e.to_string())?;
    std::fs::write(
        out.join("report.json"),
        serde_json::to_string_pretty(&json).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    Ok((md, json))
}
