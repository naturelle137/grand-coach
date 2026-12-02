// SPDX-License-Identifier: EUPL-1.2

//! The family registry must not change any existing case. The golden file
//! holds, per public and reserved case: index order, ID, version, seed,
//! family, role, and a hash of the permitted view, question and feedback
//! (the stored answers). `UPDATE_PRACTICE_GOLDEN=1` rewrites it; do that only
//! for a deliberate catalogue revision.

use skat_app::practice_catalogue::{PRACTICE_CASES, PracticeCase, RESERVED_CASES};
use std::fmt::Write;

const GOLDEN: &str = include_str!("fixtures/practice_registry_golden.txt");

fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn line(case: PracticeCase) -> String {
    let p = case.position().expect("case reconstructs");
    let detail = format!("{:?}|{:?}|{:?}", p.view(), p.question(), p.feedback());
    format!(
        "{} v{} seed={} {:?} {:?} {:016x}",
        case.id(),
        case.version(),
        case.seed(),
        case.family(),
        case.role(),
        fnv(&detail)
    )
}

#[test]
fn registry_leaves_every_existing_case_unchanged() {
    let mut now = String::new();
    for case in PRACTICE_CASES.into_iter().chain(RESERVED_CASES) {
        writeln!(now, "{}", line(case)).unwrap();
    }
    if std::env::var_os("UPDATE_PRACTICE_GOLDEN").is_some() {
        std::fs::write(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/practice_registry_golden.txt"
            ),
            &now,
        )
        .unwrap();
        return;
    }
    assert_eq!(now, GOLDEN);
}

#[test]
fn every_case_resolves_by_id_and_version() {
    for case in PRACTICE_CASES.into_iter().chain(RESERVED_CASES) {
        assert_eq!(PracticeCase::find(case.id(), case.version()), Some(case));
    }
}
