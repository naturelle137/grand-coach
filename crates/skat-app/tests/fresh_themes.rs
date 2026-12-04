// SPDX-License-Identifier: EUPL-1.2

//! Fresh positions of the Null declarer, partner overtaking, Augen balance,
//! next lead and Drücken themes (#642) and of the Null defender, Null suit
//! exposure, trick-news and follow-suit themes (#654), of the remaining-Trumpf
//! and proven-void themes (#681) and of the hand-structure and game-value
//! themes (#679) through the session of #587; the pinned first
//! positions also cover the themes of #655.
use skat_app::practice_catalogue::{PracticeFamily as F, PracticeFeedback};
use skat_app::{
    AssistanceLevel as A, FocusAction, FocusCommand as C, LearningError, LearningHistory,
    TrainingSession, focus_expected,
};

const THEMES: [(F, &str); 11] = [
    (F::NullOvertaking, "fresh-null-overtaking"),
    (F::PartnerOvertaking, "fresh-partner-overtaking"),
    (F::AugenBalance, "fresh-augen-balance"),
    (F::NextLead, "fresh-next-lead"),
    (F::Druecken, "fresh-druecken"),
    (F::NullDefender, "fresh-null-defender"),
    (F::NullExposure, "fresh-null-exposure"),
    (F::TrickNews, "fresh-trick-news"),
    (F::FollowSuit, "fresh-follow-suit"),
    (F::HandStructure, "fresh-hand-structure"),
    (F::GameValue, "fresh-game-value"),
];

const COUNTING: [(F, &str); 2] = [
    (F::RemainingTrumpf, "fresh-remaining-trumpf"),
    (F::ProvenVoid, "fresh-proven-void"),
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
    // Formats 15 and 16 know none of these families; a swapped one is refused.
    for format in [15, 16] {
        let mut old = value.clone();
        old["format"] = format.into();
        assert!(load(&old).is_none());
    }
    // Formats 17 and 18 read the #642 families, but not those of format 19
    // or 32.
    for (families, loads) in [(&THEMES[..5], true), (&THEMES[5..], false)] {
        for &(family, _) in families {
            let mut h = LearningHistory::new();
            settled(family, &mut h).fresh_position(&mut h).unwrap();
            let mut old = serde_json::to_value(&h).unwrap();
            for format in [17, 18] {
                old["format"] = format.into();
                assert_eq!(load(&old), loads.then(|| h.clone()), "{family:?}");
            }
        }
    }
    let mut swapped = value.clone();
    swapped["fresh"][0]["source"]["family"] = "NextLead".into();
    assert!(load(&swapped).is_none());
}

#[test]
fn counting_themes_give_exact_feedback_and_migrate() {
    for (family, task) in COUNTING {
        let mut h = LearningHistory::new();
        let catalogue = settled(family, &mut h);
        let focus = h.focus_entries().to_vec();
        let mut s = catalogue.fresh_position(&mut h).unwrap();
        let view = s.focus_view().unwrap();
        let source = view.fresh.expect("fresh");
        assert_eq!((view.family, source.family), (family, family));
        assert_eq!(view.entry.task.id, task);
        assert!(view.feedback.is_none() && !view.entry.eligible && !view.fresh_offer);
        let reopened = source.reopen().expect("reopens");
        assert_eq!(reopened.position().view(), &view.position);
        let exact = reopened.position().feedback();
        let expected = focus_expected(&exact).expect("supported question");
        s.execute_focus(C::Answer(expected), &mut h, true).unwrap();
        assert_eq!(feedback(&s), exact);
        assert_eq!(s.focus_view().unwrap().entry.correct(), Some(true));
        s.execute_focus(C::Retry, &mut h, true).unwrap();
        s.execute_focus(C::Help, &mut h, true).unwrap();
        assert_eq!(feedback(&s), exact);
        s.execute_focus(C::Answer(expected), &mut h, true).unwrap();
        assert!(s.focus_view().unwrap().entry.assisted);
        s.execute_focus(C::Next, &mut h, true).unwrap();
        let next = s.focus_view().unwrap().fresh.unwrap();
        assert!(next.family == family && next.seed > source.seed);
        assert_eq!(h.focus_entries(), focus, "no catalogue exposure");

        let value = serde_json::to_value(&h).unwrap();
        assert_eq!(load(&value).expect("loads"), h);
        for format in [15, 29] {
            let mut old = value.clone();
            old["format"] = format.into();
            assert!(load(&old).is_none(), "{family:?} in format {format}");
        }
        // The previous format without such entries migrates without loss.
        let mut h = LearningHistory::new();
        settled(family, &mut h);
        let mut old = serde_json::to_value(&h).unwrap();
        old["format"] = 29.into();
        assert_eq!(load(&old).expect("migrates"), h);
    }
}

#[test]
fn older_side_ass_histories_migrate_without_loss() {
    let mut h = LearningHistory::new();
    let mut s = settled(F::SideCardVulnerability, &mut h)
        .fresh_position(&mut h)
        .unwrap();
    s.execute_focus(C::Skip, &mut h, true).unwrap();
    let mut v = serde_json::to_value(&h).unwrap();
    v["format"] = 16.into();
    assert_eq!(load(&v).expect("migrates"), h);
    // Format 15 stored side-Ass sources without a family.
    v["format"] = 15.into();
    for entry in v["fresh"].as_array_mut().unwrap() {
        entry["source"].as_object_mut().unwrap().remove("family");
    }
    assert_eq!(load(&v).expect("migrates"), h);
}

/// A seed's meaning is stored history: a changed position needs a new
/// `FRESH_REVISION`.
#[test]
fn first_position_of_each_theme_is_pinned() {
    let questions: Vec<String> = THEMES
        .map(|(family, _)| family)
        .into_iter()
        .chain([F::PublicReading, F::TrickSafety, F::PartnerLead])
        .chain(COUNTING.map(|(family, _)| family))
        .map(|family| {
            let mut h = LearningHistory::new();
            let s = settled(family, &mut h).fresh_position(&mut h).unwrap();
            let view = s.focus_view().unwrap();
            assert_eq!(view.fresh.unwrap().seed, 7000);
            serde_json::to_string(&view.entry.question).unwrap()
        })
        .collect();
    assert_eq!(&questions[..5], PINNED);
    assert_eq!(&questions[5..9], NEW_PINNED);
    assert_eq!(&questions[9..11], FORMAT_31_PINNED);
    assert_eq!(&questions[11..14], FORMAT_20_PINNED);
    assert_eq!(&questions[14..], COUNTING_PINNED);
}

const FORMAT_31_PINNED: [&str; 2] = [
    r#"{"Structure":{"game":{"Farbe":"Pik"},"fact":"Trumpf"}}"#,
    r#"{"LowestValue":{"game":{"Farbe":"Kreuz"}}}"#,
];

const COUNTING_PINNED: [&str; 2] = [
    r#"{"Count":"TrumpfOutside"}"#,
    r#"{"Count":{"ProvenVoids":{"class":{"Farbe":"Herz"}}}}"#,
];

const NEW_PINNED: [&str; 4] = [
    r#"{"NullStay":{"action":{"Play":11}}}"#,
    r#"{"NullExposure":{"suit":"Herz"}}"#,
    r#"{"TrickNews":{"completed":8}}"#,
    r#"{"FollowSuit":{"suit":"Karo","seat":"Vorhand"}}"#,
];

const FORMAT_20_PINNED: [&str; 3] = [
    r#"{"PublicReading":{"suit":"Karo","seat":"Mittelhand"}}"#,
    r#"{"TrickSafety":{"action":{"Play":22},"aspect":"Higher"}}"#,
    r#"{"PartnerLead":{"action":{"Play":24}}}"#,
];

const PINNED: [&str; 5] = [
    r#"{"NullOvertake":{"action":{"Play":1}}}"#,
    r#"{"Consequence":{"action":{"Play":8},"kind":"Overtake"}}"#,
    r#"{"Balance":{"action":{"Play":2},"target":"DefendersTo31"}}"#,
    r#"{"NextLead":{"action":{"Play":22}}}"#,
    r#"{"Discard":{"action":{"Discard":8200},"game":{"Farbe":"Pik"},"fact":"OpenSuits"}}"#,
];

#[test]
fn fresh_observation_step_survives_retry_and_next_without_changing_history_format() {
    for family in [
        F::TrumpfStanding,
        F::OpposingTrumpf,
        F::TrumpfRange,
        F::PartnerLead,
        F::NullExposure,
        F::NextLead,
        F::RemainingTrumpf,
    ] {
        let mut h = LearningHistory::new();
        let catalogue = settled(family, &mut h).with_observation_step();
        let mut s = catalogue.fresh_position(&mut h).unwrap();
        for command in [None, Some(C::Retry), Some(C::Next)] {
            if let Some(command) = command {
                s.execute_focus(command, &mut h, true).unwrap();
            }
            let source = s.focus_view().unwrap().fresh.unwrap();
            let position = source.reopen().unwrap();
            let accepted = position.position().accepted_observations();
            let expected = focus_expected(&position.position().feedback()).unwrap();
            s.execute_focus(C::Answer(expected), &mut h, true).unwrap();
            let answer = h.fresh_entries().last().unwrap().clone();
            let v = s.focus_view().unwrap();
            if family == F::RemainingTrumpf {
                assert!(accepted.is_empty());
            } else {
                assert!(!accepted.is_empty(), "{family:?}");
            }
            if let Some(&observation) = accepted.first() {
                assert!(v.observation.unwrap().pending && v.feedback.is_none());
                s.execute_focus(C::Observe(observation), &mut h, true)
                    .unwrap();
                assert!(s.focus_view().unwrap().observation.unwrap().matching);
            } else {
                assert!(v.observation.is_none() && v.settled);
            }
            assert_eq!(h.fresh_entries().last().unwrap(), &answer);
            assert!(h.observation_entries().is_empty());
            assert_eq!(load(&serde_json::to_value(&h).unwrap()).unwrap(), h);
        }
    }
}

#[test]
fn fresh_proven_void_without_proof_omits_observation() {
    let mut h = LearningHistory::new();
    let catalogue = settled(F::ProvenVoid, &mut h).with_observation_step();
    let mut s = catalogue.fresh_position(&mut h).unwrap();
    for _ in 0..100 {
        let source = s.focus_view().unwrap().fresh.unwrap();
        let position = source.reopen().unwrap();
        if position.position().accepted_observations().is_empty() {
            let expected = focus_expected(&position.position().feedback()).unwrap();
            s.execute_focus(C::Answer(expected), &mut h, true).unwrap();
            let view = s.focus_view().unwrap();
            assert!(view.settled && view.feedback.is_some() && view.observation.is_none());
            return;
        }
        s.execute_focus(C::Skip, &mut h, true).unwrap();
        s.execute_focus(C::Next, &mut h, true).unwrap();
    }
    panic!("no deterministic fresh position without a proven void");
}

#[test]
fn augen_fresh_positions_ask_the_observation_step_and_store_nothing() {
    for family in [F::AugenBalance, F::AugenTarget] {
        let mut h = LearningHistory::new();
        let mut s = TrainingSession::catalogue(family, A::AnswerBeforeReveal, &mut h, true)
            .unwrap()
            .with_observation_step();
        s.execute_focus(C::Skip, &mut h, true).unwrap();
        let mut s = s.fresh_position(&mut h).unwrap();
        let (mut steps, stored) = (0, h.observation_entries().len());
        for _ in 0..6 {
            let view = s.focus_view().unwrap();
            let position = view.fresh.unwrap().reopen().unwrap();
            let position = position.position();
            let answer = focus_expected(&position.feedback()).unwrap();
            s.execute_focus(C::Answer(answer), &mut h, true).unwrap();
            let waiting = s.focus_view().unwrap();
            let accepted = position.accepted_observations();
            assert_eq!(waiting.observation.is_some(), !accepted.is_empty());
            if let Some(step) = waiting.observation {
                assert!(step.pending && waiting.feedback.is_none() && !waiting.settled);
                s.execute_focus(C::Observe(accepted[0]), &mut h, true)
                    .unwrap();
                let done = s.focus_view().unwrap();
                assert!(done.observation.unwrap().matching && done.feedback.is_some());
                steps += 1;
            }
            s.execute_focus(C::Next, &mut h, true).unwrap();
        }
        assert!(steps > 0, "{family:?}");
        assert_eq!(h.observation_entries().len(), stored);
        let wire = serde_json::to_value(&h).unwrap();
        assert!(load(&wire).is_some(), "{family:?}: history reopens");
    }
}
