// SPDX-License-Identifier: EUPL-1.2

//! Requested opening-lead recommendation through the application interface
//! (#720): the request lifecycle, where it is offered, that asking never
//! plays or records anything, that the bot-rule dialogue is hidden at this
//! lead, privacy in God Mode, and the shape of the serialised view.

use skat_app::coach_model::play::{PlayAdvice, PlayPlan};
use skat_app::{
    Action, Announcement, AppError, Budget, CoachLevel, CoachSettings, Command, GameType,
    LeadState, Level, Opponents, Phase, SeriesLength, Session, SessionConfig, Suit, Unavailable,
};

const SMALL: Budget = Budget {
    samples: 4,
    nodes_per_task: 20_000_000,
};

fn config(seed: u64, opponents: Opponents) -> SessionConfig {
    SessionConfig {
        seed,
        series: SeriesLength::Free,
        kontra_re: false,
        opponents,
        ..SessionConfig::default()
    }
}

/// Bids and holds as long as it can, plays Hand, announces `suit` and stops at
/// the first own opening lead of a declared suit game.
fn to_opening_lead(seed: u64, opponents: Opponents) -> Option<Session> {
    let mut s = Session::new(config(seed, opponents));
    s.set_coach_budget(SMALL);
    for _ in 0..400 {
        s.run_opponents();
        let v = s.view();
        if v.series_finished || v.can_next_game {
            return None;
        }
        if v.coach.lead_available {
            return Some(s);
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
            _ => legal.first().copied(),
        };
        s.execute(Command::Act(action.unwrap_or(legal[0]))).ok()?;
    }
    None
}

fn first(opponents: Opponents) -> Session {
    (0..80)
        .find_map(|seed| to_opening_lead(seed, opponents))
        .expect("a seeded opening lead")
}

fn answer(s: &mut Session) {
    let job = s.coach_job().expect("a coach job");
    s.finish_coach(job.run(None)).unwrap();
}

fn easy() -> Opponents {
    Opponents::Levels([Level::Easy; 2])
}

#[test]
fn the_request_computes_then_names_a_legal_card_with_a_plan_from_the_view() {
    let mut s = first(easy());
    let before = s.view();
    assert!(before.coach.lead_available);
    assert_eq!(before.coach.lead, LeadState::None);
    // Nothing is shown unasked.
    assert!(!before.coach.analysing);
    s.execute(Command::RequestLead).unwrap();
    assert_eq!(s.view().coach.lead, LeadState::Computing);
    assert!(s.view().coach.analysing);
    answer(&mut s);
    let after = s.view();
    let LeadState::Ready(advice) = &after.coach.lead else {
        panic!("{:?}", after.coach.lead)
    };
    let PlayAdvice::Recommended(r) = &**advice else {
        panic!("undecided")
    };
    assert!(after.legal_actions.contains(&Action::Play(r.card)));
    let trumpf = after.contract.unwrap().game.trumps();
    for c in &r.own_trumpf {
        assert!(after.hand.contains(c) && trumpf.contains(*c));
    }
    for c in &r.missing_trumpf {
        assert!(!after.hand.contains(c));
    }
    if r.plan == Some(PlayPlan::DrawTrumpf) {
        assert!(trumpf.contains(r.card) && !r.missing_trumpf.is_empty());
    }
    // Asking neither plays nor changes the game; the staged hints are separate.
    assert_eq!(after.legal_actions, before.legal_actions);
    assert_eq!(after.hand, before.hand);
    assert_eq!(after.coach.advice, before.coach.advice);
    // Skipping puts it away.
    s.execute(Command::SkipAdvice).unwrap();
    assert_eq!(s.view().coach.lead, LeadState::None);
    // The recommendation can be played or ignored: any legal card works and
    // the next decision carries no recommendation.
    let card = after.legal_actions[0];
    s.execute(Command::Act(card)).unwrap();
    s.run_opponents();
    assert_eq!(s.view().coach.lead, LeadState::None);
    assert!(!s.view().coach.opening_lead);
}

#[test]
fn the_bot_rule_dialogue_is_not_offered_at_this_lead() {
    let mut s = first(easy());
    assert_eq!(
        s.execute(Command::StartGuided),
        Err(AppError::GuidedUnavailable)
    );
    assert!(s.guided().is_none());
}

#[test]
fn only_an_own_card_choice_and_an_active_coach_allow_the_request() {
    let mut s = first(easy());
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::Off,
        ..CoachSettings::default()
    }))
    .unwrap();
    assert!(!s.view().coach.lead_available);
    assert_eq!(s.execute(Command::RequestLead), Err(AppError::CoachOff));
    s.execute(Command::SetCoach(CoachSettings::default()))
        .unwrap();
    let card = s.view().legal_actions[0];
    s.execute(Command::Act(card)).unwrap();
    s.run_opponents();
    // The next own card decision (#744) is offered the request too, but only
    // when it has a choice of cards.
    let v = s.view();
    let choice = v
        .legal_actions
        .iter()
        .filter(|a| matches!(a, Action::Play(_)))
        .count()
        >= 2;
    assert_eq!(v.coach.lead_available, choice);
    if choice {
        assert!(!v.coach.opening_lead);
        assert_eq!(s.execute(Command::RequestLead), Ok(Vec::new()));
        assert_eq!(s.view().coach.lead, LeadState::Computing);
    } else if !v.legal_actions.is_empty() {
        assert_eq!(
            s.execute(Command::RequestLead),
            Err(AppError::NoLeadRecommendation)
        );
    }
}

#[test]
fn a_cancelled_analysis_is_asked_again_and_a_late_result_does_not_carry_over() {
    let mut s = first(easy());
    s.execute(Command::RequestLead).unwrap();
    let job = s.coach_job().unwrap();
    let cancel = skat_app::Cancel::default();
    cancel.cancel();
    s.finish_coach(job.run(Some(&cancel))).unwrap();
    assert_eq!(
        s.view().coach.lead,
        LeadState::Unavailable(Unavailable::Cancelled)
    );
    s.execute(Command::RequestLead).unwrap();
    assert_eq!(s.view().coach.lead, LeadState::Computing);
    // A result that arrives after the move only backs the note, never the
    // next decision's recommendation.
    let late = s.coach_job().unwrap().run(None);
    let card = s.view().legal_actions[0];
    s.execute(Command::Act(card)).unwrap();
    let _ = s.finish_coach(late);
    assert_eq!(s.view().coach.lead, LeadState::None);
}

#[test]
fn differing_deals_give_differing_recommendations() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..80 {
        let Some(mut s) = to_opening_lead(seed, easy()) else {
            continue;
        };
        s.execute(Command::RequestLead).unwrap();
        answer(&mut s);
        if let LeadState::Ready(a) = s.view().coach.lead
            && let PlayAdvice::Recommended(r) = *a
        {
            seen.insert((r.card, r.plan));
        }
        if seen.len() >= 3 {
            return;
        }
    }
    panic!("too few distinct recommendations: {seen:?}");
}

#[test]
fn god_mode_marks_the_analysis_but_cites_only_own_cards() {
    let mut s = first(Opponents::GodMode);
    s.execute(Command::RequestLead).unwrap();
    let job = s.coach_job().unwrap();
    assert!(job.sees_all_cards());
    s.finish_coach(job.run(None)).unwrap();
    let view = s.view();
    let LeadState::Ready(a) = view.coach.lead else {
        panic!()
    };
    let PlayAdvice::Recommended(r) = *a else {
        panic!()
    };
    assert!(r.known);
    let trumpf = view.contract.unwrap().game.trumps();
    let own: skat_app::CardSet = r.own_trumpf.iter().copied().collect();
    let hand: skat_app::CardSet = view.hand.iter().copied().collect();
    assert_eq!(own, trumpf & hand);
}

#[test]
fn the_view_serialises_unchanged_without_a_request() {
    let s = first(easy());
    let json = serde_json::to_value(s.view().coach).unwrap();
    // The recommendation fields appear only where they apply.
    assert_eq!(json["lead_available"], true);
    assert!(json.get("lead").is_none());
    let mut other = Session::new(config(1, easy()));
    other.run_opponents();
    let json = serde_json::to_value(other.view().coach).unwrap();
    assert!(json.get("lead_available").is_none() && json.get("lead").is_none());
}
