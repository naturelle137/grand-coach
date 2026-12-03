// SPDX-License-Identifier: EUPL-1.2

//! Fresh side-Ass positions offered after the catalogue session (#587):
//! never forced, own history and denominators, reopenable entries.
use skat_app::practice_catalogue::PracticeFamily as F;
use skat_app::{
    AssistanceLevel as A, FocusAction, FocusAnswer as R, FocusCommand as C, LearningError,
    LearningFileError, LearningHistory, TrainingSession, focus_expected,
};
use skat_core::GameType;

fn catalogue(h: &mut LearningHistory) -> TrainingSession {
    TrainingSession::catalogue(F::SideCardVulnerability, A::AnswerBeforeReveal, h, true).unwrap()
}
fn roundtrip(h: &LearningHistory) -> Result<LearningHistory, LearningFileError> {
    LearningHistory::read_local(serde_json::to_vec(h).unwrap().as_slice())
}

#[test]
fn offered_only_after_a_settled_side_ass_session_and_never_forced() {
    let mut h = LearningHistory::new();
    let mut s = catalogue(&mut h);
    let before = h.clone();
    assert_eq!(
        s.fresh_position(&mut h).err(),
        Some(LearningError::InvalidContext)
    );
    assert_eq!(h, before, "a refused offer changes nothing");
    s.execute_focus(C::Answer(R::Possible), &mut h, true)
        .unwrap();
    let fresh = s.fresh_position(&mut h).unwrap();
    // The catalogue session is untouched and can go on.
    s.execute_focus(C::Next, &mut h, true).unwrap();
    // Offering from a fresh session is refused.
    assert!(fresh.fresh_position(&mut h).is_err());
    let other = TrainingSession::catalogue(F::RemainingTrumpf, A::AnswerBeforeReveal, &mut h, true)
        .unwrap();
    assert!(other.fresh_position(&mut h).is_err());
    drop(fresh.focus_view().unwrap());
}

#[test]
fn fresh_trump_is_one_the_catalogue_did_not_use_and_feedback_is_exact() {
    let mut h = LearningHistory::new();
    let mut s = catalogue(&mut h);
    s.execute_focus(C::Skip, &mut h, true).unwrap();
    let mut fresh = s.fresh_position(&mut h).unwrap();
    let view = fresh.focus_view().unwrap();
    let source = view.fresh.expect("fresh source");
    let suit = source.trump.expect("one Farbspiel");
    let used: Vec<_> = (0..4)
        .filter_map(|i| {
            let mut probe = LearningHistory::new();
            let mut t = catalogue(&mut probe);
            for _ in 0..i {
                t.execute_focus(C::Skip, &mut probe, true).unwrap();
                t.execute_focus(C::Next, &mut probe, true).unwrap();
            }
            match t.focus_view()?.position.contract?.game {
                GameType::Farbe(s) => Some(s),
                _ => None,
            }
        })
        .collect();
    assert!(!used.contains(&suit), "{suit:?} was used by the catalogue");
    assert_eq!(
        view.position.contract.map(|c| c.game),
        Some(GameType::Farbe(suit))
    );
    assert!(view.feedback.is_none() && !view.entry.eligible);
    // Unaided answer scores against the same exact feedback as the catalogue.
    let expected = {
        let mut probe = h.clone();
        let mut t = fresh.clone();
        t.execute_focus(C::Skip, &mut probe, true).unwrap();
        focus_expected(&t.focus_view().unwrap().feedback.unwrap()).unwrap()
    };
    fresh
        .execute_focus(C::Answer(expected), &mut h, true)
        .unwrap();
    let done = fresh.focus_view().unwrap();
    assert_eq!(done.entry.correct(), Some(true));
    assert!(done.settled && done.feedback.is_some());
    assert!(!done.entry.unseen_correct(), "fresh never counts as unseen");
}

#[test]
fn fresh_entries_have_their_own_history_and_reopen() {
    let mut h = LearningHistory::new();
    let mut s = catalogue(&mut h);
    s.execute_focus(C::Skip, &mut h, true).unwrap();
    let catalogue_entries = h.focus_entries().to_vec();
    let mut fresh = s.fresh_position(&mut h).unwrap();
    fresh.execute_focus(C::Help, &mut h, true).unwrap();
    fresh.execute_focus(C::Skip, &mut h, true).unwrap();
    assert_eq!(
        h.focus_entries(),
        catalogue_entries,
        "no catalogue exposure"
    );
    assert_eq!(h.fresh_entries().len(), 3);
    let first = h.fresh_entries()[0].clone();
    let position = first.source.reopen().expect("entry reopens");
    assert_eq!(position.position().question(), first.entry.question);
    // Retry repeats the same position, Next moves on to another seed.
    fresh.execute_focus(C::Retry, &mut h, true).unwrap();
    assert_eq!(fresh.focus_view().unwrap().fresh, Some(first.source));
    fresh.execute_focus(C::Skip, &mut h, true).unwrap();
    fresh.execute_focus(C::Next, &mut h, true).unwrap();
    assert_ne!(fresh.focus_view().unwrap().fresh, Some(first.source));
    // The history survives a round trip; the unseen count ignores fresh.
    let back = roundtrip(&h).unwrap();
    assert_eq!(back.fresh_entries(), h.fresh_entries());
    assert!(matches!(
        h.fresh_entries()[1].entry.action,
        FocusAction::Help
    ));
}

#[test]
fn tampered_or_unsupported_fresh_entries_are_refused_on_load() {
    let mut h = LearningHistory::new();
    let mut s = catalogue(&mut h);
    s.execute_focus(C::Skip, &mut h, true).unwrap();
    let mut fresh = s.fresh_position(&mut h).unwrap();
    fresh.execute_focus(C::Skip, &mut h, true).unwrap();
    let good = serde_json::to_value(&h).unwrap();
    assert_eq!(good["format"], skat_app::LEARNING_FORMAT);
    for edit in [
        |v: &mut serde_json::Value| v["fresh"][0]["source"]["revision"] = 99.into(),
        |v: &mut serde_json::Value| v["fresh"][1]["entry"]["eligible"] = true.into(),
        |v: &mut serde_json::Value| v["fresh"][1]["source"]["seed"] = 1.into(),
        |v: &mut serde_json::Value| v["fresh"][0]["entry"]["task"]["id"] = "x".into(),
        |v: &mut serde_json::Value| v["format"] = 14.into(),
    ] {
        let mut v = good.clone();
        edit(&mut v);
        assert!(LearningHistory::read_local(serde_json::to_vec(&v).unwrap().as_slice()).is_err());
    }
    // Format-15 side-Ass entries predate the family field.
    let mut legacy = good.clone();
    for entry in legacy["fresh"].as_array_mut().unwrap() {
        entry["source"].as_object_mut().unwrap().remove("family");
    }
    assert_eq!(roundtrip_value(legacy).unwrap(), h);
    // An older file without fresh entries migrates unchanged.
    let old = LearningHistory::new();
    let mut o = serde_json::to_value(&old).unwrap();
    o["format"] = 14.into();
    assert_eq!(roundtrip_value(o).unwrap(), old);
}

fn roundtrip_value(v: serde_json::Value) -> Result<LearningHistory, LearningFileError> {
    LearningHistory::read_local(serde_json::to_vec(&v).unwrap().as_slice())
}

#[test]
fn fresh_families_keep_separate_reopenable_history_and_exact_feedback() {
    let mut history = LearningHistory::new();
    for family in [
        F::OpposingTrumpf,
        F::TrumpfStanding,
        F::AugenTarget,
        F::TrumpfRange,
        F::PublicReading,
        F::TrickSafety,
        F::PartnerLead,
    ] {
        let mut catalogue =
            TrainingSession::catalogue(family, A::AnswerBeforeReveal, &mut history, true).unwrap();
        assert!(catalogue.fresh_position(&mut history).is_err());
        catalogue
            .execute_focus(C::Skip, &mut history, true)
            .unwrap();
        let mut fresh = catalogue.fresh_position(&mut history).unwrap();
        let view = fresh.focus_view().unwrap();
        assert_eq!(view.family, family);
        let source = view.fresh.unwrap();
        assert_eq!(source.family, family);
        assert_eq!(
            source.reopen().unwrap().position().question(),
            view.entry.question
        );
        let mut probe = fresh.clone();
        let mut copied = history.clone();
        probe.execute_focus(C::Skip, &mut copied, true).unwrap();
        let expected = focus_expected(&probe.focus_view().unwrap().feedback.unwrap()).unwrap();
        fresh
            .execute_focus(C::Answer(expected), &mut history, true)
            .unwrap();
        assert_eq!(fresh.focus_view().unwrap().entry.correct(), Some(true));
        fresh.execute_focus(C::Next, &mut history, true).unwrap();
        assert_ne!(fresh.focus_view().unwrap().fresh.unwrap(), source);
        // A helped answer gets the same exact feedback of its own position.
        let source = fresh.focus_view().unwrap().fresh.unwrap();
        let feedback = source.reopen().unwrap().position().feedback();
        fresh.execute_focus(C::Help, &mut history, true).unwrap();
        let expected = focus_expected(&feedback).unwrap();
        fresh
            .execute_focus(C::Answer(expected), &mut history, true)
            .unwrap();
        let done = fresh.focus_view().unwrap();
        assert_eq!(done.feedback, Some(feedback));
        assert_eq!(done.entry.correct(), Some(true));
        assert!(done.entry.assisted && !done.entry.eligible);
    }
    let restored = roundtrip(&history).unwrap();
    assert_eq!(restored.fresh_entries(), history.fresh_entries());
    // The first four families were written from format 16 on, public reading,
    // trick safety and partner lead from format 18 on, never before.
    let mut value = serde_json::to_value(&history).unwrap();
    value["format"] = 17.into();
    assert!(roundtrip_value(value.clone()).is_err());
    value["fresh"].as_array_mut().unwrap().retain(|e| {
        !["PublicReading", "TrickSafety", "PartnerLead"]
            .contains(&e["source"]["family"].as_str().unwrap())
    });
    value["format"] = 16.into();
    assert!(roundtrip_value(value.clone()).is_ok());
    value["format"] = 15.into();
    assert!(roundtrip_value(value).is_err());
    for family in [
        F::OpposingTrumpf,
        F::TrumpfStanding,
        F::AugenTarget,
        F::TrumpfRange,
        F::PublicReading,
        F::TrickSafety,
        F::PartnerLead,
    ] {
        assert_eq!(
            restored
                .fresh_entries()
                .iter()
                .filter(|e| e.source.family == family
                    && matches!(e.entry.action, FocusAction::Presented))
                .count(),
            2
        );
    }
}
