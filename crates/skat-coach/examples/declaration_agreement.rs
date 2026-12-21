// SPDX-License-Identifier: EUPL-1.2

//! Agreement report for the declaration advice (#741): the advice at the app
//! budget against a reference run of the same sampled-play engine with four
//! times the distributions and another seed, and against the plain counting
//! rule. Disagreements are listed, not hidden. Prints Markdown.
//!
//! `cargo run --release -p skat-coach --example declaration_agreement > report.md`

#[path = "../tests/support/declaration.rs"]
mod support;

use skat_analysis::declaration_plan::declare;
use skat_analysis::{Budget, policy};
use skat_coach::declaration::advise;
use skat_core::{Announcement, GameType};

const APP: Budget = Budget {
    samples: 16,
    nodes_per_task: 100_000_000,
};
const REFERENCE: Budget = Budget {
    samples: 64,
    nodes_per_task: 100_000_000,
};

fn name(a: Announcement) -> String {
    let game = match a.game {
        GameType::Farbe(s) => format!("{s:?}"),
        GameType::Grand => "Grand".into(),
        GameType::Null => "Null".into(),
    };
    let mut extra = String::new();
    for (on, word) in [
        (a.schneider, " Schneider"),
        (a.schwarz, " Schwarz"),
        (a.ouvert, " Ouvert"),
    ] {
        if on {
            extra.push_str(word);
        }
    }
    format!("{game}{extra}")
}

fn main() {
    let fixtures: Vec<_> = support::thirty_hands()
        .into_iter()
        .chain(support::constructed_hands())
        .collect();
    println!("# Declaration advice agreement (#741)\n");
    println!(
        "Advice: {} sampled distributions, seed 1000+n. Reference: {} distributions, seed 9000+n, same double-dummy engine. Counting: `policy::choose_game` on the ten cards played.\n",
        APP.samples, REFERENCE.samples
    );
    println!("| Hand | Advice | Win % | Value | Overbid % | Reference | Counting | Agrees |");
    println!("|---|---|---|---|---|---|---|---|");
    let (mut agree, mut count_agree) = (0, 0);
    let mut disagreements = Vec::new();
    for (n, f) in fixtures.iter().enumerate() {
        let n = n as u64;
        let plan = declare(&f.view, APP, 1000 + n, None).unwrap();
        let a = advise(&plan, f.view.hand).unwrap();
        let reference = declare(&f.view, REFERENCE, 9000 + n, None).unwrap();
        let best = reference.best().unwrap();
        let rule = policy::choose_game(f.view.hand).0;
        let same = a.announcement == best.announcement;
        let close = reference
            .options
            .iter()
            .find(|o| o.announcement == a.announcement)
            .is_some_and(|o| reference.is_close(o));
        agree += usize::from(same);
        count_agree += usize::from(rule == a.announcement.game);
        println!(
            "| {} | {} | {} | {}-{} vs {} | {} | {} | {} | {} |",
            f.label,
            name(a.announcement),
            a.win_percent,
            a.value_low,
            a.value_high,
            a.bid,
            a.overbid_percent,
            name(best.announcement),
            match rule {
                GameType::Farbe(s) => format!("{s:?}"),
                GameType::Grand => "Grand".into(),
                GameType::Null => "Null".into(),
            },
            if same {
                "yes"
            } else if close {
                "no (close)"
            } else {
                "no"
            }
        );
        if !same {
            disagreements.push(format!(
                "- {}: advice {} ({:.1} points in the reference run: {}), reference best {} ({:.1})",
                f.label,
                name(a.announcement),
                reference
                    .options
                    .iter()
                    .find(|o| o.announcement == a.announcement)
                    .map_or(f64::NAN, |o| o.expected_score),
                if close { "close" } else { "clearly weaker" },
                name(best.announcement),
                best.expected_score
            ));
        }
    }
    println!(
        "\nAgreement with the reference run: {agree} of {}. Same game as the counting rule: {count_agree} of {}.\n",
        fixtures.len(),
        fixtures.len()
    );
    println!("## Disagreements with the reference run\n");
    if disagreements.is_empty() {
        println!("None.");
    }
    for line in disagreements {
        println!("{line}");
    }
}
