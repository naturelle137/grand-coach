// SPDX-License-Identifier: EUPL-1.2

//! CI-sized smoke test of the whole-game ladder (#722): tiny N, an
//! interrupted run equals an uninterrupted one, the report lists missing
//! pairs, a changed engine set is refused.

#[path = "../examples/support/ladder_core.rs"]
mod ladder_core;
#[path = "../examples/support/specs.rs"]
mod specs;

use std::path::PathBuf;

use ladder_core::{Engine, Plan};

fn plan(engines: &[&str], threads: usize) -> Plan {
    Plan {
        suite: "validation".into(),
        first: 0,
        engines: engines
            .iter()
            .map(|e| {
                Engine::parse(&if e.contains('=') {
                    e.to_string()
                } else {
                    format!("{e}={e}")
                })
                .unwrap()
            })
            .collect(),
        deals: 3,
        search_deals: 2,
        overrides: vec![("easy".into(), "easyb".into(), 2)],
        chunk: 1,
        threads,
        only_pairs: vec![],
        limit: None,
    }
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ladder-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn interrupted_run_equals_uninterrupted_run() {
    let engines = ["rookie", "easy=easy-rules", "easyb=easy-rules"];
    let (full, cut) = (dir("full"), dir("cut"));
    let p = plan(&engines, 2);
    ladder_core::init_run(&p, &full).unwrap();
    ladder_core::run(&p, &full, None, false);
    ladder_core::init_run(&p, &cut).unwrap();
    assert_eq!(ladder_core::run(&p, &cut, Some(2), false), 2);
    let (partial, json) = ladder_core::report(&p, &cut);
    assert!(partial.contains("Incomplete run"));
    assert_eq!(json["complete"], false);
    assert!(!json["missing_pairs"].as_array().unwrap().is_empty());
    // "restart": the remaining chunks only
    let rest = ladder_core::run(&p, &cut, None, false);
    assert_eq!(ladder_core::run(&p, &cut, None, false), 0);
    assert!(rest > 0);
    let (a, aj) = ladder_core::report(&p, &full);
    let (b, bj) = ladder_core::report(&p, &cut);
    assert_eq!(a, b);
    assert_eq!(aj, bj);
    assert_eq!(aj["complete"], true);
    assert_eq!(aj["timeouts"], 0);
    assert_eq!(aj["ranking"].as_array().unwrap().len(), 3);
    let pair = |x: &str, y: &str| {
        aj["pairs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["a"] == x && p["b"] == y)
            .unwrap()
            .clone()
    };
    assert_eq!(pair("rookie", "easy")["deals_done"], 3);
    assert_eq!(pair("easy", "easyb")["deals_done"], 2);
    let _ = std::fs::remove_dir_all(&full);
    let _ = std::fs::remove_dir_all(&cut);
}

#[test]
fn engine_change_is_refused_and_pilot_estimates() {
    let d = dir("fp");
    let p = plan(&["rookie", "easy=easy-rules"], 1);
    ladder_core::init_run(&p, &d).unwrap();
    let other = plan(&["rookie", "easyb=easy"], 1);
    assert!(ladder_core::init_run(&other, &d).is_err());
    assert!(ladder_core::read_pilot(&p, &d).is_err());
    let rows = ladder_core::pilot(&p, 2, false);
    assert_eq!(rows.len(), 1);
    ladder_core::write_pilot(&p, &d, &rows).unwrap();
    assert_eq!(ladder_core::read_pilot(&p, &d).unwrap(), rows);
    let (_, total) = ladder_core::estimate(&p, &rows);
    assert!(total.unwrap() > 0.0);
    assert!(ladder_core::pilot_markdown(&p, &rows).contains("Estimated wall time"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn timeouts_are_counted_not_dropped() {
    let d = dir("limit");
    let mut p = plan(&["rookie", "easy=easy-rules"], 1);
    p.limit = Some(std::time::Duration::ZERO);
    ladder_core::init_run(&p, &d).unwrap();
    ladder_core::run(&p, &d, None, false);
    let (md, json) = ladder_core::report(&p, &d);
    assert_eq!(json["timeouts"], 3);
    assert!(json["ranking"].as_array().unwrap().is_empty());
    assert!(md.contains("| 3 / 3 | 3 |"));
    // each is listed with its seed
    let listed = json["timed_out_deals"].as_array().unwrap();
    assert_eq!(listed.len(), 3);
    assert!(
        listed
            .iter()
            .all(|t| t["pair"] == "rookie--easy" && t["seed"].is_u64())
    );
    assert!(md.contains("| Pair | Deal | Seed |"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn search_engines_use_the_reduced_deals() {
    let p = plan(&["easy", "strong"], 1);
    assert_eq!(p.pair_deals(0, 1), 2);
    let q = plan(&["easy", "easyb=easy"], 1);
    assert_eq!(q.pair_deals(0, 1), 2);
}

#[test]
fn kontra_re_row_of_a_constructed_tally() {
    let t = skat_ai::arena::Tally {
        defender_games: 40,
        kontra_said: 10,
        kontra_faced: 8,
        kontra_declarer_won: 6,
        kontra_declarer_swing: 640,
        re_said: 2,
        ..Default::default()
    };
    let row = ladder_core::kontra_row("x", &t);
    assert_eq!(row["kontra_said"], 10);
    assert_eq!(row["kontra_rate_per_defender_game"], 0.25);
    assert_eq!(row["declarer_win_rate_after_kontra"], 0.75);
    assert_eq!(row["re_rate"], 0.25);
    assert_eq!(row["mean_swing_with_kontra"], 80.0);
    let none = ladder_core::kontra_row("y", &skat_ai::arena::Tally::default());
    assert!(none["re_rate"].is_null() && none["mean_swing_with_kontra"].is_null());
}

#[test]
fn report_has_a_kontra_and_re_table_per_engine() {
    let d = dir("kontra");
    let p = plan(&["rookie", "easy=easy-rules"], 2);
    ladder_core::init_run(&p, &d).unwrap();
    ladder_core::run(&p, &d, None, false);
    let (md, json) = ladder_core::report(&p, &d);
    assert!(md.contains("## Kontra and Re"));
    let rows = json["kontra_re"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| r["kontra_said"].is_u64() && r.get("re_rate").is_some())
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn only_pair_restricts_the_ladder() {
    let mut p = plan(&["rookie", "easy=easy-rules", "easyb=easy-rules"], 1);
    assert_eq!(p.pairs().len(), 3);
    p.only_pairs = vec![("easyb".into(), "rookie".into())];
    assert_eq!(p.pairs(), vec![(0, 2)]);
}

#[test]
fn a_later_first_deal_is_a_different_run() {
    let engines = ["rookie", "easy=easy-rules"];
    let base = plan(&engines, 1);
    let mut later = plan(&engines, 1);
    later.first = 5;
    assert_ne!(base.fingerprint(), later.fingerprint());
    let out = dir("first");
    ladder_core::init_run(&base, &out).unwrap();
    assert!(ladder_core::init_run(&later, &out).is_err());
}
