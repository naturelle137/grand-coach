// SPDX-License-Identifier: EUPL-1.2

//! Fresh positions of the Null declarer, partner overtaking, Augen balance,
//! next lead and Drücken themes (#642) through the session of #587.
use skat_app::practice_catalogue::{PracticeFamily as F, PracticeFeedback};
use skat_app::{
    AssistanceLevel as A, FocusAction, FocusCommand as C, LearningError, LearningHistory,
    TrainingSession, focus_expected,
};

const THEMES: [(F, &str); 9] = [
    (F::NullOvertaking, "fresh-null-overtaking"),
    (F::PartnerOvertaking, "fresh-partner-overtaking"),
    (F::AugenBalance, "fresh-augen-balance"),
    (F::NextLead, "fresh-next-lead"),
    (F::Druecken, "fresh-druecken"),
    (F::NullDefender, "fresh-null-defender"),
    (F::NullExposure, "fresh-null-exposure"),
    (F::TrickNews, "fresh-trick-news"),
    (F::FollowSuit, "fresh-follow-suit"),
];

fn settled(family: F, h: &mut LearningHistory) -> TrainingSession {
    let mut s = TrainingSession::catalogue(family, A::AnswerBeforeReveal, h, true).unwrap();
    assert!(!s.focus_view().unwrap().fresh_offer);
    let before = h.clone();
    assert_eq!(
        s.fresh_position(h).err(),
        Some(LearningError::InvalidContext)
    );
    assert_eq!(*h, before, "a refused offer changes nothing");
    s.execute_focus(C::Skip, h, true).unwrap();
    assert!(s.focus_view().unwrap().fresh_offer);
    s
}

fn feedback(s: &TrainingSession) -> PracticeFeedback {
    s.focus_view().unwrap().feedback.expect("revealed")
}

fn load(v: &serde_json::Value) -> Option<LearningHistory> {
    LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice()).ok()
}

#[test]
fn each_theme_gives_exact_feedback_unaided_and_helped() {
    let mut h = LearningHistory::new();
    for (family, task) in THEMES {
        let catalogue = settled(family, &mut h);
        let focus = h.focus_entries().to_vec();
        let mut s = catalogue.fresh_position(&mut h).unwrap();
        let view = s.focus_view().unwrap();
        let source = view.fresh.expect("fresh");
        assert_eq!((view.family, source.family), (family, family));
        assert_eq!(view.entry.task.id, task);
        assert!(view.feedback.is_none() && !view.entry.eligible && !view.fresh_offer);
        let reopened = source.reopen().expect("reopens");
        assert_eq!(reopened.position().question(), view.entry.question);
        assert_eq!(reopened.position().view(), &view.position);
        let exact = reopened.position().feedback();
        let expected = focus_expected(&exact).expect("supported question");
        // Unaided answer.
        s.execute_focus(C::Answer(expected), &mut h, true).unwrap();
        assert_eq!(feedback(&s), exact);
        let done = s.focus_view().unwrap();
        assert_eq!(done.entry.correct(), Some(true));
        assert!(!done.entry.assisted && !done.entry.unseen_correct() && !done.fresh_offer);
        // Helped answer on the same position.
        s.execute_focus(C::Retry, &mut h, true).unwrap();
        s.execute_focus(C::Help, &mut h, true).unwrap();
        assert_eq!(feedback(&s), exact);
        s.execute_focus(C::Answer(expected), &mut h, true).unwrap();
        assert!(s.focus_view().unwrap().entry.assisted);
        // Next is another deal of the same family.
        s.execute_focus(C::Next, &mut h, true).unwrap();
        let next = s.focus_view().unwrap().fresh.unwrap();
        assert!(next.family == family && next.seed > source.seed);
        assert_eq!(h.focus_entries(), focus, "no catalogue exposure");
    }
    // Entries stay separated by family, survive a round trip and reopen.
    let value = serde_json::to_value(&h).unwrap();
    let back = load(&value).expect("loads");
    assert_eq!(back.fresh_entries(), h.fresh_entries());
    for (family, task) in THEMES {
        let own: Vec<_> = back
            .fresh_entries()
            .iter()
            .filter(|e| e.source.family == family)
            .collect();
        // Presented, answer; retry presented, help, answer; next presented.
        assert_eq!(own.len(), 6, "{family:?}");
        assert!(own.iter().all(|e| e.entry.task.id == task));
        assert!(matches!(own[3].entry.action, FocusAction::Help));
        assert_eq!(
            own[0].source.reopen().unwrap().position().question(),
            own[0].entry.question
        );
    }
    // Format 15 knows only side-Ass entries; a swapped family is refused.
    let mut old = value.clone();
    old["format"] = 15.into();
    assert!(load(&old).is_none());
    let mut swapped = value.clone();
    swapped["fresh"][0]["source"]["family"] = "NextLead".into();
    assert!(load(&swapped).is_none());
}

#[test]
fn a_format_15_side_ass_history_migrates_without_loss() {
    let mut h = LearningHistory::new();
    let mut s = settled(F::SideCardVulnerability, &mut h)
        .fresh_position(&mut h)
        .unwrap();
    s.execute_focus(C::Skip, &mut h, true).unwrap();
    let mut v = serde_json::to_value(&h).unwrap();
    assert!(
        v["fresh"][0]["source"].get("family").is_none(),
        "side-Ass entries keep their stored form"
    );
    v["format"] = 15.into();
    assert_eq!(load(&v).expect("migrates"), h);
}

/// A seed's meaning is stored history: a changed position needs a new
/// `FRESH_REVISION`.
#[test]
fn first_position_of_each_theme_is_pinned() {
    let questions: Vec<String> = THEMES
        .iter()
        .map(|&(family, _)| {
            let mut h = LearningHistory::new();
            let s = settled(family, &mut h).fresh_position(&mut h).unwrap();
            let view = s.focus_view().unwrap();
            assert_eq!(view.fresh.unwrap().seed, 7000);
            serde_json::to_string(&view.entry.question).unwrap()
        })
        .collect();
    assert_eq!(&questions[..5], PINNED);
    assert_eq!(&questions[5..], NEW_PINNED);
}

const NEW_PINNED: [&str; 4] = [
    r#"{"NullStay":{"action":{"Play":11}}}"#,
    r#"{"NullExposure":{"suit":"Herz"}}"#,
    r#"{"TrickNews":{"completed":8}}"#,
    r#"{"FollowSuit":{"suit":"Karo","seat":"Vorhand"}}"#,
];

const PINNED: [&str; 5] = [
    r#"{"NullOvertake":{"action":{"Play":1}}}"#,
    r#"{"Consequence":{"action":{"Play":8},"kind":"Overtake"}}"#,
    r#"{"Balance":{"action":{"Play":2},"target":"DefendersTo31"}}"#,
    r#"{"NextLead":{"action":{"Play":22}}}"#,
    r#"{"Discard":{"action":{"Discard":8200},"game":{"Farbe":"Pik"},"fact":"OpenSuits"}}"#,
];
