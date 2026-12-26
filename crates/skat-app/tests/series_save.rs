// SPDX-License-Identifier: EUPL-1.2

//! "Serie fortsetzen" (#868): a series stored after every action continues
//! after the app is closed, exactly as if it had never been closed.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_app::{
    Action, Command, Level, Opponents, Phase, SeriesLength, SeriesStore, Session, SessionConfig,
    Stored, TableDisplay,
};

/// A fresh directory for one test.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "grand-coach-series-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("running-series.json")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn config(seed: u64, games: u16) -> SessionConfig {
    SessionConfig {
        seed,
        series: SeriesLength::Fixed(games),
        kontra_re: true,
        opponents: Opponents::Levels([Level::Rookie, Level::Easy]),
        ..SessionConfig::default()
    }
}

fn human_command(session: &Session, rng: &mut ChaCha8Rng) -> Command {
    let legal = session.view().legal_actions;
    if legal.is_empty() {
        return Command::NextGame;
    }
    let mut i = rng.next_u32() as usize % legal.len();
    if let Action::Bid(_) = legal[i]
        && !rng.next_u32().is_multiple_of(3)
    {
        i %= legal.len().min(4);
    }
    Command::Act(legal[i])
}

/// What "continue" must show again.
fn visible(session: &Session) -> String {
    let v = session.view();
    serde_json::to_string(&(
        (v.config, v.game_number, v.phase, v.tricks_played),
        (&v.players, &v.hand, &v.current_trick, &v.last_trick),
        (&v.sheet, v.own_skat, &v.legal_actions, &v.result),
    ))
    .unwrap()
}

/// Closes the app and opens it again.
fn restart(store: SeriesStore, session: Session) -> (SeriesStore, Session) {
    let path = store.path().to_path_buf();
    let before = visible(&session);
    drop((store, session));
    let (store, stored) = SeriesStore::open(path);
    let Stored::Series(session) = stored else {
        panic!("no series to continue: {stored:?}");
    };
    assert_eq!(visible(&session), before);
    (store, *session)
}

/// Plays `config` to the end with a seeded human; with `interrupt` the app is
/// closed at every own decision and after every game.
fn play(config: SessionConfig, interrupt: bool) -> (Session, Vec<(Phase, bool)>) {
    let dir = Dir::new();
    let (mut store, stored) = SeriesStore::open(dir.file());
    assert!(matches!(stored, Stored::Nothing));
    let mut session = Session::new(config);
    let mut rng = ChaCha8Rng::seed_from_u64(config.seed ^ 77);
    let mut closed_at = Vec::new();
    for _ in 0..2000 {
        while session.opponent_to_move() {
            session.execute(Command::AdvanceOpponent).unwrap();
            store.save(&session);
        }
        if session.view().series_finished {
            drop(store);
            assert!(!dir.file().exists(), "a finished series stays stored");
            return (session, closed_at);
        }
        if interrupt {
            let view = session.view();
            let kontra = view.legal_actions.contains(&Action::Kontra);
            closed_at.push((view.phase, kontra));
            (store, session) = restart(store, session);
        }
        let command = human_command(&session, &mut rng);
        session.execute(command).unwrap();
        store.save(&session);
    }
    panic!("series did not finish");
}

/// Seeds `seeds`, each played with and without closing the app; returns the
/// decisions at which it was closed.
fn same_games(seeds: std::ops::RangeInclusive<u64>, games: u16) -> Vec<(Phase, bool)> {
    let mut closed = Vec::new();
    for seed in seeds {
        let config = config(seed, games);
        let (whole, _) = play(config, false);
        let (broken, at) = play(config, true);
        closed.extend(at);
        assert_eq!(broken.sheet(), whole.sheet(), "seed {seed}");
        assert_eq!(
            broken.completed_recordings_privileged(),
            whole.completed_recordings_privileged(),
            "seed {seed}"
        );
    }
    closed
}

#[test]
fn an_interrupted_series_plays_the_same_games() {
    same_games(1..=1, 3);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn closing_at_every_kind_of_own_decision_changes_nothing() {
    // Enough seeds to close the app at every kind of own decision.
    let closed = same_games(1..=12, 4);
    for phase in [
        Phase::Reizen,
        Phase::SkatAufnahme,
        Phase::Druecken,
        Phase::Ansage,
        Phase::Spiel,
        Phase::Beendet,
    ] {
        assert!(
            closed.iter().any(|c| c.0 == phase),
            "never closed in {phase:?}"
        );
    }
    assert!(
        closed.iter().any(|c| c.1),
        "never closed at a Kontra decision"
    );
}

/// A session with one own action, stored in `dir`.
fn stored_series(dir: &Dir, config: SessionConfig) -> Session {
    let (mut store, _) = SeriesStore::open(dir.file());
    let mut session = Session::new(config);
    session.run_opponents();
    let action = session.view().legal_actions[0];
    session.execute(Command::Act(action)).unwrap();
    store.save(&session);
    session
}

#[test]
fn an_open_display_series_keeps_its_mark() {
    let dir = Dir::new();
    let config = SessionConfig {
        display: TableDisplay::Open,
        ..config(3, 3)
    };
    stored_series(&dir, config);
    let (_, Stored::Series(session)) = SeriesStore::open(dir.file()) else {
        panic!("not stored");
    };
    assert_eq!(session.config(), config);
    assert!(session.view().open_cards.is_some());
}

#[test]
fn god_mode_and_practice_are_not_stored() {
    let dir = Dir::new();
    stored_series(
        &dir,
        SessionConfig {
            opponents: Opponents::GodMode,
            ..config(3, 3)
        },
    );
    assert!(!dir.file().exists());

    // Practising a game must neither store the attempt nor lose the series.
    let dir = Dir::new();
    let live = stored_series(&dir, config(5, 3));
    let kept = std::fs::read(dir.file()).unwrap();
    let recording = live.export_current_recording_privileged().unwrap();
    let mut practice = live.start_practice(&recording).unwrap();
    let (mut store, _) = SeriesStore::open(dir.file());
    practice.run_opponents();
    store.save(&practice);
    drop(store);
    assert_eq!(std::fs::read(dir.file()).unwrap(), kept);
}

#[test]
fn an_ended_or_abandoned_series_is_not_offered_again() {
    let dir = Dir::new();
    let mut session = Session::new(SessionConfig {
        series: SeriesLength::Free,
        ..config(2, 3)
    });
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let (mut store, _) = SeriesStore::open(dir.file());
    while session.sheet().records.is_empty() {
        session.run_opponents();
        if session.sheet().records.is_empty() {
            let command = human_command(&session, &mut rng);
            session.execute(command).unwrap();
        }
    }
    store.save(&session);
    session.execute(Command::EndSeries).unwrap();
    store.save(&session);
    drop(store);
    assert!(!dir.file().exists());

    stored_series(&dir, config(5, 3));
    let (mut store, _) = SeriesStore::open(dir.file());
    store.remove();
    drop(store);
    assert!(!dir.file().exists());
}

#[test]
fn a_damaged_or_foreign_file_is_refused_and_moved_aside() {
    let dir = Dir::new();
    stored_series(&dir, config(5, 3));
    let good = std::fs::read_to_string(dir.file()).unwrap();
    let version = format!("\"version\":\"{}\"", env!("CARGO_PKG_VERSION"));
    let mut bad = vec![
        String::new(),
        "{".into(),
        good[..good.len() / 2].into(),
        good.replace("\"format\":1,", "\"format\":2,"),
        good.replace(&version, "\"version\":\"0.0.0\""),
    ];
    // A changed seed no longer matches the deal the series would give.
    bad.push(good.replacen("\"seed\":", "\"seed\":1", 1));
    for (i, text) in bad.iter().enumerate() {
        assert_ne!(text, &good, "case {i} changes nothing");
        std::fs::write(dir.file(), text).unwrap();
        let (_, stored) = SeriesStore::open(dir.file());
        assert!(matches!(stored, Stored::Unreadable), "case {i}: {stored:?}");
        assert!(!dir.file().exists(), "case {i} comes again");
    }
    // A directory in place of the file does not block either.
    std::fs::create_dir(dir.file()).unwrap();
    let (_, stored) = SeriesStore::open(dir.file());
    assert!(matches!(stored, Stored::Unreadable));
}
