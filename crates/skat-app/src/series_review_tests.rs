// SPDX-License-Identifier: EUPL-1.2

//! The review of Hand or pickup and the declaration in a series (#886): it
//! judges by the standings the advice used, in the app and in a recording.

use skat_analysis::Budget;

use crate::{
    Action, BiddingAdviceView, CoachLevel, CoachSettings, Command, GameRecording, Level, Opponents,
    Phase, PostGameItem, ReplayCoach, ReviewStatus, ReviewSummary, SeriesDecisionKind,
    SeriesLength, Session, SessionConfig,
};

const BUDGET: Budget = Budget {
    samples: 16,
    nodes_per_task: 50_000_000,
};
/// Last game: far behind the leader, and far enough ahead.
const BEHIND: [i32; 3] = [0, 100, 40];
const AHEAD: [i32; 3] = [100, 0, 0];
const DETECTORS: [&str; 4] = [
    "hand-missed",
    "hand-unneeded",
    "declaration-game",
    "declaration-announcement",
];

fn session(seed: u64, length: u16) -> Session {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(length),
        opponents: Opponents::Levels([Level::Easy; 2]),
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
    s
}

/// Bids and holds as the human up to the Hand or pickup decision, asking the
/// coach at every bidding decision; returns the last advice and whether any
/// differed from the single game.
fn reach_hand(s: &mut Session) -> Option<(BiddingAdviceView, bool)> {
    let mut last = None;
    let mut series = false;
    for _ in 0..40 {
        s.run_opponents();
        let view = s.view();
        if view.phase == Phase::SkatAufnahme && !view.legal_actions.is_empty() {
            return last.map(|told| (told, series));
        }
        let bid = |a: &Action| matches!(a, Action::Hold | Action::Bid(_));
        let action = (view.phase == Phase::Reizen)
            .then(|| view.legal_actions.iter().copied().find(bid))
            .flatten()?;
        let told = advice(s);
        series |= differs(&told);
        last = Some(told);
        s.execute(Command::Act(action)).unwrap();
    }
    None
}

/// What the coach advises at this decision, as the player asks for it.
fn advice(s: &mut Session) -> BiddingAdviceView {
    let command = if s.view().phase == Phase::Ansage {
        Command::RequestDeclarationAdvice
    } else {
        Command::RequestBiddingAdvice
    };
    s.execute(command).unwrap();
    let job = s.bidding_advice_job().expect("advice is due");
    s.finish_bidding_advice(job.run(None)).unwrap();
    s.view().bidding_advice.clone()
}

fn differs(told: &BiddingAdviceView) -> bool {
    match told {
        BiddingAdviceView::Ready(a) => a.series.is_some(),
        BiddingAdviceView::Declaration(a) => a.series.is_some(),
        other => panic!("no advice: {other:?}"),
    }
}

/// From the Hand decision on: the advised Hand or pickup (`hand`, from the
/// last bidding decision) and announcement, or what `choose` makes of them;
/// returns the positions of both decisions and whether the announcement
/// advice differed from the single game.
fn declare(
    s: &mut Session,
    hand: &BiddingAdviceView,
    choose: impl Fn(&BiddingAdviceView, &[Action]) -> Action,
) -> (Vec<usize>, bool) {
    let mut at = Vec::new();
    loop {
        s.run_opponents();
        let view = s.view();
        let legal = view.legal_actions.clone();
        match view.phase {
            Phase::SkatAufnahme => {
                at.push(s.coach_position());
                s.execute(Command::Act(choose(hand, &legal))).unwrap();
            }
            Phase::Ansage => {
                let told = advice(s);
                let series = differs(&told);
                at.push(s.coach_position());
                s.execute(Command::Act(choose(&told, &legal))).unwrap();
                return (at, series);
            }
            Phase::Druecken => {
                s.execute(Command::Act(legal[0])).unwrap();
            }
            other => panic!("unexpected phase {other:?}"),
        }
    }
}

fn follow(told: &BiddingAdviceView, _: &[Action]) -> Action {
    match told {
        BiddingAdviceView::Ready(a) if a.hand => Action::Hand,
        BiddingAdviceView::Ready(_) => Action::TakeSkat,
        BiddingAdviceView::Declaration(a) => Action::Announce(a.announcement),
        other => panic!("no advice: {other:?}"),
    }
}

fn finish(s: &mut Session) {
    loop {
        s.run_opponents();
        let view = s.view();
        let Some(&first) = view.legal_actions.first() else {
            break;
        };
        let pass = view.phase == Phase::Reizen && view.legal_actions.contains(&Action::Pass);
        s.execute(Command::Act(if pass { Action::Pass } else { first }))
            .unwrap();
    }
    // Card play is not under test here and costs most of the time.
    s.coach.drop_card_reviews();
    while let Some(job) = s.coach_pre_play_job() {
        s.finish_coach(job.run(None)).unwrap();
    }
}

fn items(s: &Session, at: &[usize]) -> Vec<PostGameItem> {
    let review = s.view().coach.post_game.expect("complete review");
    review
        .items
        .into_iter()
        .filter(|i| at.contains(&i.actions) && DETECTORS.contains(&i.detector.as_str()))
        .collect()
}

fn series_decisions(s: &Session, at: &[usize]) -> usize {
    s.coach
        .series_decisions()
        .iter()
        .filter(|d| d.kind != SeriesDecisionKind::Bid && at.contains(&(d.actions as usize)))
        .count()
}

/// The last game with `totals` on the sheet, at the Hand decision.
fn last_game(seed: u64, totals: [i32; 3]) -> Option<(Session, BiddingAdviceView, bool)> {
    let mut s = session(seed, 2);
    s.seed_totals(totals);
    let (told, series) = reach_hand(&mut s)?;
    Some((s, told, series))
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn following_the_series_advice_is_never_listed_behind_or_ahead() {
    for totals in [BEHIND, AHEAD] {
        let (mut games, mut differed) = (0, 0);
        for seed in 0..80 {
            let Some((mut s, told, bid_series)) = last_game(seed, totals) else {
                continue;
            };
            let (at, series) = declare(&mut s, &told, follow);
            finish(&mut s);
            assert_eq!(items(&s, &at), [], "seed {seed}, {totals:?}");
            assert_eq!(series_decisions(&s, &at), 0, "seed {seed}, {totals:?}");
            games += 1;
            differed += u32::from(series || bid_series);
            if games >= 6 && differed >= 1 {
                break;
            }
        }
        assert!(
            games >= 6 && differed >= 1,
            "{totals:?}: {games}, {differed}"
        );
    }
}

/// The first last game in which `choose` is listed and also counted as a
/// series decision; the item and whether the advice differed there.
fn listed_wrong_choice(
    totals: [i32; 3],
    choose: impl Fn(&BiddingAdviceView, &[Action]) -> Action + Copy,
) -> PostGameItem {
    for seed in 0..120 {
        let Some((mut s, told, _)) = last_game(seed, totals) else {
            continue;
        };
        let (at, _) = declare(&mut s, &told, choose);
        finish(&mut s);
        if series_decisions(&s, &at) == 0 {
            continue;
        }
        let found = items(&s, &at);
        assert!(!found.is_empty(), "seed {seed}: decided but not listed");
        return found[0].clone();
    }
    panic!("no clearly wrong choice for {totals:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_choice_clearly_wrong_for_the_standings_is_still_listed() {
    // The advised Hand or pickup, then the last (boldest or weakest) other
    // announcement.
    let wrong_game = |told: &BiddingAdviceView, legal: &[Action]| match told {
        BiddingAdviceView::Declaration(a) => *legal
            .iter()
            .rev()
            .find(|&&l| matches!(l, Action::Announce(x) if x.game != a.announcement.game))
            .expect("another game"),
        _ => follow(told, legal),
    };
    for totals in [BEHIND, AHEAD] {
        let item = listed_wrong_choice(totals, wrong_game);
        assert_ne!(item.alternative, Some(item.context.action), "{totals:?}");
        assert!(item.cost >= skat_coach::WEAK_POINTS);
    }
}

/// Plays a two-game series to its end of game 2, following the advice there;
/// returns the in-app session and the positions of the two decisions.
fn second_game(choose: fn(&BiddingAdviceView, &[Action]) -> Action) -> (Session, Vec<usize>) {
    for seed in 0..200 {
        let mut s = session(seed, 2);
        finish(&mut s);
        if s.sheet().totals() == [0; 3] {
            continue;
        }
        s.execute(Command::NextGame).unwrap();
        let Some((told, bid_series)) = reach_hand(&mut s) else {
            continue;
        };
        let (at, series) = declare(&mut s, &told, choose);
        finish(&mut s);
        if series || bid_series {
            return (s, at);
        }
    }
    panic!("no second game where the standings change the advice");
}

fn review(recording: &GameRecording) -> ReviewSummary {
    let mut coach = ReplayCoach::open(recording, BUDGET).unwrap();
    assert!(coach.request_review());
    while let Some(job) = coach.review_job() {
        coach.finish_review(job.run(None)).unwrap();
    }
    let ReviewStatus::Done(summary) = coach.review_status() else {
        panic!("review not done");
    };
    *summary
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_recording_of_a_later_game_is_reviewed_like_in_the_app_or_says_otherwise() {
    let (s, at) = second_game(follow);
    let recording = s.export_current_recording_privileged().unwrap();
    assert_eq!(recording.context.totals, Some(s.sheet().records[0].totals));
    let summary = review(&recording);
    assert!(!summary.single_game);
    let listed = |summary: &ReviewSummary| {
        summary
            .review
            .items
            .iter()
            .filter(|i| at.contains(&i.actions))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(listed(&summary), items(&s, &at));
    assert_eq!(listed(&summary), []);

    // A recording from before the score was stored says what it judges.
    let mut old = recording.clone();
    old.context.totals = None;
    assert!(review(&old).single_game);
}

#[test]
fn totals_belong_to_later_games_of_a_fixed_series_only() {
    let mut s = session(3, 3);
    let first = s.export_current_recording_privileged().unwrap();
    assert_eq!(first.context.totals, None);
    let coach = ReplayCoach::open(&first, BUDGET).unwrap();
    assert!(!coach.standing_unknown());
    assert_eq!(
        coach.standing().map(|x| (x.totals, x.after)),
        Some(([0; 3], 2))
    );
    let json = serde_json::to_string(&first).unwrap();
    assert!(!json.contains("totals"));
    finish(&mut s);
    s.execute(Command::NextGame).unwrap();
    let second = s.export_current_recording_privileged().unwrap();
    assert_eq!(second.context.totals, Some(s.sheet().totals()));
    let coach = ReplayCoach::open(&second, BUDGET).unwrap();
    assert_eq!(
        coach.standing(),
        crate::SeriesContext::from_session(&s).and_then(|c| c.standing(crate::PlayerId::HUMAN))
    );
    for bad in [Some([i32::MAX, 0, 0]), Some([0, i32::MIN, 0])] {
        let mut broken = second.clone();
        broken.context.totals = bad;
        assert!(ReplayCoach::open(&broken, BUDGET).is_err());
    }
    let mut broken = first;
    broken.context.totals = Some([0; 3]);
    assert!(ReplayCoach::open(&broken, BUDGET).is_err());
}
