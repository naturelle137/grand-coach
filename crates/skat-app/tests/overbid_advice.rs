// SPDX-License-Identifier: EUPL-1.2

//! An overbid declarer hears it first (#889): the discard and declaration
//! advice carry the shortfall of the named game, and the review of the lost
//! game names the bidding step, also when the hand justified it.

use skat_analysis::declaration_plan::Needs;
use skat_app::{
    Action, Advice, BiddingAdviceView, Budget, CoachLevel, CoachSettings, Command, GameType, Level,
    Opponents, Phase, ReplayCoach, SeriesLength, Session, SessionConfig,
};

const BUDGET: Budget = Budget {
    samples: 2,
    nodes_per_task: 2_000_000,
};

fn drain(s: &mut Session) {
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn an_overbid_declarer_is_told_before_the_game_and_in_the_review() {
    // Held up to 36 with a hand that then makes only Karo, worth 18.
    let mut s = Session::new(SessionConfig {
        seed: 7,
        series: SeriesLength::Fixed(1),
        // Medium and Rookie let the learner win the bidding at 36.
        opponents: Opponents::Levels([Level::Medium, Level::Rookie]),
        ..SessionConfig::default()
    });
    s.set_coach_budget(BUDGET);
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: false,
        show_figures: true,
        focus: None,
    }))
    .unwrap();
    loop {
        s.run_opponents();
        let view = s.view();
        let action = match view.phase {
            Phase::Reizen => *view
                .legal_actions
                .iter()
                .find(|a| match a {
                    Action::Hold => view.bid <= 36,
                    Action::Bid(v) => *v <= 36,
                    _ => false,
                })
                .unwrap_or(&Action::Pass),
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => break,
            phase => panic!("not the declarer: {phase:?}"),
        };
        s.execute(Command::Act(action)).unwrap();
    }
    assert_eq!(s.view().bid, 36);

    s.execute(Command::RequestAdvice).unwrap();
    let job = s.coach_job().unwrap();
    s.finish_coach(job.run(None)).unwrap();
    let (Advice::Ready(hints) | Advice::Provisional(hints)) = s.view().coach.advice else {
        panic!("no advice");
    };
    let discard = hints.discard_advice.expect("discard advice");
    let short = discard.shortfall.expect("the bid is out of reach");
    assert_eq!(
        (short.game, short.bid, short.value, short.needs, short.lost),
        (discard.best.game, 36, 18, Needs::Schwarz, 72),
    );
    s.execute(Command::Act(Action::Discard(discard.best.cards)))
        .unwrap();

    s.execute(Command::RequestDeclarationAdvice).unwrap();
    let job = s.bidding_advice_job().unwrap();
    s.finish_bidding_advice(job.run(None)).unwrap();
    let BiddingAdviceView::Declaration(advice) = s.view().bidding_advice else {
        panic!("no declaration advice");
    };
    assert_eq!(
        (advice.announcement.game, advice.announcement.ouvert),
        (discard.best.game, discard.best.ouvert),
    );
    let short = advice.shortfall.expect("still out of reach");
    assert_eq!((short.game, short.value), (advice.announcement.game, 18));
    s.execute(Command::Act(Action::Announce(advice.announcement)))
        .unwrap();

    loop {
        s.run_opponents();
        let view = s.view();
        let Some(&action) = view.legal_actions.first() else {
            break;
        };
        s.execute(Command::Act(action)).unwrap();
    }
    drain(&mut s);
    let review = s.view().coach.post_game.expect("complete review");
    let overbid = review.overbid.expect("an overbid loss is named");
    assert!(matches!(overbid.game, GameType::Farbe(_)));
    assert_eq!((overbid.bid, overbid.hand), (36, false));
    assert!(overbid.value < overbid.bid, "{overbid:?}");
    let step = overbid.step.expect("the bidding step");
    let recording = s.export_current_recording_privileged().unwrap();
    assert!(matches!(
        recording.actions[step.actions],
        Action::Hold | Action::Bid(_)
    ));
    // The first step above the hand's limit, else the step that committed.
    assert!(step.value > step.limit || step.value == 36, "{step:?}");

    // The review of the recording names the same step.
    let mut replay = ReplayCoach::open(&recording, BUDGET).unwrap();
    replay.request_review();
    while let Some(job) = replay.review_job() {
        replay.finish_review(job.run(None)).unwrap();
    }
    let skat_app::ReviewStatus::Done(summary) = replay.review_status() else {
        panic!("review not finished");
    };
    assert_eq!(summary.review.overbid, Some(overbid));
}

/// The discard advice and the declaration advice for the pair it names never
/// name different games, although their sample budgets differ.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn discard_and_declaration_advice_name_the_same_game() {
    let mut hands = 0;
    for seed in 0..80 {
        if hands == 12 {
            return;
        }
        let target = [18, 27, 36, 48][(seed % 4) as usize];
        let mut s = Session::new(SessionConfig {
            seed,
            series: SeriesLength::Free,
            opponents: Opponents::Levels([Level::Medium; 2]),
            ..SessionConfig::default()
        });
        let declares = loop {
            s.run_opponents();
            let view = s.view();
            let action = match view.phase {
                Phase::Reizen => *view
                    .legal_actions
                    .iter()
                    .find(|a| match a {
                        Action::Hold => view.bid <= target,
                        Action::Bid(v) => *v <= target,
                        _ => false,
                    })
                    .unwrap_or(&Action::Pass),
                Phase::SkatAufnahme => Action::TakeSkat,
                phase => break phase == Phase::Druecken,
            };
            s.execute(Command::Act(action)).unwrap();
        };
        if !declares {
            continue;
        }
        hands += 1;
        s.execute(Command::RequestAdvice).unwrap();
        let job = s.coach_job().unwrap();
        s.finish_coach(job.run(None)).unwrap();
        let (Advice::Ready(hints) | Advice::Provisional(hints)) = s.view().coach.advice else {
            panic!("no advice");
        };
        let best = hints.discard_advice.expect("discard advice").best;
        s.execute(Command::Act(Action::Discard(best.cards)))
            .unwrap();
        s.execute(Command::RequestDeclarationAdvice).unwrap();
        let job = s.bidding_advice_job().unwrap();
        s.finish_bidding_advice(job.run(None)).unwrap();
        let BiddingAdviceView::Declaration(advice) = s.view().bidding_advice else {
            panic!("no declaration advice");
        };
        assert_eq!(
            (advice.announcement.game, advice.announcement.ouvert),
            (best.game, best.ouvert),
            "seed {seed}"
        );
    }
    panic!("only {hands} pickup hands");
}
