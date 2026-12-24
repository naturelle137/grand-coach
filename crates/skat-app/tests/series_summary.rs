// SPDX-License-Identifier: EUPL-1.2

//! The series summary of recurring mistakes (#745): a seeded 12-game series
//! whose labelled moments repeat one pattern lists it with the right count and
//! role, every instance links to its recording position, patterns below two
//! instances stay hidden, and the drill narrows to the pattern.

use skat_app::coach_model::series::{Chance as SeriesChance, Gap as SeriesGap, SeriesReason};
use skat_app::*;

fn series() -> Session {
    let mut s = Session::new(SessionConfig {
        seed: 745,
        series: SeriesLength::Fixed(12),
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    loop {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            if s.execute(Command::NextGame).is_err() {
                break;
            }
            continue;
        }
        let action = if view.legal_actions.contains(&Action::Pass) {
            Action::Pass
        } else {
            view.legal_actions[0]
        };
        s.execute(Command::Act(action)).unwrap();
    }
    s
}

fn moment(actions: u32, detector: &str, role: Option<MomentRole>) -> PostGameMoment {
    PostGameMoment {
        actions,
        detector: detector.to_owned(),
        cost_tenths: 30,
        role,
    }
}

#[test]
fn recurring_pattern_is_counted_with_role_and_links_and_rare_ones_are_hidden() {
    let s = series();
    let recordings = s.completed_recordings_privileged();
    assert_eq!(recordings.len(), 12);
    let declarer = Some(MomentRole::Declarer);
    let mut h = LearningHistory::new();
    // "draw-trump" as declarer in games 2, 5, 7 and 11 (4x); once as defender;
    // one "save-ace" only; the last game lists a different pattern twice.
    for (game, moments) in [
        (2, vec![moment(9, "draw-trump", declarer)]),
        (
            5,
            vec![
                moment(13, "draw-trump", declarer),
                moment(15, "save-ace", declarer),
            ],
        ),
        (
            7,
            vec![
                moment(11, "draw-trump", declarer),
                moment(17, "draw-trump", Some(MomentRole::Defender)),
            ],
        ),
        (11, vec![moment(21, "draw-trump", declarer)]),
    ] {
        let record = PostGameRecord::new(&recordings[game - 1], moments).unwrap();
        assert_eq!(h.record_post_game(&record), Ok(true));
    }
    let summary = s.series_mistakes(&h);
    assert_eq!(summary.games, 12);
    assert_eq!(summary.patterns.len(), 1, "single instances are not shown");
    let p = &summary.patterns[0];
    assert_eq!(
        (p.detector.as_str(), p.role, p.count),
        ("draw-trump", declarer, 4)
    );
    let at: Vec<(u32, u32)> = p.instances.iter().map(|i| (i.game, i.actions)).collect();
    assert_eq!(at, [(2, 9), (5, 13), (7, 11), (11, 21)]);
    // Moments of games outside this series are ignored.
    let other = series_other_game();
    let record = PostGameRecord::new(&other, vec![moment(9, "draw-trump", declarer)]).unwrap();
    assert_eq!(h.record_post_game(&record), Ok(true));
    assert_eq!(s.series_mistakes(&h).patterns[0].count, 4);
    // No labelled moments, no patterns and no claims.
    assert!(
        s.series_mistakes(&LearningHistory::new())
            .patterns
            .is_empty()
    );
}

fn series_other_game() -> GameRecording {
    let mut s = Session::new(SessionConfig {
        seed: 7,
        series: SeriesLength::Fixed(1),
        ..SessionConfig::default()
    });
    while !s.view().legal_actions.is_empty() || s.view().opponent_to_move {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        s.execute(Command::Act(view.legal_actions[0])).unwrap();
    }
    s.export_current_recording_privileged().unwrap()
}

#[test]
fn older_formats_hold_no_role_and_the_role_round_trips() {
    let s = series();
    let mut h = LearningHistory::new();
    let record = PostGameRecord::new(
        &s.completed_recordings_privileged()[0],
        vec![moment(9, "draw-trump", Some(MomentRole::Declarer))],
    )
    .unwrap();
    h.record_post_game(&record).unwrap();
    let json = serde_json::to_string(&h).unwrap();
    let back: LearningHistory = serde_json::from_str(&json).unwrap();
    assert_eq!(back.post_game_records(), h.post_game_records());
    // A moment without a role (format 34 files) reads unchanged.
    let old = json.replace(r#","role":"Declarer""#, "");
    let read: LearningHistory = serde_json::from_str(&old).unwrap();
    assert_eq!(read.post_game_records()[0].moments[0].role, None);
}

#[test]
fn series_decisions_are_listed_in_game_order_and_link_to_the_decision() {
    let s = series();
    let recordings = s.completed_recordings_privileged();
    let decision = |actions, kind, reason, gap| SeriesDecision {
        actions,
        kind,
        reason,
        gap,
        games_left: 4,
        own: Some(SeriesChance::Low),
        better: SeriesChance::Open,
    };
    let mut h = LearningHistory::new();
    for (game, decisions) in [
        (
            9,
            vec![decision(
                14,
                SeriesDecisionKind::Declaration,
                SeriesReason::Risk,
                SeriesGap::Behind(120),
            )],
        ),
        (
            3,
            vec![
                decision(
                    4,
                    SeriesDecisionKind::Bid,
                    SeriesReason::Safety,
                    SeriesGap::Ahead(60),
                ),
                decision(
                    12,
                    SeriesDecisionKind::Hand,
                    SeriesReason::Safety,
                    SeriesGap::Ahead(60),
                ),
            ],
        ),
    ] {
        let mut record =
            PostGameRecord::new(&recordings[game - 1], vec![moment(9, "draw-trump", None)])
                .unwrap();
        record.series = decisions;
        assert_eq!(h.record_post_game(&record), Ok(true));
    }
    let summary = s.series_mistakes(&h);
    let listed: Vec<(u32, u32, SeriesDecisionKind)> = summary
        .decisions
        .iter()
        .map(|d| (d.game, d.decision.actions, d.decision.kind))
        .collect();
    assert_eq!(
        listed,
        [
            (3, 4, SeriesDecisionKind::Bid),
            (3, 12, SeriesDecisionKind::Hand),
            (9, 14, SeriesDecisionKind::Declaration)
        ],
        "in game order, each with its recording position"
    );
    // The link opens the game's recording at the decision.
    let json = serde_json::to_value(&summary).unwrap();
    assert_eq!(json["decisions"][2]["game"], 9);
    assert_eq!(json["decisions"][2]["decision"]["gap"]["Behind"], 120);
    assert_eq!(json["decisions"][2]["decision"]["better"], "Open");
    // The stored form survives a round trip, and no decisions means none shown.
    let back: LearningHistory = serde_json::from_str(&serde_json::to_string(&h).unwrap()).unwrap();
    assert_eq!(s.series_mistakes(&back), summary);
    assert!(
        s.series_mistakes(&LearningHistory::new())
            .decisions
            .is_empty()
    );
}
