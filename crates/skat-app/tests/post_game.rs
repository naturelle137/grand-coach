// SPDX-License-Identifier: EUPL-1.2

//! The post-game review (#735): seeded games with scripted weak card plays
//! list exactly the injected clear mistakes, costliest first, each with the
//! recording position it links to and a labelled learning-history moment; a
//! game of the model's own choices lists none.

use skat_app::coach_model::{Judgement, Status};
use skat_app::{
    Action, Budget, CoachLevel, CoachSettings, Command, Debriefing, LearningHistory, Level,
    Opponents, Phase, ReplayCoach, SeriesLength, Session, SessionConfig,
};

const LATE: Budget = Budget {
    samples: 8,
    nodes_per_task: 50_000_000,
};

fn session(seed: u64) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(1),
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.set_coach_budget(LATE);
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: false,
        show_figures: true,
        focus: None,
    }))
    .unwrap();
    s
}

/// Plays one game. With `inject`, a card decision with a clearly weak option
/// takes it (and is returned with its gap); otherwise the model's best card.
fn play(s: &mut Session, inject: bool) -> Vec<(usize, f64)> {
    let mut injected = Vec::new();
    loop {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        let mut action =
            if view.phase == Phase::Reizen && view.legal_actions.contains(&Action::Pass) {
                Action::Pass
            } else {
                view.legal_actions[0]
            };
        if view.phase == Phase::Spiel && view.legal_actions.len() > 1 {
            let recorded = s
                .export_current_recording_privileged()
                .unwrap()
                .actions
                .len();
            let job = s.coach_job().expect("analysis due");
            let result = job.run(None);
            let e = result.explanation().cloned().unwrap();
            s.finish_coach(result).unwrap();
            if e.status == Status::Complete {
                action = e.best().map_or(action, |o| o.action);
                if inject
                    && let Some(weak) = e
                        .options
                        .iter()
                        .filter(|o| o.judgement == Judgement::Weak)
                        .max_by(|a, b| a.gap.total_cmp(&b.gap))
                {
                    injected.push((recorded, weak.gap));
                    action = weak.action;
                }
            }
        }
        s.execute(Command::Act(action)).unwrap();
    }
    while let Some(job) = s.coach_job() {
        s.finish_coach(job.run(None)).unwrap();
    }
    injected
}

#[test]
fn injected_mistakes_are_listed_costliest_first_with_links() {
    for seed in 0..40 {
        let mut s = session(seed);
        let injected = play(&mut s, true);
        if injected.len() < 2 {
            continue;
        }
        let review = s.view().coach.post_game.expect("complete review");
        assert!(matches!(
            s.view().coach.debriefing,
            Some(Debriefing::Ready(_))
        ));
        assert!(review.items.len() <= 3);
        assert_eq!(review.items.len(), (review.clear as usize).min(3));
        assert!(review.clear as usize <= injected.len());
        let recording = s.export_current_recording_privileged().unwrap();
        let replay = ReplayCoach::open(&recording, LATE).unwrap();
        let costs: Vec<f64> = review.items.iter().map(|i| i.cost).collect();
        assert!(costs.windows(2).all(|w| w[0] >= w[1]), "{costs:?}");
        for item in &review.items {
            let (_, gap) = injected
                .iter()
                .find(|(actions, _)| *actions == item.actions)
                .expect("only injected decisions are listed");
            assert!((item.cost - gap).abs() < 1e-9, "cost is the sampled gap");
            assert!(item.cost >= skat_app::coach_model::WEAK_POINTS);
            // The link opens the recording at that own decision.
            assert!(replay.decisions().iter().any(|d| d.prefix == item.actions));
            assert_eq!(recording.actions[item.actions], item.context.action);
            assert!(!item.detector.is_empty());
        }
        // The same ordering as the injected costs, among those found clear.
        let mut expected: Vec<f64> = review.items.iter().map(|i| i.cost).collect();
        expected.sort_by(|a, b| b.total_cmp(a));
        assert_eq!(costs, expected);
        if review.items.is_empty() {
            continue;
        }
        let record = s.post_game_record().expect("labelled moments");
        assert_eq!(record.moments.len(), review.items.len());
        assert_eq!(record.moments[0].detector, review.items[0].detector);
        let mut history = LearningHistory::new();
        assert_eq!(history.record_post_game(&record), Ok(true));
        assert_eq!(history.record_post_game(&record), Ok(false), "idempotent");
        assert_eq!(history.post_game_records().len(), 1);
        return;
    }
    panic!("no seed with two injected clear mistakes that the review lists");
}

#[test]
fn a_clean_game_lists_nothing() {
    let mut s = session(3);
    assert!(play(&mut s, false).is_empty());
    let review = s.view().coach.post_game.expect("complete review");
    assert!(review.items.is_empty());
    assert_eq!(review.clear, 0);
    assert!(review.analysed > 0, "card decisions were compared");
    assert_eq!(s.post_game_record(), None);
}
