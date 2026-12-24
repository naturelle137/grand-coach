// SPDX-License-Identifier: EUPL-1.2

//! Whole-game strength ladder (#722, protocol in `docs/ai.md`): every engine
//! pair plays complete games on the same seeded deals with all seat
//! rotations, in resumable chunks.
//!
//! ```sh
//! # 1. measure deals/second per pair and print the estimated wall time
//! cargo run --locked --release -p skat-ai --example ladder -- pilot \
//!     --run r1 --deals 2000 --search-deals 200 --model ../grand-coach-data/m.gcnn
//! # 2. the full run (refuses without --deals; kill and restart to resume)
//! cargo run --locked --release -p skat-ai --example ladder -- run \
//!     --run r1 --deals 2000 --search-deals 200 --model ../grand-coach-data/m.gcnn
//! # 3. report only (Markdown + JSON of the chunks done so far)
//! cargo run --locked --release -p skat-ai --example ladder -- report --run r1 ...
//! ```
//!
//! Options (all commands): `--run NAME` (default `default`) and `--out DIR`
//! (default `../grand-coach-data/ladder/<run>`); `--suite tuning|validation`
//! (default `validation`); `--first F` starts at the suite's deal F (a fresh
//! range for a declared run); `--engine NAME=SPEC` (repeatable; SPEC as in
//! `calibrate`, e.g. `nn:PATH@strong`, `hybrid:PATH`, `s6t4`);
//! the Classic levels `rookie easy medium strong goldfish` always play (drop
//! them with `--no-classic`);
//! `--only-pair A,B` (repeatable) restricts the run to those pairs (a rerun
//! of a few pairs into its own `--run`); `--model PATH` adds `neural=nn:PATH@strong`, `neural-strong=nn-strong:PATH`
//! and `hybrid=hybrid:PATH`; `--deals N` (pairs of non-search engines, also
//! required to run), `--search-deals M` (pairs with a search engine, default
//! N), `--pair-deals A,B=K` (per pair, repeatable); `--chunk K` deals per
//! chunk (default 10); `--threads T` (default 4); `--limit-secs S` wall limit
//! per deal (default 300, 0 = none). `pilot` also takes `--pilot-deals P`
//! (per pair, default 4); `run` needs the pilot's `pilot.json` unless
//! `--no-pilot`, and prints the estimate before starting; `--max-chunks K`
//! stops after K chunks (resume test).

#[path = "support/ladder_core.rs"]
mod ladder_core;
#[path = "support/specs.rs"]
mod specs;

use std::path::PathBuf;
use std::time::Duration;

use ladder_core::{Engine, Plan};

fn fail(msg: &str) -> ! {
    eprintln!("ladder: {msg}");
    std::process::exit(2);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let command = args
        .next()
        .unwrap_or_else(|| fail("command: pilot, run or report"));
    let args: Vec<String> = args.collect();
    let (mut run, mut out, mut suite) = ("default".to_string(), None, "validation".to_string());
    let (mut deals, mut search_deals, mut pilot_deals) = (None::<usize>, None::<usize>, 4usize);
    let (mut chunk, mut threads, mut limit) = (10usize, 4usize, 300u64);
    let mut first = 0usize;
    let (mut specs, mut overrides) = (Vec::<String>::new(), Vec::new());
    let mut only_pairs = Vec::<(String, String)>::new();
    let (mut no_pilot, mut no_classic, mut max_chunks) = (false, false, None::<usize>);
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "--no-pilot" {
            no_pilot = true;
            i += 1;
            continue;
        }
        if flag == "--no-classic" {
            no_classic = true;
            i += 1;
            continue;
        }
        let value = args
            .get(i + 1)
            .unwrap_or_else(|| fail(&format!("{flag} needs a value")))
            .clone();
        let num = || -> usize {
            value
                .parse()
                .unwrap_or_else(|_| fail(&format!("{flag}: number expected")))
        };
        match flag {
            "--run" => run = value.clone(),
            "--out" => out = Some(PathBuf::from(&value)),
            "--suite" => suite = value.clone(),
            "--first" => first = num(),
            "--engine" => specs.push(value.clone()),
            "--model" => {
                specs.push(format!("neural=nn:{value}@strong"));
                specs.push(format!("neural-strong=nn-strong:{value}"));
                specs.push(format!("hybrid=hybrid:{value}"));
            }
            "--deals" => deals = Some(num()),
            "--search-deals" => search_deals = Some(num()),
            "--pair-deals" => {
                let (pair, n) = value
                    .split_once('=')
                    .unwrap_or_else(|| fail("--pair-deals A,B=K"));
                let (a, b) = pair
                    .split_once(',')
                    .unwrap_or_else(|| fail("--pair-deals A,B=K"));
                let n = n
                    .parse()
                    .unwrap_or_else(|_| fail("--pair-deals: number expected"));
                overrides.push((a.to_string(), b.to_string(), n));
            }
            "--only-pair" => {
                let (a, b) = value
                    .split_once(',')
                    .unwrap_or_else(|| fail("--only-pair A,B"));
                only_pairs.push((a.to_string(), b.to_string()));
            }
            "--chunk" => chunk = num().max(1),
            "--threads" => threads = num().max(1),
            "--limit-secs" => limit = num() as u64,
            "--pilot-deals" => pilot_deals = num().max(1),
            "--max-chunks" => max_chunks = Some(num()),
            other => fail(&format!("unknown option {other}")),
        }
        i += 2;
    }
    if !["tuning", "validation"].contains(&suite.as_str()) {
        fail("--suite: tuning or validation");
    }
    if !no_classic {
        let classic =
            ["rookie", "easy", "medium", "strong", "goldfish"].map(|l| format!("{l}={l}"));
        specs.splice(0..0, classic);
    }
    let engines: Vec<Engine> = specs
        .iter()
        .map(|s| Engine::parse(s).unwrap_or_else(|e| fail(&e)))
        .collect();
    let names: Vec<&str> = engines.iter().map(|e| e.name.as_str()).collect();
    for (k, n) in names.iter().enumerate() {
        if names[..k].contains(n) {
            fail(&format!("duplicate engine name {n}"));
        }
    }
    for (a, b) in &only_pairs {
        if !names.contains(&a.as_str()) || !names.contains(&b.as_str()) {
            fail(&format!("--only-pair names an unknown engine: {a},{b}"));
        }
    }
    for (a, b, _) in &overrides {
        if !names.contains(&a.as_str()) || !names.contains(&b.as_str()) {
            fail(&format!("--pair-deals names an unknown engine: {a},{b}"));
        }
    }
    let Some(deals) = deals else {
        fail(
            "--deals N is required: the ladder never runs, estimates or reports without a declared number of deals",
        )
    };
    let plan = Plan {
        suite,
        first,
        engines,
        deals,
        search_deals: search_deals.unwrap_or(deals),
        overrides,
        chunk,
        threads,
        only_pairs,
        limit: (limit > 0).then(|| Duration::from_secs(limit)),
    };
    let out = out.unwrap_or_else(|| PathBuf::from(format!("../grand-coach-data/ladder/{run}")));
    match command.as_str() {
        "pilot" => {
            ladder_core::init_run(&plan, &out).unwrap_or_else(|e| fail(&e));
            let rows = ladder_core::pilot(&plan, pilot_deals, true);
            ladder_core::write_pilot(&plan, &out, &rows).unwrap_or_else(|e| fail(&e));
            println!("{}", ladder_core::pilot_markdown(&plan, &rows));
        }
        "run" => {
            ladder_core::init_run(&plan, &out).unwrap_or_else(|e| fail(&e));
            if no_pilot {
                eprintln!("no pilot estimate (--no-pilot)");
            } else {
                let rows = ladder_core::read_pilot(&plan, &out).unwrap_or_else(|e| fail(&e));
                println!("{}", ladder_core::pilot_markdown(&plan, &rows));
            }
            let played = ladder_core::run(&plan, &out, max_chunks, true);
            eprintln!("{played} chunks played");
            let (md, _) = ladder_core::write_report(&plan, &out).unwrap_or_else(|e| fail(&e));
            println!("{md}");
        }
        "report" => {
            let (md, _) = ladder_core::write_report(&plan, &out).unwrap_or_else(|e| fail(&e));
            println!("{md}");
        }
        other => fail(&format!("unknown command {other}")),
    }
}
