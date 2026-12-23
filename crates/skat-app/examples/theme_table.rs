// SPDX-License-Identifier: EUPL-1.2

//! Scans seeded deals for card-play theme positions with the shared analysis
//! and prints the found table entries as JSON lines (one per line) on stdout,
//! progress on stderr. Offline tool for `theme_table.json`:
//! `cargo run --release -p skat-app --example theme_table -- FROM TO [THEME...]`
//! (deals FROM..TO; theme ids as in `CardTheme::id`, default all).

use skat_app::{CardTheme, scan_deal};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, rest @ ..] = &args[..] else {
        eprintln!("usage: theme_table FROM TO [THEME...]");
        std::process::exit(2);
    };
    let themes: Vec<CardTheme> = if rest.is_empty() {
        CardTheme::ALL.to_vec()
    } else {
        rest.iter()
            .map(|id| {
                CardTheme::ALL
                    .into_iter()
                    .find(|t| t.id() == id)
                    .expect("known theme id")
            })
            .collect()
    };
    let (from, to): (u64, u64) = (from.parse().unwrap(), to.parse().unwrap());
    for deal in from..to {
        let started = std::time::Instant::now();
        let found = scan_deal(deal, &themes);
        eprintln!(
            "deal {deal}: {} found in {:?}",
            found.len(),
            started.elapsed()
        );
        for entry in found {
            println!("{}", serde_json::to_string(&entry).unwrap());
        }
    }
}
