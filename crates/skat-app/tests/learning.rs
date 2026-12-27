// SPDX-License-Identifier: EUPL-1.2

//! The local learning history (M8 foundation, D-70): actual retrieval
//! events of real sessions are recorded per attempt, persisted, reopened
//! and summarised; duplicates, retries and practice stay distinct; damaged
//! or unsupported files are reported and never overwritten.

use skat_app::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn config(seed: u64) -> SessionConfig {
    SessionConfig {
        seed,
        series: SeriesLength::Fixed(4),
        kontra_re: false,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    }
}

fn focused(assistance: AssistanceLevel) -> AssistSettings {
    AssistSettings {
        counting_aid: false,
        quiz: true,
        retrieval: true,
        assistance,
    }
}

/// How the test answers a question.
#[derive(Clone, Copy)]
enum Respond {
    /// Restore help, then answer exactly from it.
    HelpThenExact,
    /// Answer zero without help.
    Zero,
    /// Skip.
    Skip,
    /// Answer exactly from the visible aid (VisibleAid only).
    VisibleExact,
}

fn retrieval(events: &[AppEvent]) -> Vec<RetrievalEvent> {
    events
        .iter()
        .filter_map(|e| match e {
            AppEvent::Retrieval(r) => Some(*r),
            _ => None,
        })
        .collect()
}

/// Plays the current game to its end with the first legal action,
/// answering every question with `respond`; returns all retrieval events.
fn play_game(s: &mut Session, respond: Respond) -> Vec<RetrievalEvent> {
    let mut out = Vec::new();
    loop {
        out.extend(retrieval(&s.run_opponents()));
        let view = s.view();
        if view.assist.quiz.question.is_some() {
            let events = match respond {
                Respond::HelpThenExact => {
                    out.extend(retrieval(&s.execute(Command::RestoreQuizHelp).unwrap()));
                    let exact = s.view().assist.quiz.help.unwrap().expected();
                    s.execute(Command::AnswerQuiz(exact)).unwrap()
                }
                Respond::Zero => s.execute(Command::AnswerQuiz(0)).unwrap(),
                Respond::Skip => s.execute(Command::SkipQuiz).unwrap(),
                Respond::VisibleExact => {
                    let exact = view.assist.quiz.help.unwrap().expected();
                    s.execute(Command::AnswerQuiz(exact)).unwrap()
                }
            };
            out.extend(retrieval(&events));
            continue;
        }
        let Some(&action) = view.legal_actions.first() else {
            return out;
        };
        out.extend(retrieval(&s.execute(Command::Act(action)).unwrap()));
    }
}

/// A live series with focused retrieval, played until one game produced
/// questions; returns the session, that game's events and its recording.
fn series_with_questions(
    respond: Respond,
    assistance: AssistanceLevel,
) -> (Session, Vec<RetrievalEvent>, GameRecording) {
    for seed in 1..40 {
        let mut s = Session::new(config(seed));
        s.execute(Command::SetAssist(focused(assistance))).unwrap();
        let events = play_game(&mut s, respond);
        if events
            .iter()
            .filter(|e| e.action == RetrievalAction::Opportunity)
            .count()
            >= 2
        {
            let recording = s.completed_recordings_privileged()[0].clone();
            return (s, events, recording);
        }
    }
    panic!("no seed with two questions in game 1");
}

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "skat-learning-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&p).unwrap();
    p
}

fn opportunities(events: &[RetrievalEvent]) -> u32 {
    events
        .iter()
        .filter(|e| e.action == RetrievalAction::Opportunity)
        .count() as u32
}

#[test]
fn actual_session_events_persist_across_restart_and_are_summarised() {
    let (_, events, _) = series_with_questions(Respond::Zero, AssistanceLevel::AnswerBeforeReveal);
    let n = opportunities(&events);
    let mut history = LearningHistory::new();
    let attempt = history.begin_attempt(AttemptKind::Series).unwrap();
    let recorded = history.record(attempt, &events).unwrap();
    assert_eq!(recorded.added, events.len());
    let dir = temp_dir();
    let path = dir.join("grand-coach").join("learning-history.json");
    history.save_local(&path).unwrap();
    // "Restart": a fresh history read from the file only.
    let reopened = LearningHistory::open_local(&path).unwrap();
    assert_eq!(reopened, history);
    let summary = reopened.summary();
    assert_eq!(summary.attempts, 1);
    assert_eq!(summary.totals.opportunities, n);
    assert_eq!(summary.totals.answers, n);
    assert_eq!(summary.totals.unaided_answers, n);
    assert_eq!(summary.totals.help + summary.totals.skips, 0);
    assert_eq!(summary.observations, Observations::Limited);
    assert!(
        summary
            .rows
            .iter()
            .all(|r| r.context == LearningContext::Series
                && matches!(
                    r.topic,
                    LearningTopic::TrumpfOutside | LearningTopic::ProvenVoids
                ))
    );
    // The file holds events and attempt identities, not cards or deals.
    let text = fs::read_to_string(&path).unwrap();
    for word in ["deal", "hand", "skat", "cards", "seed", "actions"] {
        assert!(!text.to_lowercase().contains(word), "{word} in {text}");
    }
    assert!(!dir.join("grand-coach/learning-history.json.tmp").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replaying_or_reloading_the_same_events_never_counts_twice() {
    let (_, events, _) = series_with_questions(Respond::Skip, AssistanceLevel::RevealOnRequest);
    let mut history = LearningHistory::new();
    let attempt = history.begin_attempt(AttemptKind::Series).unwrap();
    history.record(attempt, &events).unwrap();
    let once = history.summary();
    // The same batch again, and a batch with internal repeats.
    let again = history.record(attempt, &events).unwrap();
    assert_eq!(again.added, 0);
    assert_eq!(again.duplicates, events.len());
    let doubled: Vec<_> = events.iter().chain(&events).copied().collect();
    assert_eq!(history.record(attempt, &doubled).unwrap().added, 0);
    // After a reload.
    let dir = temp_dir();
    let path = dir.join("learning-history.json");
    history.save_local(&path).unwrap();
    let mut reloaded = LearningHistory::open_local(&path).unwrap();
    assert_eq!(reloaded.record(attempt, &events).unwrap().added, 0);
    assert_eq!(reloaded.summary(), once);
    assert_eq!(once.totals.skips, opportunities(&events));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn series_practice_and_intentional_retry_stay_distinct() {
    let (live, events, recording) =
        series_with_questions(Respond::Zero, AssistanceLevel::AnswerBeforeReveal);
    let mut history = LearningHistory::new();
    let series = history.begin_attempt(AttemptKind::Series).unwrap();
    history.record(series, &events).unwrap();
    // Two practice attempts of the same deal, played identically: their
    // question IDs coincide (same practice stream), their attempts do not.
    let mut practice_events = Vec::new();
    for attempt in 1..=2 {
        let mut practice = live.start_practice(&recording).unwrap();
        let e = play_game(&mut practice, Respond::Zero);
        assert!(opportunities(&e) > 0);
        let id = history
            .begin_attempt(AttemptKind::Practice { attempt })
            .unwrap();
        assert_eq!(history.record(id, &e).unwrap().added, e.len());
        practice_events.push(e);
    }
    assert_eq!(
        practice_events[0].iter().map(|e| e.id).collect::<Vec<_>>(),
        practice_events[1].iter().map(|e| e.id).collect::<Vec<_>>()
    );
    // Practice IDs never collide with the live series' IDs.
    assert!(
        practice_events[0]
            .iter()
            .all(|p| events.iter().all(|e| e.id != p.id))
    );
    let summary = history.summary();
    assert_eq!(summary.attempts, 3);
    let total = |context| {
        summary
            .rows
            .iter()
            .filter(|r| r.context == context)
            .map(|r| r.counts.opportunities)
            .sum::<u32>()
    };
    assert_eq!(total(LearningContext::Series), opportunities(&events));
    assert_eq!(
        total(LearningContext::Practice),
        opportunities(&practice_events[0])
    );
    assert_eq!(
        total(LearningContext::PracticeRetry),
        opportunities(&practice_events[1])
    );
    let ids: Vec<_> = history.attempts().iter().map(|a| a.id).collect();
    assert_eq!(ids, [AttemptId(1), AttemptId(2), AttemptId(3)]);
}

#[test]
fn help_and_visible_aid_are_never_counted_as_unaided() {
    let mut history = LearningHistory::new();
    for (respond, level) in [
        (Respond::HelpThenExact, AssistanceLevel::RevealOnRequest),
        (Respond::VisibleExact, AssistanceLevel::VisibleAid),
        (Respond::Zero, AssistanceLevel::AnswerBeforeReveal),
    ] {
        let (_, events, _) = series_with_questions(respond, level);
        let attempt = history.begin_attempt(AttemptKind::Series).unwrap();
        history.record(attempt, &events).unwrap();
    }
    let t = history.summary().totals;
    assert_eq!(t.answers, t.opportunities);
    // Explicit help only for RevealOnRequest; VisibleAid starts assisted.
    assert!(t.help > 0 && t.help < t.answers);
    // Only the unassisted series' answers are unaided.
    assert!(t.unaided_answers > 0 && t.unaided_answers < t.answers);
    assert!(t.correct >= t.answers - t.unaided_answers);
    for e in history.events() {
        if let RetrievalAction::Answer { .. } = e.event.action {
            assert_eq!(
                e.event.assisted,
                e.event.assistance != AssistanceLevel::AnswerBeforeReveal
            );
        }
    }
}

#[test]
fn empty_history_states_no_observations_and_reset_is_persisted() {
    let empty = LearningHistory::new().summary();
    assert_eq!(empty.observations, Observations::None);
    assert!(empty.rows.is_empty() && empty.attempts == 0 && !empty.full);

    let (_, events, _) = series_with_questions(Respond::Zero, AssistanceLevel::VisibleAid);
    let mut history = LearningHistory::new();
    let first = history.begin_attempt(AttemptKind::Series).unwrap();
    history.record(first, &events).unwrap();
    let dir = temp_dir();
    let path = dir.join("learning-history.json");
    history.save_local(&path).unwrap();
    history.reset();
    history.save_local(&path).unwrap();
    let mut reopened = LearningHistory::open_local(&path).unwrap();
    assert!(reopened.is_empty());
    assert_eq!(reopened.summary().observations, Observations::None);
    // Identities issued before the reset are never issued again.
    assert_eq!(
        reopened.record(first, &events),
        Err(LearningError::UnknownAttempt)
    );
    assert_eq!(
        reopened.begin_attempt(AttemptKind::Series),
        Ok(AttemptId(2))
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn damaged_unsupported_and_oversized_files_are_reported_and_kept() {
    let (_, events, _) = series_with_questions(Respond::Zero, AssistanceLevel::VisibleAid);
    let mut history = LearningHistory::new();
    let a = history.begin_attempt(AttemptKind::Series).unwrap();
    history.record(a, &events).unwrap();
    let good: serde_json::Value = serde_json::to_value(&history).unwrap();
    let edit = |f: &dyn Fn(&mut serde_json::Value)| {
        let mut v = good.clone();
        f(&mut v);
        serde_json::to_vec(&v).unwrap()
    };
    let cases: Vec<(Vec<u8>, LearningFileError)> = vec![
        (b"{ not json".to_vec(), LearningFileError::InvalidJson),
        (b"[]".to_vec(), LearningFileError::InvalidJson),
        (
            edit(&|v| {
                v.as_object_mut().unwrap().remove("format");
            }),
            LearningFileError::InvalidJson,
        ),
        (
            edit(&|v| v["format"] = (skat_app::LEARNING_FORMAT + 1).into()),
            LearningFileError::UnsupportedFormat,
        ),
        (
            // Format 2 never held provenance: not silently accepted.
            edit(&|v| v["format"] = 2.into()),
            LearningFileError::Invalid(LearningError::InvalidProvenance),
        ),
        (
            edit(&|v| v["format"] = 0.into()),
            LearningFileError::UnsupportedFormat,
        ),
        (
            edit(&|v| v["events"] = "x".into()),
            LearningFileError::InvalidJson,
        ),
        (
            edit(&|v| v["next_attempt"] = 1.into()),
            LearningFileError::Invalid(LearningError::InvalidAttempt),
        ),
        (
            edit(&|v| v["attempts"][0]["id"] = 0.into()),
            LearningFileError::Invalid(LearningError::InvalidAttempt),
        ),
        (
            edit(&|v| {
                let a = v["attempts"][0].clone();
                v["attempts"].as_array_mut().unwrap().push(a);
            }),
            LearningFileError::Invalid(LearningError::InvalidAttempt),
        ),
        (
            edit(&|v| v["events"][0]["attempt"] = 7.into()),
            LearningFileError::Invalid(LearningError::UnknownAttempt),
        ),
        (
            edit(&|v| {
                let e = v["events"][0].clone();
                v["events"].as_array_mut().unwrap().push(e);
            }),
            LearningFileError::Invalid(LearningError::DuplicateEvent),
        ),
        (
            edit(&|v| {
                let e = v["events"][0].clone();
                v["events"] = vec![e; MAX_LEARNING_EVENTS + 1].into();
            }),
            LearningFileError::TooLarge,
        ),
        (
            vec![b' '; MAX_LEARNING_BYTES + 1],
            LearningFileError::TooLarge,
        ),
    ];
    let dir = temp_dir();
    for (n, (bytes, error)) in cases.into_iter().enumerate() {
        let path = dir.join(format!("case-{n}.json"));
        fs::write(&path, &bytes).unwrap();
        assert_eq!(LearningHistory::open_local(&path), Err(error), "case {n}");
        // Reading never changes the file.
        assert_eq!(fs::read(&path).unwrap(), bytes);
        // The recovery path keeps the content under a new name.
        let aside = LearningHistory::set_aside(&path).unwrap();
        assert!(!path.exists());
        assert_eq!(fs::read(&aside).unwrap(), bytes);
        assert_eq!(
            aside.file_name().unwrap().to_string_lossy(),
            format!("case-{n}.damaged-1.json")
        );
    }
    // A second damaged file never replaces the first set-aside one.
    let path = dir.join("learning-history.json");
    for content in ["first", "second"] {
        fs::write(&path, content).unwrap();
        LearningHistory::set_aside(&path).unwrap();
    }
    assert_eq!(
        fs::read_to_string(dir.join("learning-history.damaged-1.json")).unwrap(),
        "first"
    );
    assert_eq!(
        fs::read_to_string(dir.join("learning-history.damaged-2.json")).unwrap(),
        "second"
    );
    assert_eq!(
        LearningHistory::open_local(&path),
        Err(LearningFileError::Missing)
    );
    assert_eq!(
        LearningHistory::open_local(&dir),
        Err(LearningFileError::Io)
    );
    // Saving refuses to replace a directory.
    let sub = dir.join("sub");
    fs::create_dir(&sub).unwrap();
    assert_eq!(history.save_local(&sub), Err(LearningFileError::Io));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn session_events_carry_their_immutable_lesson_and_expected_only_with_the_answer() {
    // Focused retrieval and the full quiz name their own lesson family.
    for (retrieval, family) in [
        (true, LessonFamily::FocusedRetrieval),
        (false, LessonFamily::CountingQuiz),
    ] {
        let mut found = false;
        for seed in 1..40 {
            let mut s = Session::new(config(seed));
            s.execute(Command::SetAssist(AssistSettings {
                retrieval,
                ..focused(AssistanceLevel::RevealOnRequest)
            }))
            .unwrap();
            let events = play_game(&mut s, Respond::HelpThenExact);
            if events.is_empty() {
                continue;
            }
            found = true;
            for e in &events {
                assert_eq!(e.lesson, Some(family.current()), "{e:?}");
                let json = serde_json::to_string(e).unwrap();
                match e.action {
                    // The exact count is recorded with the answer only.
                    RetrievalAction::Answer {
                        given,
                        correct,
                        expected,
                    } => assert_eq!((expected, correct), (Some(given), true)),
                    _ => assert!(!json.contains("expected"), "{json}"),
                }
            }
            break;
        }
        assert!(found, "no questions for retrieval={retrieval}");
    }

    // Switching the question set while a question is pending keeps the
    // lesson it was asked under; the scored count is the frozen one.
    for seed in 1..40 {
        let mut s = Session::new(config(seed));
        s.execute(Command::SetAssist(focused(
            AssistanceLevel::AnswerBeforeReveal,
        )))
        .unwrap();
        let mut events = Vec::new();
        while s.view().assist.quiz.question.is_none() {
            events.extend(retrieval(&s.run_opponents()));
            let view = s.view();
            if view.assist.quiz.question.is_some() {
                break;
            }
            let Some(&action) = view.legal_actions.first() else {
                break;
            };
            events.extend(retrieval(&s.execute(Command::Act(action)).unwrap()));
        }
        if s.view().assist.quiz.question.is_none() {
            continue;
        }
        events.extend(retrieval(
            &s.execute(Command::SetAssist(AssistSettings {
                retrieval: false,
                ..focused(AssistanceLevel::AnswerBeforeReveal)
            }))
            .unwrap(),
        ));
        events.extend(retrieval(&s.execute(Command::AnswerQuiz(9)).unwrap()));
        let exact = s.view().assist.quiz.feedback.unwrap().derivation.expected();
        let last = events.last().unwrap();
        assert_eq!(
            last.action,
            RetrievalAction::Answer {
                given: 9,
                correct: exact == 9,
                expected: Some(exact)
            }
        );
        assert!(
            events
                .iter()
                .all(|e| e.lesson == Some(LessonFamily::FocusedRetrieval.current()))
        );
        let mut history = LearningHistory::new();
        let a = history.begin_attempt(AttemptKind::Series).unwrap();
        history.record(a, &events).unwrap();
        return;
    }
    panic!("no pending question");
}

#[test]
fn training_events_carry_the_training_lesson_and_fixture_version() {
    let mut s = TrainingSession::new(TrainingTopic::TrumpfOutside, AssistanceLevel::VisibleAid);
    s.execute(TrainingCommand::Answer(0)).unwrap();
    let events = s.take_events();
    assert_eq!(events.len(), 2);
    for e in &events {
        assert_eq!(e.lesson, Some(LessonFamily::CountingTraining.current()));
        assert_eq!(
            e.id,
            OpportunityId::Training(TrainingFixture::TrumpfDeclarerFarbspiel.task())
        );
    }
    // The fixture's exact count is 2 (frozen in tests/training.rs).
    assert_eq!(
        events[1].action,
        RetrievalAction::Answer {
            given: 0,
            correct: false,
            expected: Some(2)
        }
    );
}

/// Plays the running game to its end with the first legal action (the human
/// passes in the bidding unless `play` holds it) and finishes every review.
fn finish_reviewed(s: &mut Session, play: bool) {
    loop {
        s.run_opponents();
        let view = s.view();
        let Some(&first) = view.legal_actions.first() else {
            break;
        };
        let action = if !play && view.legal_actions.contains(&Action::Pass) {
            Action::Pass
        } else {
            first
        };
        s.execute(Command::Act(action)).unwrap();
    }
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

fn reviewing(seed: u64, config: SessionConfig) -> Session {
    let mut s = Session::new(SessionConfig { seed, ..config });
    s.set_coach_budget(Budget {
        samples: 2,
        nodes_per_task: 200_000,
    });
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: false,
        show_figures: true,
        focus: None,
    }))
    .unwrap();
    s
}

#[test]
fn every_finished_game_is_logged_with_its_review() {
    let mut s = reviewing(7, config(7));
    assert_eq!(s.logged_game(5), None, "a running game is not logged");
    let mut log = GameLog::default();
    for n in 0..2 {
        finish_reviewed(&mut s, false);
        let game = s.logged_game(100 + n).expect("finished game");
        let record = s.sheet().records[n as usize];
        assert_eq!(game.date, 100 + n);
        assert_eq!(game.series, 7);
        assert!(!game.entered);
        assert_eq!(game.points, record.points[0]);
        assert_eq!(game.contract, record.contract);
        assert_eq!(
            game.role,
            record.declarer.map(|d| if d == PlayerId::HUMAN {
                MomentRole::Declarer
            } else {
                MomentRole::Defender
            })
        );
        let review = game.review.as_ref().expect("complete review");
        assert_eq!(review.detector_version, DETECTOR_VERSION);
        // A game without a clear mistake counts too.
        assert!(log.record(game.clone()));
        assert!(!log.record(game));
        s.execute(Command::NextGame).unwrap();
    }
    assert_eq!(log.games().len(), 2);
}

/// Deal 5: the learner drücks ♠A ♦10 and voids Karo; the recommendation
/// voids the same suit, so the log must not say that no suit was cleared.
#[test]
fn a_discard_mistake_names_only_what_the_learner_missed() {
    use skat_core::{Card, CardSet, Rank, Suit};
    let mut s = reviewing(5, config(5));
    let mut discarded = false;
    loop {
        s.run_opponents();
        let view = s.view();
        let legal = &view.legal_actions;
        let Some(&first) = legal.first() else {
            break;
        };
        let chosen: CardSet = [
            Card::new(Suit::Pik, Rank::Ass),
            Card::new(Suit::Karo, Rank::Zehn),
        ]
        .into_iter()
        .collect();
        let action = if legal.contains(&Action::Discard(chosen)) {
            discarded = true;
            Action::Discard(chosen)
        } else {
            legal
                .iter()
                .copied()
                .find(|a| matches!(a, Action::Bid(_) | Action::Hold | Action::TakeSkat))
                .unwrap_or(first)
        };
        s.execute(Command::Act(action)).unwrap();
    }
    assert!(discarded, "deal 5 no longer lets the learner drück ♠A ♦10");
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
    let review = s.logged_game(1).unwrap().review.unwrap();
    let discards: Vec<_> = review
        .mistakes
        .iter()
        .map(|m| m.detector.as_str())
        .filter(|d| d.starts_with("discard-"))
        .collect();
    assert_eq!(discards.len(), 1, "{:?}", review.mistakes);
    assert_ne!(discards[0], "discard-void");
}

#[test]
fn without_the_coach_a_game_counts_without_a_review() {
    let mut s = reviewing(7, config(7));
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::Off,
        warnings: false,
        show_figures: true,
        focus: None,
    }))
    .unwrap();
    finish_reviewed(&mut s, false);
    assert_eq!(s.logged_game(1).expect("finished game").review, None);
}

#[test]
fn practice_god_mode_and_open_display_are_not_logged() {
    let mut live = reviewing(7, config(7));
    finish_reviewed(&mut live, false);
    let recording = live.export_current_recording_privileged().unwrap();
    let mut practice = live.start_practice(&recording).unwrap();
    finish_reviewed(&mut practice, false);
    assert!(practice.finished_practice_privileged().is_some());
    assert_eq!(practice.logged_game(1), None);

    for hidden in [
        SessionConfig {
            opponents: Opponents::GodMode,
            ..config(7)
        },
        SessionConfig {
            display: TableDisplay::Open,
            ..config(7)
        },
    ] {
        let mut s = reviewing(7, hidden);
        finish_reviewed(&mut s, false);
        assert!(s.sheet().records.len() == 1);
        assert_eq!(s.logged_game(1), None, "{hidden:?}");
    }
}

/// A history written by version 1.2.0 (theme and Kontra drill answers and a
/// post-game moment) opens with everything in it; the game log is a separate
/// file and the history's format does not change.
#[test]
fn a_1_2_0_history_opens_unchanged() {
    let bytes = include_str!("fixtures/learning-history-v1.2.0.json");
    let history = LearningHistory::read_local(bytes.as_bytes()).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(bytes).unwrap(),
        serde_json::to_value(&history).unwrap()
    );
    let moment = &history.post_game_records()[0].moments[0];
    assert_eq!(moment.detector, "feed-partner");
    assert!(history.theme_recent().iter().any(|r| r.answered > 0));
}
