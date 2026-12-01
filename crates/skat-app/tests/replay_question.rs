// SPDX-License-Identifier: EUPL-1.2

//! Opening a supported live question from a replayed own decision (#576).
//! The late herz fixture (human in Hinterhand of game 2) has own card
//! decisions that support the next-lead and the Abstich question.

use skat_app::*;

const SMALL: Budget = Budget {
    samples: 4,
    nodes_per_task: 2_000_000,
};

fn late(name: &str) -> GameRecording {
    let json = match name {
        "herz" => include_str!("fixtures/recordings/herz.json"),
        "grand" => include_str!("fixtures/recordings/grand.json"),
        _ => include_str!("fixtures/recordings/null.json"),
    };
    let mut r: GameRecording = serde_json::from_str(json).unwrap();
    r.context.number = 2;
    r.context.dealer = PlayerId(0);
    r
}

/// Selects the decision at `prefix`.
fn at(coach: &mut ReplayCoach, prefix: usize) {
    coach.select(coach.decisions().iter().position(|d| d.prefix == prefix));
}

const NEXT_LEAD: usize = 8;
const ABSTICH: usize = 30;

#[test]
fn supported_decisions_offer_a_kind_and_unsupported_ones_nothing() {
    let mut coach = ReplayCoach::open(&late("herz"), SMALL).unwrap();
    let mut offers = Vec::new();
    for i in 0..coach.decisions().len() {
        coach.select(Some(i));
        let view = coach.view();
        offers.push((coach.decisions()[i].prefix, view.question_offer));
        assert!(view.question.is_none(), "nothing opens by itself");
        if view.question_offer.is_none() {
            assert!(
                !coach.open_question(),
                "unsupported decisions offer nothing"
            );
            assert!(coach.view().question.is_none());
        }
    }
    let kind = |p: usize| offers.iter().find(|o| o.0 == p).unwrap().1;
    assert_eq!(kind(NEXT_LEAD), Some(LiveKind::NextLead));
    assert_eq!(kind(ABSTICH), Some(LiveKind::Abstich));
    // Bidding and unsupported plays offer nothing.
    assert!(offers.iter().filter(|o| o.1.is_none()).count() >= 5);
    // A Hand Ouvert contract shows the declarer's cards: never supported.
    for name in ["grand", "null"] {
        let mut c = ReplayCoach::open(&late(name), SMALL).unwrap();
        for i in 0..c.decisions().len() {
            c.select(Some(i));
            assert_eq!(c.view().question_offer, None, "{name}");
        }
    }
}

#[test]
fn no_evidence_before_the_attempt_and_the_same_settlement_as_live() {
    let mut coach = ReplayCoach::open(&late("herz"), SMALL).unwrap();
    at(&mut coach, ABSTICH);
    assert!(coach.open_question());
    let q = coach.view().question.unwrap();
    assert_eq!(q.kind, LiveKind::Abstich);
    assert_eq!(q.response, None);
    assert!(!q.assisted);
    assert_eq!(
        q.evidence,
        LiveEvidence::default(),
        "no answer before the attempt"
    );
    let id = q.id;
    assert_eq!((id.lineage, id.game, id.actions), (0, 2, ABSTICH));
    assert_eq!(
        Some(Action::Play(id.card)),
        Some(coach.decisions()[coach.view().selected.unwrap()].action)
    );
    // An answer the question does not accept changes nothing.
    assert!(
        !coach.respond_question(LiveAbstichAction::Answer(FocusAnswer::NextLead(
            skat_analysis::mechanism::NextLead {
                leader: Seat::Vorhand,
                declarer_position: 1
            }
        )))
    );
    assert_eq!(coach.view().question.unwrap().response, None);
    assert!(coach.respond_question(LiveAbstichAction::Answer(FocusAnswer::Possible)));
    let q = coach.view().question.unwrap();
    assert!(q.response.is_some());
    assert!(q.evidence.abstich.is_some() || q.evidence.absence.is_some());
    assert!(
        !coach.respond_question(LiveAbstichAction::Skip),
        "settled once"
    );
}

#[test]
fn help_and_skip_close_and_reopen() {
    let mut coach = ReplayCoach::open(&late("herz"), SMALL).unwrap();
    at(&mut coach, NEXT_LEAD);
    assert!(
        !coach.respond_question(LiveAbstichAction::Help),
        "not open yet"
    );
    assert!(coach.open_question());
    assert!(coach.respond_question(LiveAbstichAction::Help));
    let q = coach.view().question.unwrap();
    assert!(q.assisted && q.evidence.next_lead.is_some());
    assert!(coach.respond_question(LiveAbstichAction::Close));
    assert!(coach.view().question.is_none());
    assert!(coach.view().question_offer.is_some());
    assert!(!coach.respond_question(LiveAbstichAction::Skip), "closed");
    assert!(coach.open_question());
    assert!(coach.view().question.unwrap().assisted, "settlement stays");
    // Skipping unanswered shows the response only.
    at(&mut coach, ABSTICH);
    assert!(coach.open_question());
    assert!(coach.respond_question(LiveAbstichAction::Skip));
    let q = coach.view().question.unwrap();
    assert_eq!(q.response, Some(MechanismResponse::Skipped));
    // Selecting another decision drops the question.
    at(&mut coach, NEXT_LEAD);
    assert!(coach.view().question.is_none());
}

#[test]
fn opening_answering_and_closing_leave_recording_session_and_history_unchanged() {
    let recording = late("herz");
    let bytes = serde_json::to_vec(&recording).unwrap();
    let live = Session::new(SessionConfig {
        seed: 3,
        ..SessionConfig::default()
    });
    let before = live.view();
    let history = LearningHistory::default();
    let history_before = serde_json::to_string(&history).unwrap();
    let mut coach = ReplayCoach::open(&recording, SMALL).unwrap();
    let comment_view = |c: &ReplayCoach| {
        let mut v = c.view();
        (v.question, v.question_offer) = (None, None);
        v
    };
    at(&mut coach, ABSTICH);
    let plain = comment_view(&coach);
    coach.open_question();
    coach.respond_question(LiveAbstichAction::Answer(FocusAnswer::Certain));
    coach.respond_question(LiveAbstichAction::Close);
    assert_eq!(comment_view(&coach), plain);
    assert_eq!(serde_json::to_vec(coach.recording()).unwrap(), bytes);
    assert_eq!(live.view(), before);
    assert_eq!(serde_json::to_string(&history).unwrap(), history_before);
    assert!(history.live_abstich_entries().is_empty());
}

#[test]
fn open_display_and_god_mode_recordings_use_the_closed_view() {
    let base = late("herz");
    let reference = {
        let mut c = ReplayCoach::open(&base, SMALL).unwrap();
        at(&mut c, ABSTICH);
        c.open_question();
        c.respond_question(LiveAbstichAction::Help);
        c.view().question.unwrap()
    };
    for (display, opponents) in [
        (TableDisplay::Open, base.context.session.opponents),
        (TableDisplay::Closed, Opponents::GodMode),
        (TableDisplay::Open, Opponents::GodMode),
    ] {
        let mut r = base.clone();
        r.context.session.display = display;
        r.context.session.opponents = opponents;
        let mut c = ReplayCoach::open(&r, SMALL).unwrap();
        at(&mut c, ABSTICH);
        assert!(c.open_question());
        c.respond_question(LiveAbstichAction::Help);
        assert_eq!(c.view().question.unwrap(), reference);
    }
}
