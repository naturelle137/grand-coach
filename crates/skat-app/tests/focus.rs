// SPDX-License-Identifier: EUPL-1.2

//! Session/exposure/scoring tests. The unchanged catalogue has its own oracle
//! and hidden-substitution witnesses; these expectations test new semantics.
use skat_app::practice_catalogue::{PracticeFamily as F, PracticeFeedback, PracticeQuestion};
use skat_app::{
    AssistanceLevel as A, FocusAction, FocusAnswer as R, FocusCommand as C, FocusTask,
    LearningError, LearningFileError, LearningHistory, TrainingSession, focus_expected,
};

fn start(family: F, h: &mut LearningHistory) -> TrainingSession {
    TrainingSession::catalogue(family, A::AnswerBeforeReveal, h, true).unwrap()
}
fn run(s: &mut TrainingSession, h: &mut LearningHistory, c: C) {
    s.execute_focus(c, h, true).unwrap();
}
fn roundtrip(h: &LearningHistory) -> LearningHistory {
    LearningHistory::read_local(serde_json::to_vec(h).unwrap().as_slice()).unwrap()
}

#[test]
fn all_four_families_score_independently_specified_answers_after_attempt_only() {
    for (family, answers) in [
        (F::RemainingTrumpf, [R::Count(5), R::Count(1), R::Count(0)]),
        (F::ProvenVoid, [R::Count(1), R::Count(1), R::Count(0)]),
        (
            F::SideCardVulnerability,
            [R::Possible, R::Possible, R::Absent],
        ),
        (F::PartnerOvertaking, [R::Possible, R::Possible, R::Absent]),
    ] {
        let mut h = LearningHistory::new();
        let mut s = start(family, &mut h);
        for (i, answer) in answers.into_iter().enumerate() {
            let before = s.focus_view().unwrap();
            assert!(before.feedback.is_none());
            assert!(!before.settled);
            assert_eq!(before.number, i + 1);
            assert_eq!(before.entry.eligible, i == 1);
            assert_eq!(before.entry.action, FocusAction::Presented);
            assert!(before.position.own_skat.is_none());
            assert!(before.position.declarer_cards.is_none());
            assert!(
                before
                    .position
                    .legal_actions
                    .iter()
                    .all(|a| matches!(a, skat_app::Action::Play(_)))
            );
            assert!(s.execute_focus(C::Next, &mut h, true).is_err());
            run(&mut s, &mut h, C::Answer(answer));
            let after = s.focus_view().unwrap();
            assert_eq!(after.entry.correct(), Some(true));
            assert_eq!(after.entry.unseen_correct(), i == 1);
            assert!(after.feedback.is_some());
            assert_eq!(
                h.summary().responses,
                Default::default(),
                "mechanism responses cannot enter counting deviations"
            );
            if i != 2 {
                run(&mut s, &mut h, C::Next);
            }
        }
        let restored = roundtrip(&h);
        assert_eq!(restored.focus_entries(), h.focus_entries());
        assert_eq!(restored.attempts().len(), 3);
    }
}

#[test]
fn exposure_before_answer_survives_exit_restart_skip_and_retry() {
    let mut h = LearningHistory::new();
    let mut s = start(F::RemainingTrumpf, &mut h);
    run(&mut s, &mut h, C::Skip);
    run(&mut s, &mut h, C::Next);
    assert!(s.focus_view().unwrap().entry.eligible);
    // Exit without an answer. The presentation alone is durable exposure.
    drop(s);
    let mut h = roundtrip(&h);
    let mut s = start(F::RemainingTrumpf, &mut h);
    run(&mut s, &mut h, C::Answer(R::Count(5)));
    run(&mut s, &mut h, C::Next);
    assert!(!s.focus_view().unwrap().entry.eligible);
    run(&mut s, &mut h, C::Answer(R::Count(1)));
    run(&mut s, &mut h, C::Retry);
    assert!(!s.focus_view().unwrap().entry.eligible);
    assert!(s.focus_view().unwrap().feedback.is_none());
    let id = s.focus_view().unwrap().entry.attempt;
    assert!(matches!(
        h.attempts().iter().find(|a| a.id == id).unwrap().kind,
        skat_app::AttemptKind::Training { attempt: 3 }
    ));
    let e = h.focus_entries().last().unwrap().clone();
    let len = h.focus_entries().len();
    h.record_focus(&e).unwrap();
    assert_eq!(h.focus_entries().len(), len);
    let mut changed = e.clone();
    changed.task.version += 1;
    assert_eq!(
        h.record_focus(&changed),
        Err(LearningError::InvalidProvenance)
    );
    changed.task = FocusTask {
        id: "unknown".into(),
        version: 1,
    };
    assert!(changed.task.resolve().is_none());
    assert_eq!(
        h.record_focus(&changed),
        Err(LearningError::InvalidProvenance)
    );
}

#[test]
fn help_visible_support_and_skip_are_sticky_and_never_unseen_credit() {
    for support in [A::AnswerBeforeReveal, A::RevealOnRequest, A::VisibleAid] {
        let mut h = LearningHistory::new();
        let mut s =
            TrainingSession::catalogue(F::SideCardVulnerability, support, &mut h, true).unwrap();
        run(&mut s, &mut h, C::Skip);
        run(&mut s, &mut h, C::Next);
        run(&mut s, &mut h, C::Help);
        run(&mut s, &mut h, C::Assistance(A::AnswerBeforeReveal));
        let v = s.focus_view().unwrap();
        assert!(v.entry.assisted);
        assert!(v.feedback.is_some());
        run(&mut s, &mut h, C::Answer(R::Possible));
        let v = s.focus_view().unwrap();
        assert_eq!(v.entry.correct(), Some(true));
        assert!(!v.entry.unseen_correct());
        assert!(roundtrip(&h).focus_entries().last().unwrap().assisted);
    }
}

#[test]
fn certainty_is_not_possibility_and_mechanisms_are_not_numeric_answers() {
    let mut h = LearningHistory::new();
    let mut s = start(F::PartnerOvertaking, &mut h);
    let before = h.clone();
    assert!(
        s.execute_focus(C::Answer(R::Count(1)), &mut h, true)
            .is_err()
    );
    assert_eq!(before, h);
    run(&mut s, &mut h, C::Answer(R::Certain));
    let v = s.focus_view().unwrap();
    assert_eq!(v.entry.correct(), Some(false));
    assert!(matches!(
        v.entry.action,
        FocusAction::Answer {
            given: R::Certain,
            expected: Some(R::Possible),
            ..
        }
    ));
    assert_eq!(focus_expected(&PracticeFeedback::Count(None)), None);
    run(&mut s, &mut h, C::Next);
    run(&mut s, &mut h, C::Skip);
    run(&mut s, &mut h, C::Next);
    run(&mut s, &mut h, C::Answer(R::Absent));
    assert_eq!(s.focus_view().unwrap().entry.correct(), Some(true));
    assert!(matches!(
        s.focus_view().unwrap().entry.question,
        PracticeQuestion::Consequence { .. }
    ));
}

#[test]
fn incomplete_history_reset_and_unavailable_storage_disable_novelty() {
    for unreliable in [false, true] {
        let mut h = LearningHistory::new();
        if !unreliable {
            h.invalidate_exposure();
        }
        let mut s = TrainingSession::catalogue(
            F::RemainingTrumpf,
            A::AnswerBeforeReveal,
            &mut h,
            !unreliable,
        )
        .unwrap();
        s.execute_focus(C::Skip, &mut h, !unreliable).unwrap();
        s.execute_focus(C::Next, &mut h, !unreliable).unwrap();
        assert!(!s.focus_view().unwrap().entry.eligible);
    }
    let mut h = LearningHistory::new();
    let mut s = start(F::RemainingTrumpf, &mut h);
    run(&mut s, &mut h, C::Skip);
    run(&mut s, &mut h, C::Next);
    let last = s.focus_view().unwrap().entry.attempt;
    h.reset();
    let mut h = roundtrip(&h);
    let mut s = start(F::RemainingTrumpf, &mut h);
    run(&mut s, &mut h, C::Skip);
    run(&mut s, &mut h, C::Next);
    assert!(!s.focus_view().unwrap().entry.eligible);
    assert!(s.focus_view().unwrap().entry.attempt > last);
}

#[test]
fn formats_one_two_three_migrate_losslessly_without_inventing_exposure() {
    let legacy = r#"{"format":3,"next_attempt":2,"attempts":[{"id":1,"kind":"Series"}],"events":[{"attempt":1,"event":{"id":{"series":3,"game":1,"trick":3},"question":"TrumpfOutside","action":"Opportunity","assistance":"AnswerBeforeReveal","assisted":false}}]}"#;
    for format in 1..=3 {
        let mut original: serde_json::Value = serde_json::from_str(legacy).unwrap();
        original["format"] = format.into();
        let mut h =
            LearningHistory::read_local(serde_json::to_vec(&original).unwrap().as_slice()).unwrap();
        let saved = serde_json::to_value(&h).unwrap();
        for key in ["next_attempt", "attempts", "events"] {
            assert_eq!(saved[key], original[key]);
        }
        let mut s = start(F::RemainingTrumpf, &mut h);
        run(&mut s, &mut h, C::Skip);
        run(&mut s, &mut h, C::Next);
        assert!(!s.focus_view().unwrap().entry.eligible);
    }
}

#[test]
fn unsupported_corrupt_provenance_and_hidden_payload_are_rejected() {
    assert_eq!(
        LearningHistory::read_local(br#"{"format":999}"#.as_slice()),
        Err(LearningFileError::UnsupportedFormat)
    );
    assert_eq!(
        LearningHistory::read_local(b"broken".as_slice()),
        Err(LearningFileError::InvalidJson)
    );
    let mut h = LearningHistory::new();
    let mut s = start(F::RemainingTrumpf, &mut h);
    run(&mut s, &mut h, C::Answer(R::Count(5)));
    let original = serde_json::to_value(&h).unwrap();
    for (field, bad) in [
        ("id", serde_json::json!("missing")),
        ("version", serde_json::json!(2)),
    ] {
        let mut data = original.clone();
        data["focus"][0]["task"][field] = bad;
        assert!(
            LearningHistory::read_local(serde_json::to_vec(&data).unwrap().as_slice()).is_err()
        );
    }
    let mut data = original.clone();
    data["focus"][1]["action"]["Answer"]["expected"] = serde_json::json!({"Count":4});
    assert!(LearningHistory::read_local(serde_json::to_vec(&data).unwrap().as_slice()).is_err());
    let mut data = original.clone();
    data["focus"][1]["assisted"] = true.into();
    data["focus"][0]["assisted"] = true.into();
    data["focus"][1]["assisted"] = false.into();
    assert!(LearningHistory::read_local(serde_json::to_vec(&data).unwrap().as_slice()).is_err());
    let task = serde_json::to_string(&s.focus_view().unwrap().position).unwrap();
    for forbidden in [
        "original_hands",
        "original_skat",
        "seed",
        "expected",
        "feedback",
    ] {
        assert!(!task.contains(forbidden));
    }
}

#[test]
fn side_card_family_ends_with_a_certain_case_without_disturbing_stable_ids_or_eligibility() {
    use skat_app::practice_catalogue::PracticeCase;
    let mut h = LearningHistory::new();
    let mut s = start(F::SideCardVulnerability, &mut h);
    let mut ids = Vec::new();
    for (i, answer) in [
        R::Possible,
        R::Possible,
        R::Absent,
        R::Certain,
        R::Possible,
        R::Absent,
        R::Possible,
        R::Absent,
    ]
    .into_iter()
    .enumerate()
    {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 8));
        assert!(v.feedback.is_none(), "answer before feedback");
        ids.push(v.entry.task.id.clone());
        // The changed cases (certain and the Pik transfer pair) are unseen;
        // intro and boundary never are.
        assert_eq!(v.entry.eligible, matches!(i, 1 | 3 | 6 | 7));
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(after.entry.unseen_correct(), matches!(i, 1 | 3 | 6 | 7));
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(
        ids,
        [
            "side-card.intro",
            "side-card.changed",
            "side-card.boundary",
            "side-card.certain",
            "side-card.trumpf-risk",
            "side-card.trumpf-accounted",
            "side-card.transfer-risk",
            "side-card.transfer-accounted"
        ]
    );
    // The cycle wraps to the original first case; ids/versions are unchanged.
    assert_eq!(s.focus_view().unwrap().entry.task.id, "side-card.intro");
    assert!(PracticeCase::find("side-card.certain", 1).is_some());
    assert!(!s.focus_view().unwrap().entry.eligible, "already presented");
    // Understating certainty is a distinct response, not a numeric deviation.
    let mut h = LearningHistory::new();
    let mut s = start(F::SideCardVulnerability, &mut h);
    for _ in 0..3 {
        run(&mut s, &mut h, C::Skip);
        run(&mut s, &mut h, C::Next);
    }
    run(&mut s, &mut h, C::Answer(R::Possible));
    assert_eq!(s.focus_view().unwrap().entry.correct(), Some(false));
    let rows = h.mechanism_responses();
    let row = rows
        .iter()
        .find(|r| r.task.id == "side-card.certain")
        .unwrap();
    assert_eq!((row.counts.understated, row.counts.scored), (1, 1));
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

#[test]
fn transfer_cases_follow_the_existing_ones_and_are_eligible_by_the_same_history_rule() {
    for (family, answers, transfer) in [
        (
            F::RemainingTrumpf,
            [R::Count(5), R::Count(1), R::Count(0), R::Count(6)],
            "remaining-trumpf.transfer",
        ),
        (
            F::ProvenVoid,
            [R::Count(1), R::Count(1), R::Count(0), R::Count(1)],
            "proven-void.transfer",
        ),
        (
            F::PartnerOvertaking,
            [R::Possible, R::Possible, R::Absent, R::Possible],
            "partner-overtaking.transfer",
        ),
    ] {
        let mut h = LearningHistory::new();
        let mut s = start(family, &mut h);
        for (i, answer) in answers.into_iter().enumerate() {
            let v = s.focus_view().unwrap();
            assert_eq!((v.number, v.count), (i + 1, 4));
            assert_eq!(v.entry.eligible, i == 1 || i == 3);
            assert_eq!(i == 3, v.entry.task.id == transfer);
            run(&mut s, &mut h, C::Answer(answer));
            assert_eq!(s.focus_view().unwrap().entry.correct(), Some(true));
            run(&mut s, &mut h, C::Next);
        }
        // Wraps to the unchanged first case; the transfer case is now seen.
        assert_eq!(s.focus_view().unwrap().number, 1);
        assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
    }
}

// Hand-derived references: docs/practice-catalogue.md (pre-play families).
#[test]
fn preplay_families_score_hand_derived_answers_and_reject_wrong_ones() {
    for (family, answers, wrong) in [
        (
            F::HandStructure,
            [R::Count(6), R::Count(2), R::Count(1), R::Count(2)],
            [R::Count(5), R::Count(3), R::Count(3), R::Count(3)],
        ),
        (
            F::GameValue,
            [R::Value(36), R::Value(72), R::Value(59), R::Value(33)],
            [R::Value(18), R::Value(27), R::Value(35), R::Value(30)],
        ),
    ] {
        let mut h = LearningHistory::new();
        let mut s = start(family, &mut h);
        for (i, answer) in answers.into_iter().enumerate() {
            let v = s.focus_view().unwrap();
            assert_eq!((v.number, v.count), (i + 1, 4));
            assert!(v.feedback.is_none() && !v.settled);
            // Changed cases: the original one and the transfer case.
            assert_eq!(v.entry.eligible, i % 2 == 1);
            // Pre-play permitted view: no card played, own cards only.
            assert!(v.position.tricks.is_empty() && v.position.own_skat.is_none());
            assert_eq!(v.position.hand.len(), 10);
            // A wrong answer is scored incorrect and still reveals feedback.
            let mut wrong_h = h.clone();
            let mut wrong_s = s.clone();
            run(&mut wrong_s, &mut wrong_h, C::Answer(wrong[i]));
            let w = wrong_s.focus_view().unwrap();
            assert_eq!(w.entry.correct(), Some(false));
            assert!(!w.entry.unseen_correct());
            assert!(w.feedback.is_some());
            // An answer of the wrong shape is refused without a transition.
            let other = if matches!(answer, R::Count(_)) {
                R::Value(1)
            } else {
                R::Count(1)
            };
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
            assert!(
                s.execute_focus(C::Answer(R::Possible), &mut h, true)
                    .is_err()
            );
            run(&mut s, &mut h, C::Answer(answer));
            let after = s.focus_view().unwrap();
            assert_eq!(after.entry.correct(), Some(true));
            assert_eq!(after.entry.unseen_correct(), i % 2 == 1, "unaided only");
            run(&mut s, &mut h, C::Next);
        }
        assert_eq!(s.focus_view().unwrap().number, 1);
        assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
    }
}

#[test]
fn preplay_changed_case_is_not_unseen_after_help_or_skip() {
    for family in [F::HandStructure, F::GameValue] {
        let mut h = LearningHistory::new();
        let mut s = start(family, &mut h);
        run(&mut s, &mut h, C::Skip);
        run(&mut s, &mut h, C::Next);
        run(&mut s, &mut h, C::Help);
        let expected = focus_expected(s.focus_view().unwrap().feedback.as_ref().unwrap()).unwrap();
        run(&mut s, &mut h, C::Answer(expected));
        let v = s.focus_view().unwrap();
        assert_eq!(v.entry.correct(), Some(true));
        assert!(v.entry.assisted && !v.entry.unseen_correct());
    }
}

// Hand-derived references: docs/practice-catalogue.md (next-lead family).
#[test]
fn next_lead_family_scores_hand_derived_answers_and_rejects_other_shapes() {
    use skat_app::Seat::{Hinterhand as H, Mittelhand as M, Vorhand as V};
    use skat_app::practice_catalogue::NextLead;
    let lead = |leader, declarer_position| {
        R::NextLead(NextLead {
            leader,
            declarer_position,
        })
    };
    let answers = [lead(V, 2), lead(M, 3), lead(H, 3), lead(M, 1)];
    let wrong = [lead(V, 1), lead(M, 2), lead(V, 3), lead(H, 1)];
    let mut h = LearningHistory::new();
    let mut s = start(F::NextLead, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::NextLead { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        // The changed cases (2nd and 4th) are the only unseen-eligible ones.
        assert_eq!(v.entry.eligible, i % 2 == 1);
        assert_eq!(v.position.hand.len(), 10);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong[i]));
        let w = wrong_s.focus_view().unwrap();
        assert_eq!(w.entry.correct(), Some(false));
        assert!(w.feedback.is_some());
        for other in [R::Count(1), R::Value(1), R::Possible, R::Absent] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(after.entry.unseen_correct(), i % 2 == 1, "unaided only");
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    let again = roundtrip(&h);
    assert_eq!(again.focus_entries(), h.focus_entries());
    // The typed answer round-trips through its wire form.
    let wire = serde_json::to_string(&answers[3]).unwrap();
    assert_eq!(serde_json::from_str::<R>(&wire).unwrap(), answers[3]);
}

#[test]
fn counting_and_mechanism_families_refuse_the_next_lead_answer() {
    use skat_app::practice_catalogue::NextLead;
    let lead = R::NextLead(NextLead {
        leader: skat_app::Seat::Vorhand,
        declarer_position: 1,
    });
    for family in [F::RemainingTrumpf, F::SideCardVulnerability, F::GameValue] {
        let mut h = LearningHistory::new();
        let mut s = start(family, &mut h);
        assert!(s.execute_focus(C::Answer(lead), &mut h, true).is_err());
    }
}

// Hand-derived references: docs/practice-catalogue.md (Null overtaking family).
#[test]
fn null_overtaking_family_scores_hand_derived_answers_and_rejects_other_shapes() {
    use skat_app::practice_catalogue::NextLead;
    let answers = [R::Possible, R::Certain, R::Possible, R::Absent];
    let wrong = [R::Absent, R::Possible, R::Certain, R::Possible];
    let mut h = LearningHistory::new();
    let mut s = start(F::NullOvertaking, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::NullOvertake { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        assert_eq!(v.position.hand.len(), if i == 3 { 9 } else { 10 });
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong[i]));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        let lead = R::NextLead(NextLead {
            leader: skat_app::Seat::Vorhand,
            declarer_position: 1,
        });
        for other in [R::Count(1), R::Value(1), lead] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

#[test]
fn next_lead_family_refuses_the_possibility_answers() {
    let mut h = LearningHistory::new();
    let mut s = start(F::NextLead, &mut h);
    assert!(
        s.execute_focus(C::Answer(R::Possible), &mut h, true)
            .is_err()
    );
}

// Hand-derived references: docs/practice-catalogue.md (Drücken family).
#[test]
fn druecken_family_scores_hand_derived_counts_and_rejects_other_shapes() {
    let answers = [14, 1, 1, 13];
    let mut h = LearningHistory::new();
    let mut s = start(F::Druecken, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(v.entry.question, PracticeQuestion::Discard { .. }));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        assert_eq!(v.position.hand.len(), 12);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(R::Count(answer + 1)));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Possible, R::Absent, R::Value(answer.into())] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        // No observation step: the accepted set does not follow from evidence.
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(R::Count(answer)));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(R::Count(answer))
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (Augen balance family).
#[test]
fn augen_balance_family_scores_hand_derived_counts_and_rejects_other_shapes() {
    let answers = [10, 37, 0, 47];
    let mut h = LearningHistory::new();
    let mut s = start(F::AugenBalance, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(v.entry.question, PracticeQuestion::Balance { .. }));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(R::Count(answer + 1)));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Possible, R::Absent, R::Value(answer.into())] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        // No observation step: the accepted set does not follow from evidence.
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(R::Count(answer)));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(R::Count(answer))
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (higher Trumpf family).
#[test]
fn trumpf_standing_family_scores_hand_derived_counts_and_rejects_other_shapes() {
    let answers = [2, 1, 1, 3];
    let mut h = LearningHistory::new();
    let mut s = start(F::TrumpfStanding, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::TrumpfStanding { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(R::Count(answer + 1)));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Possible, R::Absent, R::Value(answer.into())] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(R::Count(answer)));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(R::Count(answer))
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (opposing-Trumpf family).
#[test]
fn opposing_trumpf_family_scores_hand_derived_counts_and_rejects_other_shapes() {
    let answers = [2, 0, 1, 2];
    let mut h = LearningHistory::new();
    let mut s = start(F::OpposingTrumpf, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::Opposing { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(R::Count(answer + 1)));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Possible, R::Absent, R::Value(answer.into())] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(R::Count(answer)));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(R::Count(answer))
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (Trumpf range family).
#[test]
fn trumpf_range_family_scores_hand_derived_counts_and_rejects_other_shapes() {
    let answers = [6, 1, 4, 9];
    let mut h = LearningHistory::new();
    let mut s = start(F::TrumpfRange, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::TrumpfRange { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(R::Count(answer + 1)));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Possible, R::Absent, R::Value(answer.into())] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(R::Count(answer)));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(R::Count(answer))
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (Null defender family).
#[test]
fn null_defender_family_scores_hand_derived_answers_and_rejects_other_shapes() {
    let answers = [R::Absent, R::Certain, R::Possible, R::Certain];
    let wrong = [R::Possible, R::Possible, R::Certain, R::Absent];
    let mut h = LearningHistory::new();
    let mut s = start(F::NullDefender, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::NullStay { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        assert_eq!(v.position.hand.len(), if i == 1 { 10 } else { 9 });
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong[i]));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Count(1), R::Value(1)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (partner-lead family).
#[test]
fn partner_lead_family_scores_hand_derived_answers_and_rejects_other_shapes() {
    let answers = [R::Possible, R::Certain, R::Possible, R::Absent];
    let wrong = [R::Absent, R::Possible, R::Certain, R::Possible];
    let mut h = LearningHistory::new();
    let mut s = start(F::PartnerLead, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::PartnerLead { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        assert_eq!(v.position.hand.len(), 4);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong[i]));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Count(1), R::Value(1)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        // No observation step: the accepted set does not follow from evidence.
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (public-reading family).
#[test]
fn public_reading_family_scores_hand_derived_statuses_and_rejects_other_shapes() {
    let answers = [R::Absent, R::Possible, R::Possible, R::Absent];
    let mut h = LearningHistory::new();
    let mut s = start(F::PublicReading, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::PublicReading { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        // Every other status is wrong; counts and values do not fit the shape.
        for wrong in [R::Absent, R::Possible, R::Certain]
            .into_iter()
            .filter(|w| *w != answer)
        {
            let (mut wrong_h, mut wrong_s) = (h.clone(), s.clone());
            run(&mut wrong_s, &mut wrong_h, C::Answer(wrong));
            assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        }
        for other in [R::Count(0), R::Value(1)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (Null suit-exposure family).
#[test]
fn null_exposure_family_scores_hand_derived_answers_and_rejects_other_shapes() {
    let answers = [R::Certain, R::Absent, R::Possible, R::Certain];
    let mut h = LearningHistory::new();
    let mut s = start(F::NullExposure, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::NullExposure { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        for other in [R::Count(1), R::Value(1)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        let wrong = [R::Possible, R::Certain, R::Absent]
            .into_iter()
            .find(|a| *a != answer)
            .unwrap();
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (trick-news family).
#[test]
fn trick_news_family_scores_hand_derived_counts_and_rejects_other_shapes() {
    let answers = [1, 2, 0, 2];
    let mut h = LearningHistory::new();
    let mut s = start(F::TrickNews, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::TrickNews { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(R::Count(answer + 1)));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Possible, R::Absent, R::Value(answer.into())] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(R::Count(answer)));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(R::Count(answer))
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (follow-suit family).
#[test]
fn follow_suit_family_scores_hand_derived_statuses_and_rejects_other_shapes() {
    let answers = [R::Absent, R::Certain, R::Possible, R::Certain];
    let mut h = LearningHistory::new();
    let mut s = start(F::FollowSuit, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::FollowSuit { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        for wrong in [R::Absent, R::Possible, R::Certain]
            .into_iter()
            .filter(|w| *w != answer)
        {
            let (mut wrong_h, mut wrong_s) = (h.clone(), s.clone());
            run(&mut wrong_s, &mut wrong_h, C::Answer(wrong));
            assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        }
        for other in [R::Count(0), R::Value(1)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (trick safety family).
#[test]
fn trick_safety_family_scores_hand_derived_judgements_and_rejects_other_shapes() {
    let answers = [R::Absent, R::Possible, R::Possible, R::Possible];
    let wrong = [R::Possible, R::Absent, R::Absent, R::Certain];
    let mut h = LearningHistory::new();
    let mut s = start(F::TrickSafety, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::TrickSafety { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong[i]));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Count(0), R::Value(0)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}

// Hand-derived references: docs/practice-catalogue.md (Augen target family).
#[test]
fn augen_target_family_scores_hand_derived_statuses_and_rejects_counts() {
    // Open (intro), out of reach (changed), open only by the Skat (boundary),
    // reached (transfer): possible, absent, possible, certain.
    let answers = [R::Possible, R::Absent, R::Possible, R::Certain];
    let mut h = LearningHistory::new();
    let mut s = start(F::AugenTarget, &mut h);
    for (i, answer) in answers.into_iter().enumerate() {
        let v = s.focus_view().unwrap();
        assert_eq!((v.number, v.count), (i + 1, 4));
        assert!(matches!(
            v.entry.question,
            PracticeQuestion::AugenTarget { .. }
        ));
        assert!(v.feedback.is_none() && !v.settled);
        assert_eq!(v.entry.eligible, i % 2 == 1);
        let wrong = [R::Possible, R::Absent, R::Certain]
            .into_iter()
            .find(|&a| a != answer)
            .unwrap();
        let mut wrong_h = h.clone();
        let mut wrong_s = s.clone();
        run(&mut wrong_s, &mut wrong_h, C::Answer(wrong));
        assert_eq!(wrong_s.focus_view().unwrap().entry.correct(), Some(false));
        for other in [R::Count(0), R::Value(61)] {
            assert!(s.execute_focus(C::Answer(other), &mut h, true).is_err());
        }
        assert!(s.focus_view().unwrap().observation.is_none());
        run(&mut s, &mut h, C::Answer(answer));
        let after = s.focus_view().unwrap();
        assert_eq!(after.entry.correct(), Some(true));
        assert_eq!(
            focus_expected(after.feedback.as_ref().unwrap()),
            Some(answer)
        );
        run(&mut s, &mut h, C::Next);
    }
    assert_eq!(s.focus_view().unwrap().number, 1);
    assert_eq!(roundtrip(&h).focus_entries(), h.focus_entries());
}
