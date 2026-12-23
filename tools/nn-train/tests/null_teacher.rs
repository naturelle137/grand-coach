// SPDX-License-Identifier: EUPL-1.2

//! The Null teacher table (#753): every deal gives a seat a Null-suitable
//! hand, the seat wins the bidding and declares a plain Null, the forced
//! actions are recorded as `played`, and the run still verifies by replay.

use std::fs;
use std::num::NonZeroUsize;
use std::path::Path;
use std::time::Duration;

use nn_train::selfplay::{
    DecisionKind, RunSeed, Table, TeacherProfile, check_record, null_seat, play_deal,
};
use nn_train::shards::{Limits, Manifest, generate, read_shard, verify};
use skat_ai::{Budget, Level, Profile};
use skat_core::{Action, GameType, Seat};

const TEACHER: TeacherProfile = TeacherProfile {
    name: "test",
    profile: Profile {
        budget: Some(Budget {
            samples: 2,
            nodes_per_task: Budget::INTERACTIVE.nodes_per_task,
        }),
        ..Level::Strong.profile().without_plan()
    },
};

const SEED: RunSeed = RunSeed(753);

fn is_plain_null(a: Action) -> bool {
    matches!(a, Action::Announce(x) if x.game == GameType::Null && !x.ouvert)
}

#[test]
fn null_table_name_and_deal_search() {
    assert_eq!(Table::parse("null-teacher"), Some(Table::NullTeacher));
    assert_eq!(Table::NullTeacher.roles(1), None);
    for deal in 0..20 {
        let seed = Table::NullTeacher.deal_seed(SEED, deal);
        assert!(null_seat(seed).is_some(), "deal {deal}");
        assert_eq!(seed, Table::NullTeacher.deal_seed(SEED, deal));
    }
    // Other tables keep the plain deal seed.
    assert_eq!(Table::Teacher.deal_seed(SEED, 3), SEED.deal_seed(3));
    // A random deal is rarely Null-suitable, so the search moved some.
    assert!((0..20).any(|d| Table::NullTeacher.deal_seed(SEED, d) != SEED.deal_seed(d)));
}

#[test]
fn the_null_seat_declares_a_plain_null_with_forced_actions_recorded() {
    for deal in 0..3 {
        let records = play_deal(SEED, TEACHER.profile, Table::NullTeacher, deal);
        let seed = Table::NullTeacher.deal_seed(SEED, deal);
        let seat: Seat = null_seat(seed).expect("a Null seat");
        for r in &records {
            check_record(r).expect("record");
        }
        let declaration = records
            .iter()
            .find(|r| DecisionKind::of(&r.view) == DecisionKind::Ansage)
            .expect("a declaration");
        assert_eq!(declaration.view.seat, seat, "deal {deal}");
        assert!(is_plain_null(declaration.applied()), "deal {deal}");
        // Opponents of the Null seat never bid.
        assert!(
            records
                .iter()
                .filter(|r| DecisionKind::of(&r.view) == DecisionKind::Reizen)
                .filter(|r| r.view.seat != seat)
                .all(|r| r.applied() == Action::Pass),
            "deal {deal}"
        );
        // Card play is unforced Teacher play.
        assert!(
            records
                .iter()
                .filter(|r| r
                    .view
                    .legal_actions
                    .iter()
                    .any(|a| matches!(a, Action::Play(_))))
                .all(|r| r.played.is_none() && r.lineup.is_none()),
            "deal {deal}"
        );
    }
}

#[test]
fn a_null_run_verifies_by_replay() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nn-train-null-teacher");
    let _ = fs::remove_dir_all(&dir);
    let manifest = Manifest::new("test", TEACHER, Table::NullTeacher, 753, 2, 1);
    let limits = Limits {
        wall_time: Duration::from_secs(3600),
        disk_bytes: 1 << 30,
        cpus: NonZeroUsize::new(2).unwrap(),
        workers: NonZeroUsize::new(1).unwrap(),
    };
    generate(&dir, &manifest, TEACHER, limits).unwrap();
    verify(&dir).expect("replay verifies the forced Null deals");
    let rows = read_shard(&dir, 0).unwrap();
    assert!(rows.iter().any(|r| is_plain_null(r.applied())));
}
