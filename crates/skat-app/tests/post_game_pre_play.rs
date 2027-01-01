// SPDX-License-Identifier: EUPL-1.2

//! Pre-play decisions in the post-game review (#760): seeded games with a
//! scripted overbid, missed Hand and wrong game list each with the better
//! choice from the advice; a game of the advised choices lists none.

use skat_analysis::declaration_plan::declare;
use skat_analysis::hand_plan::{PlanStatus, evaluate, evaluate_bidding};
use skat_app::coach_model::{Judgement, Status};
use skat_app::{
    Action, Budget, CoachLevel, CoachSettings, Command, Level, Opponents, Phase, PreAnswer,
    PrePlayAdvice, PreTheme, ReplayCoach, SeriesLength, Session, SessionConfig,
    pre_theme_of_detector,
};

const LATE: Budget = Budget {
    samples: 8,
    nodes_per_task: 50_000_000,
};
const ORACLE: Budget = Budget {
    samples: 96,
    nodes_per_task: 50_000_000,
};

fn session(seed: u64) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        // Single games: a series judges by the standings (#886).
        series: SeriesLength::Free,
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

/// Plays the rest of the game with the first legal action (pass in the
/// bidding) and finishes every review job.
fn finish(s: &mut Session) {
    loop {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        let action = if view.phase == Phase::Reizen && view.legal_actions.contains(&Action::Pass) {
            Action::Pass
        } else {
            view.legal_actions[0]
        };
        s.execute(Command::Act(action)).unwrap();
    }
    drain(s);
}

/// Finishes the card reviews, then the pre-play comparisons.
fn drain(s: &mut Session) {
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

fn position(s: &Session) -> usize {
    s.export_current_recording_privileged()
        .unwrap()
        .actions
        .len()
}

/// The hand's own limit reaches `action`: the review has nothing against it.
fn carries(s: &mut Session, action: Action) -> bool {
    let job = s.coach_job().expect("decision of the human");
    let view = job.permitted_view();
    let value = match action {
        Action::Bid(value) => value,
        _ => view.bid,
    };
    evaluate_bidding(view, None).is_ok_and(|plan| plan.bid_limit() >= value)
}

/// Bids and holds as the human, within the hand's limit, until `phase` is
/// reached (`false`: never).
fn reach(s: &mut Session, phase: Phase) -> bool {
    for _ in 0..40 {
        s.run_opponents();
        let view = s.view();
        if view.phase == phase {
            return true;
        }
        match view.phase {
            Phase::Reizen if view.legal_actions.contains(&Action::Hold) => {
                if !carries(s, Action::Hold) {
                    return false;
                }
                s.execute(Command::Act(Action::Hold)).unwrap()
            }
            Phase::Reizen => {
                let Some(bid) = view
                    .legal_actions
                    .iter()
                    .copied()
                    .find(|a| matches!(a, Action::Bid(_)))
                else {
                    return false;
                };
                if !carries(s, bid) {
                    return false;
                }
                s.execute(Command::Act(bid)).unwrap()
            }
            Phase::SkatAufnahme => s.execute(Command::Act(Action::TakeSkat)).unwrap(),
            Phase::Druecken => s.execute(Command::Act(view.legal_actions[0])).unwrap(),
            _ => return false,
        };
    }
    false
}

fn review_item(s: &Session, at: usize) -> skat_app::PostGameItem {
    let review = s.view().coach.post_game.expect("complete review");
    review
        .items
        .iter()
        .find(|i| i.actions == at)
        .unwrap_or_else(|| panic!("not listed at {at}: {review:?}"))
        .clone()
}

fn links_and_moments(s: &Session, item: &skat_app::PostGameItem) {
    let recording = s.export_current_recording_privileged().unwrap();
    assert_eq!(recording.actions[item.actions], item.context.action);
    assert!(
        ReplayCoach::open(&recording, LATE)
            .unwrap()
            .decisions()
            .iter()
            .any(|d| d.prefix == item.actions)
    );
    assert!(
        s.post_game_record()
            .unwrap()
            .moments
            .iter()
            .any(|m| m.actions as usize == item.actions && m.detector == item.detector)
    );
    // The same gap is a pre-play drill position (#797): the learner's own
    // answer, the better one and the permitted view of the decision.
    let theme = pre_theme_of_detector(&item.detector).expect("a pre-play detector has a theme");
    let moment = s
        .coach_pre_moments()
        .into_iter()
        .find(|m| m.theme == theme && m.chosen.is_some())
        .unwrap_or_else(|| panic!("no {theme:?} drill position for {item:?}"));
    assert_ne!(moment.chosen, Some(moment.better));
    match (theme, item.alternative) {
        (PreTheme::HandOrSkat, Some(Action::Hand)) => {
            assert_eq!(moment.better, PreAnswer::Hand(true))
        }
        (PreTheme::HandOrSkat, Some(Action::TakeSkat)) => {
            assert_eq!(moment.better, PreAnswer::Hand(false))
        }
        (PreTheme::Null, Some(Action::Announce(a))) => {
            assert_eq!(moment.better, PreAnswer::Game(a.game))
        }
        _ => {}
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_wrong_game_at_the_ansage_is_listed_with_the_better_game() {
    for seed in 0..60 {
        let mut s = session(seed);
        if !reach(&mut s, Phase::Ansage) {
            continue;
        }
        let job = s.coach_job().expect("decision of the human");
        let Ok(plan) = declare(job.permitted_view(), ORACLE, 7, None) else {
            continue;
        };
        let best = plan.best().unwrap().clone();
        let Some(worst) = plan.options.iter().rev().find(|o| {
            o.announcement.game != best.announcement.game
                && best.expected_score - o.expected_score
                    > 20.0 + 3.0 * (best.std_error + o.std_error)
        }) else {
            continue;
        };
        // One game has to be clearly best, or the review's own sample may
        // name a near equal one.
        if plan.options.iter().any(|o| {
            o.announcement.game != best.announcement.game
                && best.expected_score - o.expected_score
                    <= 12.0 + 3.0 * (best.std_error + o.std_error)
        }) {
            continue;
        }
        let at = position(&s);
        let chosen = Action::Announce(worst.announcement);
        s.execute(Command::Act(chosen)).unwrap();
        finish(&mut s);
        let item = review_item(&s, at);
        assert_eq!(item.context.action, chosen);
        assert_eq!(item.detector, "declaration-game");
        let Some(Action::Announce(better)) = item.alternative else {
            panic!("no better announcement: {item:?}");
        };
        assert_eq!(better.game, best.announcement.game, "better game");
        let Some(PrePlayAdvice::Declaration(advice)) = &item.advice else {
            panic!("declaration advice missing");
        };
        assert_eq!(advice.announcement, better);
        assert!(item.cost >= skat_app::coach_model::WEAK_POINTS);
        links_and_moments(&s, &item);
        return;
    }
    panic!("no seed with a clearly wrong game");
}

/// Hand or pickup against the clearly better mode of the hand.
fn hand_decision(want_hand: bool) {
    // Deals whose best mode is Hand by at least the clear-gap threshold,
    // found by a scan of the first hands of seeds 0..4000.
    let strong = [73, 1379, 1279, 1458, 1063, 1161];
    let seeds: Vec<u64> = if want_hand {
        strong.to_vec()
    } else {
        (0..80).collect()
    };
    for seed in seeds {
        let mut s = session(seed);
        if !reach(&mut s, Phase::SkatAufnahme) {
            continue;
        }
        let job = s.coach_job().expect("decision of the human");
        let Ok(plan) = evaluate(job.permitted_view(), ORACLE, 7, None) else {
            continue;
        };
        let rec = plan.recommendation().unwrap();
        let Some((_, own)) = plan.best_in_mode(!want_hand) else {
            continue;
        };
        let gap = rec.estimate.expected_score - own.expected_score;
        // The better mode has to reach the bid the opponents drove up.
        let bid = job.permitted_view().bid;
        // A deal the node budget cannot finish gives the review no judgement.
        if plan.status != PlanStatus::Complete
            || rec.hand != want_hand
            || rec.limit < bid
            || gap < 12.0
            || gap <= 3.0 * (rec.estimate.std_error.powi(2) + own.std_error.powi(2)).sqrt()
        {
            continue;
        }
        eprintln!("hand decision seed {seed}");
        let at = position(&s);
        let chosen = if want_hand {
            Action::TakeSkat
        } else {
            Action::Hand
        };
        s.execute(Command::Act(chosen)).unwrap();
        finish(&mut s);
        let item = review_item(&s, at);
        assert_eq!(item.context.action, chosen);
        assert_eq!(
            item.detector,
            if want_hand {
                "hand-missed"
            } else {
                "hand-unneeded"
            }
        );
        assert_eq!(
            item.alternative,
            Some(if want_hand {
                Action::Hand
            } else {
                Action::TakeSkat
            })
        );
        let Some(PrePlayAdvice::Bidding(advice)) = &item.advice else {
            panic!("bidding advice missing");
        };
        assert_eq!(advice.hand, want_hand);
        assert!(item.cost >= skat_app::coach_model::WEAK_POINTS);
        links_and_moments(&s, &item);
        return;
    }
    panic!("no seed with a clear Hand decision");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_missed_hand_is_listed_with_the_better_decision() {
    hand_decision(true);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn an_unneeded_hand_is_listed_with_the_better_decision() {
    hand_decision(false);
}

/// A bid against the hand's limit: `over` holds above it, otherwise passes
/// where the hand carries the next bid.
fn bid_decision(over: bool) {
    let seeds = 0..80u64;
    for seed in seeds {
        let mut s = session(seed);
        s.set_coach_budget(Budget {
            samples: 64,
            nodes_per_task: 50_000_000,
        });
        let mut found = None;
        for _ in 0..6 {
            s.run_opponents();
            let view = s.view();
            if view.phase != Phase::Reizen || view.legal_actions.len() < 2 {
                break;
            }
            let job = s.coach_job().expect("decision of the human");
            let pv = job.permitted_view();
            // The review's own estimate: the one the advice gives (#859).
            let Ok(plan) = evaluate_bidding(pv, None) else {
                break;
            };
            let limit = plan.bid_limit();
            let hold = view.legal_actions.contains(&Action::Hold);
            if over && hold && pv.bid >= limit + 4 {
                found = Some((Action::Hold, limit, pv.bid, job));
                break;
            }
            if !over {
                found = Some((Action::Pass, limit, pv.bid, job));
                break;
            }
            let next = if hold {
                Action::Hold
            } else {
                view.legal_actions
                    .iter()
                    .copied()
                    .find(|a| matches!(a, Action::Bid(_)))
                    .unwrap()
            };
            s.execute(Command::Act(next)).unwrap();
        }
        let Some((chosen, limit, reached, job)) = found else {
            continue;
        };
        let result = job.run(None);
        let Some(e) = result.explanation() else {
            continue;
        };
        if e.status != Status::Complete || e.basis.known || e.basis.finished != e.basis.planned {
            continue;
        }
        let Some(own) = e
            .options
            .iter()
            .find(|o| o.action == chosen)
            .filter(|o| o.judgement == Judgement::Weak && o.gap >= 10.0 && o.gap > o.margin)
        else {
            continue;
        };
        let better = e.best().unwrap().action;
        let reaches = |a: Action| match a {
            Action::Bid(v) => v <= limit,
            Action::Hold => reached <= limit,
            _ => false,
        };
        if (over && better != Action::Pass) || (!over && !reaches(better)) {
            continue;
        }
        eprintln!("bid decision seed {seed}: {chosen:?} against {better:?}, limit {limit}");
        let at = position(&s);
        // The oracle result is never submitted: the ordinary review queue
        // makes the comparison on its own, at the oracle's budget.
        s.execute(Command::Act(chosen)).unwrap();
        while let Some(job) = s.coach_review_job().or_else(|| s.coach_pre_play_job()) {
            s.finish_coach(job.run(None)).unwrap();
        }
        s.set_coach_budget(LATE);
        finish(&mut s);
        let item = review_item(&s, at);
        assert_eq!(item.context.action, chosen);
        assert_eq!(item.alternative, Some(better));
        assert_eq!(
            item.detector,
            if over {
                "bid-over-limit"
            } else {
                "bid-passed-playable"
            }
        );
        let Some(PrePlayAdvice::Bidding(advice)) = &item.advice else {
            panic!("bidding advice missing");
        };
        assert!(
            if over {
                reached > advice.limit
            } else {
                advice.limit >= 18
            },
            "{advice:?}"
        );
        assert!((item.cost - own.gap).abs() < 1e-9);
        links_and_moments(&s, &item);
        return;
    }
    panic!("no seed with a clear bid against the limit");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn an_overbid_is_listed_with_the_better_limit() {
    bid_decision(true);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_pass_on_a_playable_hand_is_listed_with_the_limit() {
    bid_decision(false);
}

fn is_pre_play(detector: &str) -> bool {
    ["bid-", "hand-", "declaration-"]
        .iter()
        .any(|p| detector.starts_with(p))
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn advised_pre_play_choices_list_nothing() {
    // The deal of the missed-Hand test, played with the advised bid limit,
    // Hand decision and announcement.
    let mut s = session(1279);
    let mut compared = 0;
    loop {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        let action = match view.phase {
            Phase::Reizen | Phase::SkatAufnahme | Phase::Ansage => {
                compared += 1;
                let job = s.coach_job().expect("decision of the human");
                let pv = job.permitted_view();
                match view.phase {
                    Phase::Reizen => {
                        let limit = evaluate(pv, ORACLE, 7, None)
                            .unwrap()
                            .recommendation()
                            .unwrap()
                            .limit;
                        view.legal_actions
                            .iter()
                            .copied()
                            .find(|a| match a {
                                Action::Hold => pv.bid <= limit,
                                Action::Bid(v) => *v <= limit,
                                _ => false,
                            })
                            .unwrap_or(Action::Pass)
                    }
                    Phase::SkatAufnahme => {
                        let rec = evaluate(pv, ORACLE, 7, None)
                            .unwrap()
                            .recommendation()
                            .unwrap();
                        if rec.hand {
                            Action::Hand
                        } else {
                            Action::TakeSkat
                        }
                    }
                    _ => Action::Announce(
                        declare(pv, ORACLE, 7, None)
                            .unwrap()
                            .best()
                            .unwrap()
                            .announcement,
                    ),
                }
            }
            Phase::Druecken => view.legal_actions[0],
            _ => view.legal_actions[0],
        };
        s.execute(Command::Act(action)).unwrap();
    }
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
    assert!(
        compared >= 3,
        "bidding, Hand decision and Ansage were reached"
    );
    let review = s.view().coach.post_game.expect("complete review");
    assert!(
        review.items.iter().all(|i| !is_pre_play(&i.detector)),
        "{:?}",
        review.items
    );
    if let Some(record) = s.post_game_record() {
        assert!(record.moments.iter().all(|m| !is_pre_play(&m.detector)));
    }
    assert!(review.analysed >= 2, "pre-play decisions were compared");
}
