// SPDX-License-Identifier: EUPL-1.2

//! On-request declaration advice at the Ansage through the application
//! interface (#741): the request, the job, the shown advice and that nothing
//! is announced.

use skat_app::{
    Action, AppError, BiddingAdviceView, Command, Level, Opponents, Phase, SeriesLength, Session,
    SessionConfig,
};

fn session(seed: u64) -> Session {
    Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(6),
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    })
}

/// A session at the human's first Ansage decision.
fn at_ansage(seed: u64) -> Session {
    let mut s = session(seed);
    for _ in 0..2000 {
        s.run_opponents();
        let view = s.view();
        if view.phase == Phase::Ansage && !view.legal_actions.is_empty() {
            return s;
        }
        if view.legal_actions.is_empty() {
            if !view.opponent_to_move {
                s.execute(Command::NextGame).unwrap();
            }
            continue;
        }
        // Bid, pick up and discard (never pass or play Hand) to get declared.
        let action = view
            .legal_actions
            .iter()
            .find(|a| !matches!(a, Action::Pass | Action::Hand))
            .copied()
            .unwrap_or(view.legal_actions[0]);
        s.execute(Command::Act(action)).unwrap();
    }
    panic!("no Ansage reached");
}

#[test]
fn the_declaration_is_asked_for_computed_and_shown() {
    let mut s = at_ansage(1);
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::None);
    assert!(s.bidding_advice_job().is_none());
    s.execute(Command::RequestDeclarationAdvice).unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::Computing);
    let before = s.view().legal_actions;
    let job = s.bidding_advice_job().expect("due");
    s.finish_bidding_advice(job.run(None)).unwrap();
    let BiddingAdviceView::Declaration(advice) = s.view().bidding_advice else {
        panic!("declaration advice expected");
    };
    assert!(advice.samples > 0);
    assert!(
        before.contains(&Action::Announce(advice.announcement)),
        "the advised announcement is legal"
    );
    // Nothing was announced, and a new decision drops the advice.
    assert_eq!(s.view().phase, Phase::Ansage);
    assert_eq!(s.view().legal_actions, before);
    s.execute(Command::Act(Action::Announce(advice.announcement)))
        .unwrap();
    assert_eq!(s.view().bidding_advice, BiddingAdviceView::None);
}

#[test]
fn the_declaration_is_only_offered_at_the_ansage() {
    let mut s = session(2);
    s.run_opponents();
    assert_ne!(s.view().phase, Phase::Ansage);
    let asked = s.execute(Command::RequestDeclarationAdvice);
    assert!(
        matches!(asked, Err(AppError::NotAnnouncing | AppError::NoDecision)),
        "{asked:?}"
    );
}
