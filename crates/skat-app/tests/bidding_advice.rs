// SPDX-License-Identifier: EUPL-1.2

//! On-request bidding advice through the application interface (#731): the
//! request, the job, a stale or cancelled result, and that nothing changes
//! the game.

use skat_app::coach_model::bidding::{BiddingAdvice, HandReason};
use skat_app::{
    Action, AppError, BiddingAdviceView, Budget, Cancel, Command, Level, Opponents, Phase,
    PrePlayAdvice, SeriesLength, Session, SessionConfig, Unavailable,
};

fn session(seed: u64) -> Session {
    Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(4),
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    })
}

/// A session at the human's first Reizen decision.
fn at_bidding(seed: u64) -> Session {
    let mut s = session(seed);
    loop {
        s.run_opponents();
        let view = s.view();
        if view.phase == Phase::Reizen && !view.legal_actions.is_empty() {
            return s;
        }
        // Not our bidding turn in this deal: play it out and deal on.
        while !s.view().legal_actions.is_empty() || s.view().opponent_to_move {
            let view = s.view();
            if view.legal_actions.is_empty() {
                s.run_opponents();
            } else {
                s.execute(Command::Act(view.legal_actions[0])).unwrap();
            }
        }
        s.execute(Command::NextGame).unwrap();
    }
}

#[test]
fn the_advice_is_asked_for_computed_and_shown() {
    let mut s = at_bidding(1);
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::None);
    assert!(s.bidding_advice_job().is_none());
    s.execute(Command::RequestBiddingAdvice).unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::Computing);
    let before = s.view().legal_actions;
    let job = s.bidding_advice_job().expect("due");
    let result = job.run(None);
    s.finish_bidding_advice(result.clone()).unwrap();
    assert!(s.bidding_advice_job().is_none());
    let BiddingAdviceView::Ready(advice) = s.view().bidding_advice else {
        panic!("advice expected");
    };
    assert!(advice.samples > 0);
    assert!(matches!(
        advice.reason,
        HandReason::HandEnough
            | HandReason::HandBetter
            | HandReason::PickupGap(_)
            | HandReason::PickupHelps
    ));
    // Neither a bid nor any other game state changed.
    assert_eq!(s.view().legal_actions, before);
    // A second result for the same decision is stale.
    assert_eq!(
        s.finish_bidding_advice(result),
        Err(AppError::StaleCoachResult)
    );
}

#[test]
fn the_advice_belongs_to_one_decision() {
    let mut s = at_bidding(1);
    s.execute(Command::RequestBiddingAdvice).unwrap();
    let job = s.bidding_advice_job().unwrap();
    let result = job.run(None);
    // Bid (or pass): the decision is gone, the advice with it.
    let action = s.view().legal_actions[0];
    s.execute(Command::Act(action)).unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::None);
    assert_eq!(
        s.finish_bidding_advice(result),
        Err(AppError::StaleCoachResult)
    );
}

#[test]
fn a_cancelled_analysis_is_not_advice_and_is_asked_again() {
    let mut s = at_bidding(2);
    s.execute(Command::RequestBiddingAdvice).unwrap();
    let cancel = Cancel::new();
    cancel.cancel();
    let result = s.bidding_advice_job().unwrap().run(Some(&cancel));
    s.finish_bidding_advice(result).unwrap();
    assert_eq!(
        s.view().bidding_advice,
        BiddingAdviceView::Unavailable(Unavailable::Cancelled)
    );
    s.execute(Command::RequestBiddingAdvice).unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::Computing);
    assert!(s.bidding_advice_job().is_some());
}

#[test]
fn the_advice_is_offered_while_bidding_and_at_the_pickup_only() {
    let (mut s, _) = (0..200)
        .find_map(|seed| at_pickup(seed, 18))
        .expect("a declarer");
    s.execute(Command::Act(Action::TakeSkat)).unwrap();
    assert_eq!(
        s.execute(Command::RequestBiddingAdvice),
        Err(AppError::NotBidding)
    );
}

fn advise_now(s: &mut Session) -> BiddingAdvice {
    s.execute(Command::RequestBiddingAdvice).unwrap();
    let job = s.bidding_advice_job().expect("due");
    s.finish_bidding_advice(job.run(None)).unwrap();
    let BiddingAdviceView::Ready(advice) = s.view().bidding_advice else {
        panic!("advice expected");
    };
    *advice
}

/// A free-series session in which the human became declarer and now decides
/// "Hand or pickup", with the advice of the first bidding decision. The human
/// bids up to that advice's limit, and always up to `reach`.
fn at_pickup(seed: u64, reach: u16) -> Option<(Session, BiddingAdvice)> {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Free,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.set_coach_budget(Budget {
        samples: 4,
        nodes_per_task: 20_000_000,
    });
    let mut reizen: Option<BiddingAdvice> = None;
    for _ in 0..80 {
        s.run_opponents();
        let view = s.view();
        match view.phase {
            Phase::SkatAufnahme if view.legal_actions.contains(&Action::Hand) => {
                return Some((s, reizen?));
            }
            Phase::Reizen if !view.legal_actions.is_empty() => {
                if reizen.is_none() {
                    reizen = Some(advise_now(&mut s));
                }
                let limit = reizen.as_ref().unwrap().limit.max(reach);
                let action = view
                    .legal_actions
                    .iter()
                    .copied()
                    .find(|a| match a {
                        Action::Bid(v) => *v <= limit,
                        Action::Hold => view.bid <= limit,
                        _ => false,
                    })
                    .unwrap_or(Action::Pass);
                s.execute(Command::Act(action)).unwrap();
            }
            _ => return None,
        }
    }
    None
}

#[test]
fn hand_or_pickup_is_answered_and_playing_on_drops_the_request() {
    let (mut s, _) = (0..200)
        .find_map(|seed| at_pickup(seed, 18))
        .expect("a declarer");
    s.execute(Command::RequestBiddingAdvice).unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::Computing);
    let stale = s.bidding_advice_job().expect("due").run(None);
    let advice = advise_now(&mut s);
    let pickup = advice.pickup.expect("the pickup answer");
    assert_eq!(pickup.bid, s.view().bid);
    assert_eq!(pickup.lost, advice.win_percent < 50);
    // Playing on ends the request; a late result is not shown.
    s.execute(Command::Act(Action::TakeSkat)).unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::None);
    assert_eq!(
        s.finish_bidding_advice(stale),
        Err(AppError::StaleCoachResult)
    );
}

/// Declarer hands whose game is played out and reviewed.
const REVIEWED_HANDS: u32 = 15;

/// 60 seeded declarer hands (#860): the pickup answer agrees with the
/// bidding advice unless one of the two calls it close or the bid reached
/// forces it, never names a game below the bid while another reaches it, and
/// the post-game review names the same choice.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_pickup_answer_fits_the_bidding_and_the_review() {
    let (mut hands, mut agreed, mut excused, mut reviewed) = (0, 0, 0, 0);
    let (mut lost, mut overbids) = (0, 0);
    let mut different = Vec::new();
    for seed in 0.. {
        // Every third hand bids on beyond its advice.
        let Some((mut s, reizen)) = at_pickup(seed, if seed % 3 == 0 { 36 } else { 18 }) else {
            continue;
        };
        let advice = advise_now(&mut s);
        let pickup = advice.pickup.expect("the pickup answer");
        hands += 1;
        lost += u32::from(pickup.lost);
        overbids += u32::from(pickup.overbids);
        if advice.hand == reizen.hand {
            agreed += 1;
        } else if advice.close.is_some()
            || reizen.close.is_some()
            || pickup.bid > reizen.limit
            || reizen.above.is_some_and(|a| pickup.bid > a.from)
            || matches!(
                advice.reason,
                HandReason::HandShort | HandReason::PickupShort
            )
        {
            excused += 1;
        } else {
            different.push((seed, pickup.bid, reizen.limit, reizen.hand, advice.hand));
        }
        // The review of the other choice names the advised one. A whole game
        // with its reviews is slow: the first hands stand for the rest.
        if hands > REVIEWED_HANDS {
            if hands == 60 {
                break;
            }
            continue;
        }
        let other = if advice.hand {
            Action::TakeSkat
        } else {
            Action::Hand
        };
        let at = s
            .export_current_recording_privileged()
            .unwrap()
            .actions
            .len();
        s.execute(Command::Act(other)).unwrap();
        loop {
            s.run_opponents();
            let view = s.view();
            let Some(&action) = view.legal_actions.first() else {
                break;
            };
            s.execute(Command::Act(action)).unwrap();
        }
        while let Some(job) = s.coach_job().or_else(|| s.coach_pre_play_job()) {
            s.finish_coach(job.run(None)).unwrap();
        }
        let review = s.view().coach.post_game.expect("a review");
        for item in review.items.iter().filter(|i| i.actions == at) {
            let Some(PrePlayAdvice::Bidding(said)) = &item.advice else {
                panic!("pickup advice behind the item");
            };
            assert_eq!(said.hand, advice.hand, "seed {seed}");
            reviewed += 1;
        }
        if hands == 60 {
            break;
        }
    }
    println!(
        "{hands} hands: {agreed} as at the Reizen, {excused} close or forced by the bid, \
         {lost} probably lost, {overbids} beyond the bid, {reviewed} listed by the review"
    );
    assert!(different.is_empty(), "{different:?}");
}
