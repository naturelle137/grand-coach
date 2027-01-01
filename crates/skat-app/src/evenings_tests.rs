// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::{Command, PlayerId, SeriesLength, Session, SessionConfig};

/// Plays `games` games of the series with `seed`; the learner takes the legal
/// action `choice` picks. Returns the finished series.
fn played(seed: u64, games: u32, choice: usize) -> Session {
    let config = SessionConfig {
        seed,
        series: SeriesLength::Free,
        ..SessionConfig::default()
    };
    let mut session = Session::try_new(config).unwrap();
    for number in 0..games {
        if number > 0 {
            session.execute(Command::NextGame).unwrap();
        }
        finish(&mut session, choice);
    }
    session
}

fn finish(session: &mut Session, choice: usize) {
    for _ in 0..400 {
        if session.view().result.is_some() || session.game.current_seat().is_none() {
            return;
        }
        if let Some(job) = session.opponent_job() {
            let mv = job.run(None);
            session.finish_opponent(mv).unwrap();
        } else {
            let seat = session.game.current_seat().unwrap();
            assert_eq!(PlayerId::on_seat(seat, session.dealer), PlayerId::HUMAN);
            let legal = session.game.legal_actions();
            let action = legal[choice.min(legal.len() - 1)];
            session
                .play_own(session.human_decision().unwrap(), action)
                .unwrap();
        }
    }
    panic!("the game did not end");
}

fn keep(evenings: &mut Evenings, session: &Session, date: u64) -> bool {
    evenings.record_series(
        session.sheet(),
        session.completed_recordings_privileged(),
        date,
    )
}

fn kept(evening: &Evening) -> Vec<bool> {
    evening
        .games
        .iter()
        .map(|g| g.recording.is_some())
        .collect()
}

#[test]
fn a_series_is_one_evening_with_its_sheet_and_recordings() {
    let mut session = played(1, 1, 0);
    let mut evenings = Evenings::default();
    assert!(keep(&mut evenings, &session, 100));
    assert!(!keep(&mut evenings, &session, 101), "nothing new");
    session.execute(Command::NextGame).unwrap();
    finish(&mut session, 0);
    assert!(keep(&mut evenings, &session, 200));
    let list = evenings.evenings();
    assert_eq!(list.len(), 1);
    let evening = list[0];
    assert_eq!((evening.date, evening.updated, evening.seed), (100, 200, 1));
    assert_eq!(&evening.sheet, session.sheet());
    assert_eq!(kept(evening), [true, true]);
    for (game, recording) in evening
        .games
        .iter()
        .zip(session.completed_recordings_privileged())
    {
        assert_eq!(game.recording.as_ref(), Some(recording));
    }
}

#[test]
fn the_same_seed_again_is_another_evening_and_an_exact_replay_is_not() {
    let mut evenings = Evenings::default();
    let first = played(1, 2, 0);
    keep(&mut evenings, &first, 100);
    // Replayed card for card: nothing is added.
    assert!(!keep(&mut evenings, &played(1, 1, 0), 200));
    assert!(!keep(&mut evenings, &played(1, 2, 0), 200));
    // Played differently: a second evening, the first one unchanged.
    let other = played(1, 1, usize::MAX);
    assert_ne!(
        other.completed_recordings_privileged()[0],
        first.completed_recordings_privileged()[0]
    );
    assert!(keep(&mut evenings, &other, 300));
    let list = evenings.evenings();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].updated, 300, "latest first");
    assert_eq!(&list[1].sheet, first.sheet());
}

#[test]
fn god_mode_and_an_open_display_are_not_kept() {
    let session = played(3, 1, 0);
    let mut recordings = session.completed_recordings_privileged().to_vec();
    recordings[0].context.session.display = crate::TableDisplay::Open;
    let mut evenings = Evenings::default();
    assert!(!evenings.record_series(session.sheet(), &recordings, 1));
    assert!(evenings.evenings().is_empty());
}

#[test]
fn the_oldest_recordings_go_first_and_line_and_sheet_stay() {
    let mut evenings = Evenings::default();
    for (i, seed) in [1u64, 2, 3].into_iter().enumerate() {
        keep(&mut evenings, &played(seed, 2, 0), 100 * (i as u64 + 1));
    }
    evenings.drop_old_recordings(3);
    let list = evenings.evenings();
    assert_eq!(kept(list[0]), [true, true]);
    assert_eq!(kept(list[1]), [false, true]);
    assert_eq!(kept(list[2]), [false, false]);
    assert_eq!(list[2].sheet.records.len(), 2);
}

#[test]
fn a_file_over_the_size_limit_drops_old_recordings_and_reloads() {
    let dir = std::env::temp_dir().join(format!("gc-evenings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("evenings.json");
    let mut evenings = Evenings::default();
    for seed in 1..=4u64 {
        keep(&mut evenings, &played(seed, 2, 0), seed);
    }
    let full = serde_json::to_vec(&evenings).unwrap().len();
    // The stated count must fit the stated size.
    let per_game = full / 8;
    assert!(
        per_game * MAX_KEPT_RECORDINGS < MAX_EVENINGS_BYTES,
        "{per_game} bytes per game"
    );
    let limit = full * 3 / 4;
    evenings.save_bounded(&path, limit).unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() as usize <= limit);
    let loaded = Evenings::open_local(&path).unwrap();
    assert_eq!(loaded, evenings);
    let list = loaded.evenings();
    assert_eq!(list.len(), 4);
    assert_eq!(kept(list[0]), [true, true]);
    assert!(!kept(list[3])[0]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_damaged_or_newer_file_is_refused() {
    let dir = std::env::temp_dir().join(format!("gc-evenings-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("evenings.json");
    assert_eq!(Evenings::open_local(&path), Err(LearningFileError::Missing));
    std::fs::write(&path, b"{").unwrap();
    assert_eq!(
        Evenings::open_local(&path),
        Err(LearningFileError::InvalidJson)
    );
    std::fs::write(&path, br#"{"format":2}"#).unwrap();
    assert_eq!(
        Evenings::open_local(&path),
        Err(LearningFileError::UnsupportedFormat)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_deleted_evening_does_not_come_back_with_the_running_series() {
    let mut session = played(1, 2, 0);
    let mut evenings = Evenings::default();
    keep(&mut evenings, &session, 100);
    let id = evenings.evenings()[0].id;
    let prints = evenings.delete(id);
    assert_eq!(prints.len(), 2);
    assert!(evenings.evenings().is_empty());
    assert!(!keep(&mut evenings, &session, 101));
    // The series goes on: its score counts, the deleted games stay deleted.
    session.execute(Command::NextGame).unwrap();
    finish(&mut session, 0);
    assert!(keep(&mut evenings, &session, 200));
    let evening = evenings.evenings()[0];
    assert_eq!(evening.sheet.records.len(), 3);
    assert_eq!(kept(evening), [false, false, true]);
}

#[test]
fn deleting_everything_keeps_the_running_series_out() {
    let session = played(1, 1, 0);
    let mut evenings = Evenings::default();
    keep(&mut evenings, &session, 100);
    keep(&mut evenings, &played(2, 1, 0), 100);
    evenings.clear(session.completed_recordings_privileged());
    assert!(evenings.evenings().is_empty());
    assert!(!keep(&mut evenings, &session, 101));
}
