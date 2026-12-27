// SPDX-License-Identifier: EUPL-1.2

use super::*;

fn game(n: u64, role: Option<MomentRole>, won: bool, points: i32) -> LoggedGame {
    LoggedGame {
        recording: n,
        date: 1_000 + n,
        series: 1,
        entered: false,
        role,
        contract: None,
        won: role.map(|_| won),
        points,
        review: None,
    }
}

fn reviewed(mut g: LoggedGame, mistakes: &[(&str, u32)]) -> LoggedGame {
    g.review = Some(LoggedReview {
        detector_version: DETECTOR_VERSION,
        judged: 10,
        mistakes: mistakes
            .iter()
            .map(|&(detector, cost_tenths)| LoggedMistake {
                detector: detector.to_owned(),
                role: Some(MomentRole::Defender),
                cost_tenths,
            })
            .collect(),
    });
    g
}

/// `count` games as declarer, the first `won` of them won, with `mistakes`
/// in the first `bad` of them.
fn block(log: &mut GameLog, count: u64, won: u64, points: i32, bad: u64, mistakes: &[(&str, u32)]) {
    let start = log.games().len() as u64;
    for i in 0..count {
        let g = game(start + i, Some(MomentRole::Declarer), i < won, points);
        let list: &[(&str, u32)] = if i < bad { mistakes } else { &[] };
        assert!(log.record(reviewed(g, list)));
    }
}

fn progress(log: &GameLog) -> Progress {
    Progress::of(log, &LearningHistory::new())
}

#[test]
fn no_game_and_unreviewed_games_say_so() {
    let mut log = GameLog::default();
    assert_eq!(progress(&log).headline, Headline::Empty);
    log.record(game(1, None, false, 0));
    let p = progress(&log);
    assert_eq!(p.headline, Headline::Unjudged);
    assert_eq!((p.now.games, p.now.declared, p.before), (1, 0, None));
    log.record(reviewed(game(2, None, false, 0), &[]));
    assert_eq!(progress(&log).headline, Headline::NoRepeat { games: 1 });
}

#[test]
fn the_headline_names_the_repeated_mistake_that_cost_the_most() {
    let mut log = GameLog::default();
    // Most frequent, but cheap; a costlier one twice; the costliest only once
    // and an unnamed one repeated: neither of the last two heads the page.
    block(&mut log, 5, 0, 0, 5, &[("feed-partner", 40)]);
    block(&mut log, 2, 0, 0, 2, &[("lead-into", 200)]);
    block(&mut log, 1, 0, 0, 1, &[("save-ace", 900)]);
    block(&mut log, 3, 0, 0, 3, &[(DETECTOR_GAP, 900)]);
    let Headline::Costliest {
        detector,
        role,
        count,
        games,
        drill,
    } = progress(&log).headline
    else {
        panic!("a headline");
    };
    // lead-into has no drill without stored positions: the next one with one.
    assert_eq!(
        (detector.as_str(), role, count, games),
        ("feed-partner", Some(MomentRole::Defender), 5, 11)
    );
    assert_eq!(drill, Some(Drill::Theme("schmieren".into())));
}

#[test]
fn pre_play_and_kontra_mistakes_start_their_theme() {
    for (detector, theme) in [
        ("discard-void", "discard"),
        ("bid-over-limit", "bid-limit"),
        ("bidding-gap", "bid-limit"),
        ("hand-missed", "hand-or-skat"),
        ("declaration-game", "null"),
        (DETECTOR_KONTRA, "kontra"),
    ] {
        let mut log = GameLog::default();
        block(&mut log, 2, 0, 0, 2, &[(detector, 10)]);
        let Headline::Costliest { drill, .. } = progress(&log).headline else {
            panic!("a headline for {detector}");
        };
        assert_eq!(drill, Some(Drill::PreTheme(theme.into())), "{detector}");
    }
}

#[test]
fn fewer_than_two_full_windows_are_not_compared() {
    let mut log = GameLog::default();
    block(&mut log, 39, 39, 30, 39, &[("cut", 10)]);
    let p = progress(&log);
    assert_eq!(p.now.games, 20);
    assert_eq!(
        (p.before, p.declarer_trend, p.points_trend),
        (None, None, None)
    );
    assert_eq!((p.themes[0].before, p.themes[0].trend), (None, None));
    block(&mut log, 1, 1, 30, 0, &[]);
    let p = progress(&log);
    assert_eq!(p.before.map(|b| b.games), Some(20));
    assert_eq!(p.declarer_trend, Some(Trend::Same));
}

#[test]
fn only_clear_differences_are_progress() {
    // Before: 5 of 20 won, -10 points, 8 mistakes. Now: 12 of 20, 15, 2.
    let mut log = GameLog::default();
    block(&mut log, 20, 5, -10, 8, &[("cut", 10)]);
    block(&mut log, 20, 12, 15, 2, &[("cut", 10)]);
    let p = progress(&log);
    assert_eq!(p.declarer_trend, Some(Trend::Better));
    assert_eq!(p.points_trend, Some(Trend::Better));
    assert_eq!(p.defender_trend, Some(Trend::Same));
    assert_eq!(p.themes[0].trend, Some(Trend::Better));
    assert_eq!((p.themes[0].now, p.themes[0].before), (2, Some(8)));

    // One game, a few points and two mistakes fewer are not.
    let mut log = GameLog::default();
    block(&mut log, 20, 10, 0, 5, &[("cut", 10)]);
    block(&mut log, 20, 11, 19, 3, &[("cut", 10)]);
    let p = progress(&log);
    assert_eq!(p.declarer_trend, Some(Trend::Same));
    assert_eq!(p.points_trend, Some(Trend::Same));
    assert_eq!(p.themes[0].trend, Some(Trend::Same));

    // And the other way round is worse, not better.
    let mut log = GameLog::default();
    block(&mut log, 20, 14, 30, 1, &[("cut", 10)]);
    block(&mut log, 20, 8, 10, 9, &[("cut", 10)]);
    let p = progress(&log);
    assert_eq!(p.declarer_trend, Some(Trend::Worse));
    assert_eq!(p.points_trend, Some(Trend::Worse));
    assert_eq!(p.themes[0].trend, Some(Trend::Worse));
}

#[test]
fn mistakes_of_another_detector_version_are_not_compared() {
    let mut log = GameLog::default();
    block(&mut log, 20, 10, 0, 20, &[("cut", 10)]);
    for g in &mut log.games {
        g.review.as_mut().unwrap().detector_version = DETECTOR_VERSION + 1;
    }
    let p = progress(&log);
    assert_eq!(p.headline, Headline::Unjudged);
    assert!(p.themes.is_empty());
    block(&mut log, 20, 10, 0, 2, &[("cut", 10)]);
    let p = progress(&log);
    assert_eq!((p.themes[0].before, p.themes[0].trend), (None, None));
    assert_eq!(p.declarer_trend, Some(Trend::Same));
}

#[test]
fn entered_games_have_their_own_line() {
    let mut log = GameLog::default();
    block(&mut log, 3, 3, 40, 0, &[]);
    let mut club = game(100, Some(MomentRole::Defender), true, 40);
    club.entered = true;
    log.record(club);
    let p = progress(&log);
    assert_eq!((p.now.games, p.now.defended), (3, 0));
    let club = p.club.unwrap();
    assert_eq!((club.games, club.defended, club.defended_won), (1, 1, 1));
}

#[test]
fn a_game_is_logged_once_and_keeps_its_review() {
    let mut log = GameLog::default();
    assert!(log.record(game(7, None, false, 0)));
    assert!(!log.record(game(7, None, false, 0)));
    let done = reviewed(game(7, None, false, 0), &[("cut", 10)]);
    assert!(log.record(done.clone()));
    assert!(!log.record(done.clone()));
    assert!(!log.record(game(7, None, false, 0)));
    assert_eq!(log.games(), [done]);
}

#[test]
fn the_file_is_versioned_bounded_and_deletable() {
    let dir = std::env::temp_dir().join(format!("gc-game-log-{}", std::process::id()));
    let path = dir.join("history.games.json");
    assert_eq!(
        GameLog::open_local(&path).err(),
        Some(LearningFileError::Missing)
    );
    let mut log = GameLog::default();
    for n in 0..=MAX_LOGGED_GAMES as u64 {
        log.record(reviewed(game(n, None, false, 0), &[("cut", 10)]));
    }
    assert_eq!(log.games().len(), MAX_LOGGED_GAMES);
    assert_eq!(log.games()[0].recording, 1);
    log.save_local(&path).unwrap();
    assert_eq!(GameLog::open_local(&path), Ok(log));
    std::fs::write(&path, br#"{"format":2,"games":[]}"#).unwrap();
    assert_eq!(
        GameLog::open_local(&path).err(),
        Some(LearningFileError::UnsupportedFormat)
    );
    std::fs::write(&path, b"{").unwrap();
    assert_eq!(
        GameLog::open_local(&path).err(),
        Some(LearningFileError::InvalidJson)
    );
    GameLog::delete_local(&path).unwrap();
    GameLog::delete_local(&path).unwrap();
    assert!(!path.exists());
    std::fs::remove_dir_all(dir).unwrap();
}
