// SPDX-License-Identifier: EUPL-1.2

//! The checked-in fixture dataset (`fixtures/selfplay`, #70): two self-play
//! deals of the teacher with analysed Kontra, generated with
//! `nn-train generate tools/nn-train/fixtures/selfplay --deals 2 --shard-deals 1 --seed 0 --teacher-kontra`.
//! The teacher labels with the shared analysis, so a change there can change
//! these records: regenerate them with the command above (#820).

use std::fs;
use std::path::{Path, PathBuf};

use nn_train::selfplay::{RECORD_FORMAT, RunSeed, Split, Table, TeacherProfile, play_deal};
use nn_train::shards::{
    DATASET_FORMAT, LabelReport, Manifest, read_manifest, read_shard, validate_labels, verify,
};
use nn_train::train::{Hyper, load};
use skat_nn::ENCODER_VERSION;

const TEACHER: TeacherProfile = TeacherProfile::STRONG_KONTRA;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/selfplay")
}

fn copy_of_fixture(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for entry in fs::read_dir(fixture()).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), dir.join(entry.file_name())).unwrap();
    }
    dir
}

#[test]
fn fixture_is_complete_small_and_strong() {
    let dir = fixture();
    let m = read_manifest(&dir).unwrap();
    assert_eq!(m.dataset_format, DATASET_FORMAT);
    assert_eq!(m.record_format, RECORD_FORMAT);
    assert_eq!(m.table().unwrap(), Table::Teacher);
    assert_eq!(m.profile, TEACHER.name);
    let written = Manifest::new("", TEACHER, Table::Teacher, 0, 2, 1);
    assert_eq!(m.profile_detail, written.profile_detail);
    assert_eq!((m.seed, m.deals, m.shard_deals), (0, 2, 1));
    let v = verify(&dir).unwrap();
    assert_eq!((v.complete, v.incomplete), (2, 0));
    // A tiny fixture, not a dataset.
    let bytes: u64 = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().metadata().unwrap().len())
        .sum();
    assert!(bytes < 256 * 1024, "{bytes} bytes");
    for deal in 0..2 {
        let records = read_shard(&dir, deal).unwrap();
        let split = Split::of(RunSeed(0).deal_seed(deal));
        assert!(records.iter().all(|r| r.deal == deal && r.split == split));
        let seats: std::collections::BTreeSet<_> = records.iter().map(|r| r.view.seat).collect();
        assert_eq!(seats.len(), 3);
        assert!(records.iter().any(|r| r.teacher.status.is_some()));
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn fixture_regenerates_identically() {
    let dir = fixture();
    for deal in 0..2 {
        let expected = read_shard(&dir, deal).unwrap();
        let records = play_deal(RunSeed(0), TEACHER.profile, Table::Teacher, deal);
        assert_eq!(records, expected, "deal {deal}");
    }
}

/// Older datasets still read and train: format 1 lacks only optional fields
/// of later formats, which a teacher-only run has none of, and records hold
/// raw views, so the encoder version of their run does not matter.
#[test]
fn format_1_dataset_still_reads() {
    let dir = copy_of_fixture("nn-train-format-1");
    let manifest = dir.join("manifest.json");
    let text = fs::read_to_string(&manifest).unwrap();
    let format = format!("\"record_format\": {RECORD_FORMAT},");
    let encoder = format!("\"encoder_version\": {ENCODER_VERSION},");
    assert!(text.contains(&format) && text.contains(&encoder));
    let old = text
        .replace(&format, "\"record_format\": 1,")
        .replace(&encoder, "\"encoder_version\": 1,");
    fs::write(&manifest, old).unwrap();
    let m = read_manifest(&dir).unwrap();
    assert_eq!((m.record_format, m.encoder_version), (1, 1));
    let v = verify(&dir).unwrap();
    assert_eq!((v.complete, v.incomplete), (2, 0));
    for deal in 0..2 {
        assert_eq!(
            read_shard(&dir, deal).unwrap(),
            read_shard(&fixture(), deal).unwrap()
        );
    }
    let data = load(std::slice::from_ref(&dir), &Hyper::default()).unwrap();
    assert!(data.train.rows() > 0);
    fs::remove_dir_all(dir).unwrap();
}

/// A time-capped run leaves incomplete shards; label validation counts the
/// complete ones instead of failing (#422).
#[test]
fn label_validation_leaves_out_incomplete_shards() {
    let dir = copy_of_fixture("nn-train-labels-incomplete");
    let all = validate_labels(&dir).unwrap();
    fs::remove_file(dir.join("shard-00001.done")).unwrap();
    let part = validate_labels(&dir).unwrap();
    assert_eq!((all.incomplete_shards, part.incomplete_shards), (0, 1));
    let labels = |r: &LabelReport| r.kinds.values().map(|k| k.0).sum::<u64>();
    assert!(labels(&part) > 0 && labels(&part) < labels(&all));
    fs::remove_dir_all(dir).unwrap();
}
