// SPDX-License-Identifier: EUPL-1.2

//! In the last game of a series the standing can change the bidding advice
//! (#778). Following that advice is no mistake in the move rating or in the
//! review; going against it is still reported as a series decision (#796).

use skat_analysis::hand_plan::evaluate_bidding;
use skat_analysis::{Budget, policy};
use skat_coach::Judgement;
use skat_coach::bidding::{advise, advise_in_series};
use skat_core::{Action, Phase};

use crate::{
    CoachLevel, CoachSettings, Command, Level, Opponents, PlayerId, SeriesContext,
    SeriesDecisionKind, SeriesLength, Session, SessionConfig,
};

/// Positions checked per side of the standing.
const CASES: usize = 4;

/// The last of two games at `totals`, at the learner's first bid.
fn last_game(seed: u64, totals: [i32; 3]) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(2),
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.seed_totals(totals);
    s.set_coach_budget(Budget {
        samples: 8,
        nodes_per_task: 50_000_000,
    });
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: true,
        show_figures: true,
        focus: None,
    }))
    .unwrap();
    s.run_opponents();
    s
}

fn drain(s: &mut Session) {
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

/// The advised action of the series and of the single game, where the
/// learner is bidding.
fn answers(s: &Session) -> Option<(Action, Action)> {
    let view = s.game.view(PlayerId::HUMAN.seat(s.dealer));
    if view.phase != Phase::Reizen || view.legal_actions.is_empty() {
        return None;
    }
    let standing = SeriesContext::from_session(s)?.standing(PlayerId::HUMAN)?;
    assert_eq!(standing.after, 0, "the last game");
    let plan = evaluate_bidding(&view, None).unwrap();
    let answer = |limit| policy::bid(limit, view.bid, &view.legal_actions);
    Some((
        answer(advise_in_series(&plan, Some(&standing))?.limit),
        answer(advise(&plan)?.limit),
    ))
}

/// Plays `action` with the move rated before (`cached`) or after it; returns
/// whether the review lists it as a series decision.
fn play(s: &mut Session, action: Action, cached: bool) -> bool {
    if cached {
        let job = s.coach_job().expect("rating of the decision");
        let result = job.run(None);
        let explanation = result.explanation().expect("rated");
        let rating = skat_coach::review(explanation, action).unwrap();
        assert_ne!(rating.chosen.judgement, Judgement::Weak, "{action:?}");
        s.finish_coach(result).unwrap();
    }
    let position = s.coach_position();
    s.execute(Command::Act(action)).unwrap();
    drain(s);
    let weak = s
        .coach
        .reviews()
        .iter()
        .any(|r| r.key.actions == position && r.review.chosen.judgement == Judgement::Weak);
    assert!(!weak, "{action:?} rated weak");
    let listed = s.coach.post_game().items;
    assert!(
        listed.iter().all(|i| i.context.phase != Phase::Reizen),
        "{action:?} listed: {listed:?}"
    );
    s.coach
        .series_decisions()
        .iter()
        .any(|d| d.kind == SeriesDecisionKind::Bid && d.actions == position as u32)
}

fn check(totals: [i32; 3]) {
    let (mut cases, mut reported) = (0, 0);
    for seed in 0..200 {
        let Some((series, single)) = answers(&last_game(seed, totals)) else {
            continue;
        };
        if series == single {
            continue;
        }
        for cached in [true, false] {
            let followed = play(&mut last_game(seed, totals), series, cached);
            assert!(!followed, "seed {seed}: the advice is reported");
        }
        reported += u32::from(play(&mut last_game(seed, totals), single, false));
        cases += 1;
        if cases == CASES && reported > 0 {
            break;
        }
    }
    assert!(
        cases >= CASES,
        "only {cases} positions differ at {totals:?}"
    );
    assert!(reported > 0, "no deviation reported at {totals:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn following_the_series_advice_behind_is_no_mistake() {
    check([100, 150, 150]);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn following_the_series_advice_ahead_is_no_mistake() {
    check([200, 100, 100]);
}
