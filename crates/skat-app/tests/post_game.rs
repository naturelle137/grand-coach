// SPDX-License-Identifier: EUPL-1.2

//! The post-game review (#735): seeded games with scripted weak card plays
//! list exactly the injected clear mistakes, costliest first, each with the
//! recording position it links to and a labelled learning-history moment; a
//! game of the model's own choices lists none.

use skat_app::coach_model::{CardDebrief, Judgement, Likelihood, Status, card_debrief};
use skat_app::{
    Action, Budget, Card, CoachLevel, CoachSettings, Command, Debriefing, LearningHistory, Level,
    Opponents, Phase, Rank, ReplayCoach, SeriesLength, Session, SessionConfig, Suit,
    pre_theme_of_detector,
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
/// `None`: the coach would have bid where this scripted player passes, which
/// the review rightly lists, so the deal is no fixture for card mistakes.
fn play(s: &mut Session, inject: bool) -> Option<Vec<(usize, f64)>> {
    let mut injected = Vec::new();
    loop {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        if view.phase == Phase::Reizen && view.legal_actions.contains(&Action::Pass) {
            let job = s.coach_job().expect("analysis due");
            let result = job.run(None);
            let e = result.explanation().cloned().unwrap();
            s.finish_coach(result).unwrap();
            if e.best().is_some_and(|o| o.action != Action::Pass) {
                return None;
            }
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
                // The search's own first card, not the advised one among
                // equals (#881): the games stay those the budget was chosen on.
                let at = |a: Action| view.legal_actions.iter().position(|&l| l == a);
                action = e
                    .options
                    .iter()
                    .filter(|o| o.judgement == Judgement::Best)
                    .max_by(|a, b| {
                        let value = |v: Option<f64>| v.unwrap_or(f64::MIN);
                        value(a.value)
                            .total_cmp(&value(b.value))
                            .then_with(|| at(b.action).cmp(&at(a.action)))
                    })
                    .map_or(action, |o| o.action);
                if inject
                    && let Some(weak) = e
                        .options
                        .iter()
                        .filter(|o| {
                            o.judgement == Judgement::Weak
                                && matches!(
                                    card_debrief(&e, o.action, None),
                                    Some(CardDebrief::Better { .. })
                                )
                        })
                        .max_by(|a, b| a.gap.total_cmp(&b.gap))
                {
                    injected.push((recorded, weak.gap));
                    action = weak.action;
                }
            }
        }
        s.execute(Command::Act(action)).unwrap();
    }
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
    Some(injected)
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn injected_mistakes_are_listed_costliest_first_with_links() {
    let mut verified_games = 0;
    // At this budget only about one game in twenty offers a clearly weak card,
    // and deals the coach would bid on are no fixture (`play`).
    for seed in 0..400 {
        let mut s = session(seed);
        let Some(injected) = play(&mut s, true).filter(|i| !i.is_empty()) else {
            continue;
        };
        let review = s.view().coach.post_game.expect("complete review");
        assert!(matches!(
            s.view().coach.debriefing,
            Some(Debriefing::Ready(_))
        ));
        assert!(review.items.len() <= 3);
        assert_eq!(review.items.len(), (review.clear as usize).min(3));
        assert_eq!(review.clear as usize, injected.len());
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
        // Compare with the independently captured injected positions and gaps,
        // including decisions omitted by a defective selection implementation.
        let mut expected = injected.clone();
        expected.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        expected.truncate(3);
        let actual: Vec<_> = review.items.iter().map(|i| (i.actions, i.cost)).collect();
        assert_eq!(actual, expected);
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
        verified_games += 1;
        if verified_games == 2 {
            return;
        }
    }
    panic!("fewer than two seeded games with injected clear mistakes");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_clean_game_lists_nothing() {
    for seed in 0..40 {
        let mut s = session(seed);
        let Some(injected) = play(&mut s, false) else {
            continue;
        };
        assert!(injected.is_empty());
        let review = s.view().coach.post_game.expect("complete review");
        assert!(review.items.is_empty());
        assert_eq!(review.clear, 0);
        assert_eq!(s.post_game_record(), None);
        if review.analysed > 0 {
            return;
        }
    }
    panic!("no clean game had a reliably compared card decision");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_clear_discard_is_ranked_and_links_to_its_recording_position() {
    let mut s = session(1);
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::OnRequest,
        ..s.coach_settings()
    }))
    .unwrap();
    s.set_coach_budget(Budget {
        samples: Budget::INTERACTIVE.samples,
        nodes_per_task: 20_000,
    });
    loop {
        s.run_opponents();
        let view = s.view();
        if view.phase == Phase::Druecken {
            break;
        }
        assert!(!view.legal_actions.is_empty(), "game ended before pickup");
        let action = view
            .legal_actions
            .iter()
            .find(|a| !matches!(a, Action::Pass | Action::Hand))
            .copied()
            .unwrap_or(view.legal_actions[0]);
        s.execute(Command::Act(action)).unwrap();
    }
    let position = s
        .export_current_recording_privileged()
        .unwrap()
        .actions
        .len();
    let result = s.coach_job().unwrap().run(None);
    let advice = result
        .explanation()
        .unwrap()
        .discard_advice
        .as_ref()
        .unwrap()
        .clone();
    assert!(
        advice.best.effective_samples >= 20.0,
        "effective samples: {}",
        advice.best.effective_samples
    );
    let &(pair, score) = advice
        .pairs
        .iter()
        .rev()
        .find(|(pair, score)| {
            advice
                .pair_margins
                .iter()
                .find(|(p, _)| p == pair)
                .and_then(|(_, margin)| *margin)
                .is_some_and(|margin| {
                    advice.best.mean - score >= 10.0 && advice.best.mean - score > margin
                })
        })
        .expect("fixture has a clear sampled discard gap");
    let cost = advice.best.mean - score;
    // Inspect an independent oracle result but never submit it or request
    // advice: the post-game worker must make the comparison on its own.
    s.execute(Command::Act(Action::Discard(pair))).unwrap();
    s.set_coach_budget(Budget {
        samples: 2,
        nodes_per_task: 20_000,
    });
    loop {
        s.run_opponents();
        let view = s.view();
        if view.legal_actions.is_empty() {
            break;
        }
        s.execute(Command::Act(view.legal_actions[0])).unwrap();
    }
    while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
    let review = s.view().coach.post_game.expect("completed review");
    let item = review
        .items
        .iter()
        .find(|item| item.actions == position)
        .expect("discard is listed");
    assert_eq!(item.context.action, Action::Discard(pair));
    assert_eq!(item.discard.as_ref().unwrap().cards, advice.best.cards);
    assert!((item.cost - cost).abs() < 1e-9);
    assert!(item.detector.starts_with("discard-"));
    let recording = s.export_current_recording_privileged().unwrap();
    assert_eq!(recording.actions[position], Action::Discard(pair));
    let replay = ReplayCoach::open(&recording, LATE).unwrap();
    assert!(replay.decisions().iter().any(|d| d.prefix == position));
    assert!(
        s.post_game_record()
            .unwrap()
            .moments
            .iter()
            .any(|m| m.actions as usize == position && m.detector == item.detector)
    );
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_clear_bid_is_ranked_and_links_to_its_recording_position() {
    for seed in 0..80 {
        let mut s = session(seed);
        s.set_coach_budget(Budget {
            samples: 64,
            nodes_per_task: 50_000_000,
        });
        s.run_opponents();
        let view = s.view();
        if view.phase != Phase::Reizen || view.legal_actions.len() < 2 {
            continue;
        }
        let position = s
            .export_current_recording_privileged()
            .unwrap()
            .actions
            .len();
        let result = s.coach_job().unwrap().run(None);
        let Some(e) = result.explanation() else {
            continue;
        };
        if e.status != Status::Complete || e.basis.known || e.basis.finished != e.basis.planned {
            continue;
        }
        let Some(weak) = e
            .options
            .iter()
            .find(|o| o.judgement == Judgement::Weak && o.gap >= 10.0 && o.gap > o.margin)
            .cloned()
        else {
            continue;
        };
        let best = e.best().unwrap().action;
        // The pre-decision result is only the test oracle; do not request or
        // submit advice. The ordinary review queue must run independently.
        s.execute(Command::Act(weak.action)).unwrap();
        let review_job = s.coach_review_job().expect("played bid is queued");
        s.finish_coach(review_job.run(None)).unwrap();
        s.set_coach_budget(Budget {
            samples: 2,
            nodes_per_task: 20_000,
        });
        loop {
            s.run_opponents();
            let view = s.view();
            if view.legal_actions.is_empty() {
                break;
            }
            let action = view
                .legal_actions
                .iter()
                .find(|a| matches!(a, Action::Pass))
                .copied()
                .unwrap_or(view.legal_actions[0]);
            s.execute(Command::Act(action)).unwrap();
        }
        while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
            s.finish_coach(job.run(None)).unwrap();
        }
        let review = s.view().coach.post_game.expect("completed review");
        let item = review
            .items
            .iter()
            .find(|item| item.actions == position)
            .expect("bid is listed");
        assert_eq!(item.context.action, weak.action);
        assert_eq!(item.alternative, Some(best));
        assert!((item.cost - weak.gap).abs() < 1e-9);
        // A matching pre-play comparison names the mistake more precisely.
        assert!(
            item.detector == "bidding-gap" || pre_theme_of_detector(&item.detector).is_some(),
            "{}",
            item.detector
        );
        let recording = s.export_current_recording_privileged().unwrap();
        assert_eq!(recording.actions[position], weak.action);
        assert!(
            ReplayCoach::open(&recording, LATE)
                .unwrap()
                .decisions()
                .iter()
                .any(|d| d.prefix == position)
        );
        assert!(
            s.post_game_record()
                .unwrap()
                .moments
                .iter()
                .any(|m| m.actions as usize == position && m.detector == item.detector)
        );
        return;
    }
    panic!("no sampled seed produced a reliable weak bid");
}

/// #793: the listed weaker card of this seeded game hinged on where the
/// Herz-König sat, which the player's own view made very probable.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_clearly_located_card_makes_the_weaker_play_a_reading_mistake() {
    let mut s = session(195);
    play(&mut s, true);
    let review = s.view().coach.post_game.expect("complete review");
    let found: Vec<_> = review
        .items
        .iter()
        .filter_map(|item| item.reading.map(|reading| (item, reading)))
        .collect();
    let [(item, reading)] = found.as_slice() else {
        panic!("one reading mistake: {review:?}");
    };
    assert_eq!(item.actions, 36);
    assert_eq!(reading.card, Card::new(Suit::Herz, Rank::Koenig));
    assert_eq!(reading.likelihood, Likelihood::VeryLikely);
    // Read from what the player saw: the card was hidden from them.
    assert!(!item.context.hand.contains(&reading.card));
    assert!(reading.chance >= skat_analysis::reading::VERY_LIKELY);
}
