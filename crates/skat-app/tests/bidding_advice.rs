// SPDX-License-Identifier: EUPL-1.2

//! On-request bidding advice through the application interface (#731): the
//! request, the job, a stale or cancelled result, and that nothing changes
//! the game.

use skat_app::coach_model::bidding::HandReason;
use skat_app::{
    AppError, BiddingAdviceView, Cancel, Command, Level, Opponents, Phase, SeriesLength, Session,
    SessionConfig, Unavailable,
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
fn the_advice_is_only_offered_at_a_bidding_decision() {
    let mut s = at_bidding(4);
    // Leave the bidding by taking the first legal action until the phase changes.
    while s.view().phase == Phase::Reizen {
        let view = s.view();
        if view.legal_actions.is_empty() {
            s.run_opponents();
        } else {
            s.execute(Command::Act(view.legal_actions[0])).unwrap();
        }
    }
    if !s.view().legal_actions.is_empty() {
        assert_eq!(
            s.execute(Command::RequestBiddingAdvice),
            Err(AppError::NotBidding)
        );
    }
}
