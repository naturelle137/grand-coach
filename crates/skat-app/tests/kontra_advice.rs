// SPDX-License-Identifier: EUPL-1.2

//! Requested Kontra and Re advice through the application interface (#754):
//! the request lifecycle, that asking never says Kontra or plays anything, the
//! advice names own cards of the permitted view, and the serialised shape.

use skat_app::coach_model::kontra::KontraCall;
use skat_app::{
    Action, Announcement, AppError, Budget, CoachLevel, CoachSettings, Command, GameType,
    KontraState, Level, Opponents, Phase, SeriesLength, Session, SessionConfig, Suit,
};

const SMALL: Budget = Budget {
    samples: 3,
    nodes_per_task: 20_000_000,
};

fn config(seed: u64) -> SessionConfig {
    SessionConfig {
        seed,
        series: SeriesLength::Free,
        kontra_re: true,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    }
}

/// Plays on (every seat bids once so Kontra is allowed) until the human has a
/// Kontra or Re decision.
fn to_kontra(seed: u64) -> Option<Session> {
    let mut s = Session::new(config(seed));
    s.set_coach_budget(SMALL);
    for _ in 0..500 {
        s.run_opponents();
        let v = s.view();
        if v.series_finished {
            return None;
        }
        if v.coach.kontra_available {
            return Some(s);
        }
        if v.can_next_game {
            s.execute(Command::NextGame).ok()?;
            continue;
        }
        if v.legal_actions.is_empty() {
            continue;
        }
        let legal = &v.legal_actions;
        let pick = |f: &dyn Fn(&Action) -> bool| legal.iter().copied().find(|a| f(a));
        let action = match v.phase {
            Phase::Reizen => pick(&|a| matches!(a, Action::Hold | Action::Bid(18)))
                .or_else(|| pick(&|a| matches!(a, Action::Pass))),
            Phase::SkatAufnahme => pick(&|a| matches!(a, Action::Hand)),
            Phase::Ansage => Some(Action::Announce(Announcement::plain(GameType::Farbe(
                Suit::ALL[(seed % 4) as usize],
            )))),
            _ => legal.iter().copied().find(|a| matches!(a, Action::Play(_))),
        };
        s.execute(Command::Act(action.unwrap_or(legal[0]))).ok()?;
    }
    None
}

fn first() -> Session {
    (0..80)
        .find_map(to_kontra)
        .expect("a seeded Kontra or Re decision")
}

#[test]
fn the_request_computes_then_names_cards_and_a_reason_and_says_nothing() {
    let mut s = first();
    let before = s.view();
    assert_eq!(before.coach.kontra, KontraState::None);
    assert!(!before.coach.analysing);
    s.execute(Command::RequestKontraAdvice).unwrap();
    assert_eq!(s.view().coach.kontra, KontraState::Computing);
    let job = s.coach_job().expect("a coach job");
    s.finish_coach(job.run(None)).unwrap();
    let after = s.view();
    let KontraState::Ready(a) = &after.coach.kontra else {
        panic!("{:?}", after.coach.kontra)
    };
    let c = &a.cards;
    let named: Vec<_> = c
        .trumpf
        .iter()
        .chain(&c.heavy)
        .chain(&c.null)
        .chain(&c.strongest)
        .collect();
    assert!(!named.is_empty() && named.iter().all(|k| after.hand.contains(*k)));
    assert_eq!(
        a.call == KontraCall::Re,
        after.legal_actions.contains(&Action::Re)
    );
    // Asking neither calls nor plays.
    assert_eq!(after.legal_actions, before.legal_actions);
    assert_eq!(after.kontra, before.kontra);
    // Skipping puts it away; acting drops it.
    s.execute(Command::SkipAdvice).unwrap();
    assert_eq!(s.view().coach.kontra, KontraState::None);
    let json = serde_json::to_value(&after.coach).unwrap();
    assert_eq!(json["kontra_available"], true);
    assert!(json["kontra"]["Ready"]["declarer_percent"].is_number());
}

#[test]
fn it_is_only_offered_at_a_kontra_or_re_decision_with_the_coach_on() {
    let mut s = first();
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::Off,
        ..CoachSettings::default()
    }))
    .unwrap();
    assert!(!s.view().coach.kontra_available);
    assert_eq!(
        s.execute(Command::RequestKontraAdvice),
        Err(AppError::CoachOff)
    );
    // At a decision without Kontra the request is refused.
    let mut plain = Session::new(config(1));
    plain.run_opponents();
    assert!(!plain.view().coach.kontra_available);
    assert!(matches!(
        plain.execute(Command::RequestKontraAdvice),
        Err(AppError::NoDecision | AppError::NoKontraDecision)
    ));
}
