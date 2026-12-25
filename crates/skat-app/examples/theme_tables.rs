// SPDX-License-Identifier: EUPL-1.2

//! Re-derives **every** row of `theme_table.json` and `pre_theme_table.json`
//! with the shared analysis, lists the stale rows and replaces each with a
//! valid one at the same place in the file:
//! `cargo run --release -p skat-app --example theme_tables [-- OPTIONS]`
//!
//! - `--check`: only list the stale rows; write nothing.
//! - `--deals N`: scan at most N new deals per stale row (default 2000).
//! - `--dir DIR`: the folder of the two tables (default: the source tree's).
//!
//! Exit status 0: every row is valid or was replaced; 1: stale rows remain;
//! 2: wrong arguments or unreadable tables. Replacement order: see
//! `skat_app::replace_stale`. Earlier table versions come from `git log`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde::Serialize;
use serde::de::DeserializeOwned;
use skat_app::{PreEntry, TableEntry, TableRow, replace_stale, stale_rows};

struct Options {
    check: bool,
    deals: u64,
    dir: PathBuf,
}

fn options() -> Result<Options, String> {
    let mut o = Options {
        check: false,
        deals: 2000,
        dir: Path::new(env!("CARGO_MANIFEST_DIR")).join("src/training"),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--check" => o.check = true,
            "--deals" => o.deals = value()?.parse().map_err(|e| format!("--deals: {e}"))?,
            "--dir" => o.dir = value()?.into(),
            _ => return Err(format!("unknown argument {arg}")),
        }
    }
    Ok(o)
}

/// The rows of every committed version of `path`, newest first. Rows of an
/// older format are skipped.
fn earlier<R: DeserializeOwned>(path: &Path) -> Result<Vec<R>, String> {
    let dir = path.parent().ok_or("table without a folder")?;
    let name = path.file_name().ok_or("table without a name")?;
    let name = name.to_string_lossy();
    let git = |args: &[&str]| -> Result<String, String> {
        let out = Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .map_err(|e| format!("git: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        String::from_utf8(out.stdout).map_err(|e| format!("git {args:?}: {e}"))
    };
    let mut rows = Vec::new();
    for commit in git(&["log", "--format=%H", "--", &name])?.lines() {
        // A commit that deleted the file has no version of it.
        let Ok(text) = git(&["show", &format!("{commit}:./{name}")]) else {
            continue;
        };
        let values: Vec<serde_json::Value> =
            serde_json::from_str(&text).map_err(|e| format!("{name} at {commit}: {e}"))?;
        rows.extend(
            values
                .into_iter()
                .filter_map(|v| serde_json::from_value(v).ok()),
        );
    }
    Ok(rows)
}

/// Lists (and unless `check`, replaces) the stale rows of one table; returns
/// how many stale rows remain in the file.
fn refresh<R>(o: &Options, name: &str) -> Result<usize, String>
where
    R: TableRow + Serialize + DeserializeOwned,
{
    let path = o.dir.join(name);
    let mut text = std::fs::read_to_string(&path).map_err(|e| format!("{path:?}: {e}"))?;
    let rows: Vec<R> = serde_json::from_str(&text).map_err(|e| format!("{path:?}: {e}"))?;
    let place = |r: &R| {
        let (theme, deal, step) = r.place();
        format!("{theme} deal {deal} step {step}")
    };
    let why = |i: usize| {
        if rows[..i].iter().any(|r| r.place() == rows[i].place()) {
            "listed twice"
        } else {
            "stale"
        }
    };
    let started = std::time::Instant::now();
    if o.check {
        let stale = stale_rows(&rows);
        for &i in &stale {
            println!("{name} row {}: {}: {}", i + 1, why(i), place(&rows[i]));
        }
        println!(
            "{name}: {} of {} rows stale ({:?})",
            stale.len(),
            rows.len(),
            started.elapsed()
        );
        return Ok(stale.len());
    }
    let old_rows = if rows.iter().any(R::is_rare) {
        earlier(&path)?
    } else {
        Vec::new()
    };
    let found = replace_stale(&rows, &old_rows, o.deals);
    let json = |r: &R| serde_json::to_string(r).map_err(|e| e.to_string());
    // Edit the text row by row, so the file keeps its layout. Rows come in
    // file order; `from` steps past each one, so equal rows stay apart.
    let mut from = 0;
    let mut left = 0;
    let mut next = 0;
    for (i, row) in rows.iter().enumerate() {
        let old = json(row)?;
        let at = from
            + text[from..]
                .find(&old)
                .ok_or(format!("{name} row {}: not in the written form", i + 1))?;
        from = at + old.len();
        let Some(stale) = found.get(next).filter(|s| s.index == i) else {
            continue;
        };
        next += 1;
        match &stale.replacement {
            Some((new, source)) => {
                let new_text = json(new)?;
                text.replace_range(at..from, &new_text);
                from = at + new_text.len();
                println!(
                    "{name} row {}: {}: {} -> {} ({source:?})",
                    i + 1,
                    why(i),
                    place(row),
                    place(new)
                );
            }
            None => {
                left += 1;
                println!(
                    "{name} row {}: {}: {} -> no replacement",
                    i + 1,
                    why(i),
                    place(row)
                );
            }
        }
    }
    if found.len() > left {
        std::fs::write(&path, text).map_err(|e| format!("{path:?}: {e}"))?;
    }
    println!(
        "{name}: {} of {} rows stale, {} replaced ({:?})",
        found.len(),
        rows.len(),
        found.len() - left,
        started.elapsed()
    );
    Ok(left)
}

fn run() -> Result<usize, String> {
    let o = options()?;
    Ok(refresh::<TableEntry>(&o, "theme_table.json")?
        + refresh::<PreEntry>(&o, "pre_theme_table.json")?)
}

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("theme_tables: {e}");
            ExitCode::from(2)
        }
    }
}
