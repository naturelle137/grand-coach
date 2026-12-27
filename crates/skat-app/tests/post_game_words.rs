// SPDX-License-Identifier: EUPL-1.2

//! The post-game review and the debrief after a move over 20 seeded games
//! (#812): each decision once, each listed item with a better choice and its
//! reason. With `GRAND_COACH_POST_GAME_TRACE` the views are written for the
//! wording check of the table (`godot/tests/post_game_trace.gd`).

use std::collections::{BTreeMap, HashSet};

use skat_app::coach_model::Note;
use skat_app::{
    Action, Budget, CoachLevel, CoachSettings, Command, Level, Opponents, Phase, SeriesLength,
    Session, SessionConfig,
};

const BUDGET: Budget = Budget {
    samples: 24,
    nodes_per_task: 50_000_000,
};

fn session(seed: u64) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        // Single games: a series judges by the standings (#886), worded by
        // the series interaction flow.
        series: SeriesLength::Free,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.set_coach_budget(BUDGET);
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: false,
        show_figures: false,
        focus: None,
    }))
    .unwrap();
    s
}

/// The queued reviews of the decisions played so far.
fn drain(s: &mut Session) {
    while let Some(job) = s.coach_review_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

/// A deliberately careless player, different from seed to seed.
fn choose(seed: u64, step: usize, phase: Phase, legal: &[Action]) -> Action {
    let pick = (seed as usize).wrapping_mul(7).wrapping_add(step * 3);
    let pass = legal.contains(&Action::Pass);
    match phase {
        // Every third game passes everything; the others bid high.
        Phase::Reizen if pass && (seed.is_multiple_of(3) || step > (seed % 5) as usize) => {
            Action::Pass
        }
        Phase::Reizen => legal
            .iter()
            .copied()
            .find(|a| *a != Action::Pass)
            .unwrap_or(legal[0]),
        Phase::SkatAufnahme if seed.is_multiple_of(4) => Action::Hand,
        Phase::SkatAufnahme => Action::TakeSkat,
        _ => legal[pick % legal.len()],
    }
}

type Kinds = BTreeMap<String, u32>;

/// Plays one game, checks its notes and review and keeps the views.
fn game(seed: u64, records: &mut Vec<serde_json::Value>, kinds: &mut Kinds) {
    let mut s = session(seed);
    for step in 0..80 {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        let action = choose(seed, step, view.phase, &view.legal_actions);
        s.execute(Command::Act(action)).unwrap();
        drain(&mut s);
        let view = s.view();
        if let Some(last) = &view.coach.last_move
            && matches!(last.note, Some(Note::SomewhatWeaker | Note::ClearlyWeaker))
            && view.coach.debriefing.is_none()
        {
            assert!(last.better.is_some_and(|b| b != last.action), "{last:?}");
            assert!(last.why.is_some(), "{last:?}");
            *kinds.entry("note".into()).or_default() += 1;
            records.push(serde_json::json!({ "view": view }));
        }
    }
    drain(&mut s);
    let view = s.view();
    let review = view.coach.post_game.clone().expect("complete review");
    let mut decisions = HashSet::new();
    for item in &review.items {
        assert!(
            decisions.insert(item.actions),
            "seed {seed}: listed twice: {review:?}"
        );
        let better = item.better.map(Action::Play);
        let discard = item.discard.as_ref().map(|d| Action::Discard(d.cards));
        let better = better.or(discard).or(item.alternative);
        assert!(
            better.is_some_and(|b| b != item.context.action),
            "seed {seed}: no better choice: {item:?}"
        );
        assert!(
            item.better.is_some()
                || item.discard.is_some()
                || item.advice.is_some()
                || item.facts.is_some(),
            "seed {seed}: no reason: {item:?}"
        );
        *kinds.entry(item.detector.clone()).or_default() += 1;
    }
    records.push(serde_json::json!({ "view": view }));
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn each_decision_once_with_a_better_choice_over_twenty_games() {
    // One thread per seed group: the games are independent and seeded.
    let results: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|worker| {
                scope.spawn(move || {
                    let (mut records, mut kinds) = (Vec::new(), Kinds::new());
                    for seed in (1..=20).filter(|s| s % 4 == worker) {
                        game(seed, &mut records, &mut kinds);
                    }
                    (records, kinds)
                })
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).collect()
    });
    let (mut records, mut kinds) = (Vec::new(), Kinds::new());
    for (r, k) in results {
        records.extend(r);
        for (name, count) in k {
            *kinds.entry(name).or_default() += count;
        }
    }
    println!("listed: {kinds:?}");
    assert!(kinds.len() > 3, "too few kinds of items: {kinds:?}");
    assert!(kinds.contains_key("note"), "no weaker move was noted");
    if let Some(path) = std::env::var_os("GRAND_COACH_POST_GAME_TRACE") {
        std::fs::write(path, serde_json::to_vec(&records).unwrap()).unwrap();
    }
}
