// SPDX-License-Identifier: EUPL-1.2

//! The observation step (#534): accepted sets against a hand-written
//! reference, separation from the answer, sticky assistance, migration.
use skat_app::practice_catalogue::{Observation as O, PRACTICE_CASES, PracticeFamily as F};
use skat_app::{
    AssistanceLevel as A, Card, FocusAction, FocusAnswer as R, FocusCommand as C, LearningError,
    LearningHistory, ObservationResponse, Rank::*, Suit::*, TrainingSession,
};

fn c(suit: skat_app::Suit, rank: skat_app::Rank) -> O {
    O::Card(Card::new(suit, rank))
}
fn roundtrip(h: &LearningHistory) -> LearningHistory {
    LearningHistory::read_local(serde_json::to_vec(h).unwrap().as_slice()).unwrap()
}

/// Independent reference per stable ID, from `docs/practice-catalogue.md`:
/// the table cards that account for the unseen sets or prove a void, plus own
/// hand, Trumpf count and seat order where the mechanism rests on them.
fn reference(id: &str) -> Vec<O> {
    let three = [O::OwnHand, O::TrumpfCount, O::SeatOrder];
    let with = |cards: &[O]| [cards, &three].concat();
    let bound = |cards: &[O]| [cards, &[O::OwnHand, O::TrumpfCount]].concat();
    let with_hand = |cards: &[O]| [cards, &[O::OwnHand]].concat();
    match id {
        "proven-void.intro" => vec![c(Kreuz, Ass), c(Kreuz, Bube)],
        "proven-void.changed" => vec![c(Kreuz, Bube), c(Herz, Ass)],
        "proven-void.transfer" => vec![c(Karo, Ass), c(Pik, Acht)],
        "side-card.intro" => three.to_vec(),
        "side-card.changed" => with(&[c(Pik, Sieben)]),
        "side-card.certain" => with(&[
            c(Kreuz, Zehn),
            c(Kreuz, Acht),
            c(Kreuz, Sieben),
            c(Kreuz, Koenig),
            c(Kreuz, Dame),
            c(Kreuz, Neun),
        ]),
        // M's Pik 7 discard on Kreuz proves a void.
        "side-card.trumpf-risk" | "side-card.trumpf-accounted" => {
            with(&[c(Kreuz, Zehn), c(Kreuz, Acht), c(Pik, Sieben)])
        }
        // Karo 10 led and Karo 8 followed, M's Herz 7 proves the Karo void, and
        // the six Trumpf shown (Kreuz J, Pik 7/8, Pik J, Pik 9/Q) bound the
        // Trumpf still unseen.
        "side-card.transfer-risk" | "side-card.transfer-accounted" => with(&[
            c(Karo, Zehn),
            c(Herz, Sieben),
            c(Karo, Acht),
            c(Kreuz, Bube),
            c(Pik, Sieben),
            c(Pik, Acht),
            c(Pik, Bube),
            c(Pik, Neun),
            c(Pik, Dame),
        ]),
        "partner-overtaking.intro" => with(&[c(Kreuz, Neun)]),
        "partner-overtaking.changed" => {
            with(&[c(Pik, Bube), c(Herz, Bube), c(Kreuz, Bube), c(Pik, Zehn)])
        }
        "partner-overtaking.transfer" => with(&[c(Karo, Zehn)]),
        // The winner follows from the two cards on the table and the seat order.
        "next-lead.intro" => vec![c(Karo, Ass), c(Karo, Sieben), O::SeatOrder],
        "next-lead.changed" => vec![c(Pik, Zehn), c(Pik, Ass), O::SeatOrder],
        "next-lead.boundary" => vec![c(Herz, Neun), c(Herz, Sieben), O::SeatOrder],
        "next-lead.transfer" => vec![c(Karo, Zehn), c(Pik, Sieben), O::SeatOrder],
        // Null overtaking: the led suit's table cards, the own cards of it,
        // the seat order and, in the transfer case, the void-proving pair.
        "null-overtaking.intro" => vec![c(Karo, Sieben), O::OwnHand, O::SeatOrder],
        "null-overtaking.changed" => vec![O::OwnHand, O::SeatOrder],
        "null-overtaking.boundary" => vec![c(Herz, Acht), O::OwnHand, O::SeatOrder],
        "null-overtaking.transfer" => vec![
            c(Kreuz, Sieben),
            c(Pik, Neun),
            c(Kreuz, Acht),
            c(Kreuz, Neun),
            O::OwnHand,
            O::SeatOrder,
        ],
        // Null defender: the led suit's table cards, the own cards of it, the
        // seat order and the cards that prove the void; the changed case has no
        // table card at all.
        "null-defender.intro" | "null-defender.boundary" => vec![
            c(Pik, Zehn),
            c(Pik, Sieben),
            c(Karo, Sieben),
            O::OwnHand,
            O::SeatOrder,
        ],
        "null-defender.changed" => vec![O::OwnHand, O::SeatOrder],
        "null-defender.transfer" => vec![
            c(Herz, Zehn),
            c(Herz, Neun),
            c(Herz, Acht),
            c(Pik, Sieben),
            O::OwnHand,
            O::SeatOrder,
        ],
        // Counts of Trumpf; zero voids; Null without Trumpf; no overtake:
        // provenance names no observation, so the step is omitted. Pre-play
        // structure and value questions have no trick to observe.
        "remaining-trumpf.intro"
        | "remaining-trumpf.changed"
        | "remaining-trumpf.boundary"
        | "remaining-trumpf.transfer"
        | "proven-void.boundary"
        | "side-card.boundary"
        | "partner-overtaking.boundary"
        | "hand-structure.intro"
        | "hand-structure.changed"
        | "hand-structure.boundary"
        | "game-value.intro"
        | "game-value.changed"
        | "game-value.boundary"
        | "hand-structure.transfer"
        | "game-value.transfer"
        // Drücken: the named cards and the own twelve are the whole question.
        | "druecken.intro"
        | "druecken.changed"
        | "druecken.boundary"
        | "druecken.transfer" => vec![],
        // The beat-or-hold families (#692): seat order, the own hand when it
        // holds the led class, the played and void-proving cards of the class
        // and, where Trumpf is part of the answer, the Trumpf count and every
        // played Trumpf. No tricks yet; a side suit, so no table card.
        "trick-safety.intro" | "trick-safety.changed" => with(&[]),
        // Only a higher Karo is asked about: Trumpf is left aside.
        "trick-safety.boundary" => vec![O::OwnHand, O::SeatOrder],
        // The Pik 7 led to the current trick.
        "trick-safety.transfer" => with(&[c(Pik, Sieben)]),
        // Kreuz lead: the second trick showed three Kreuz, nobody void.
        "partner-lead.intro" => with(&[c(Kreuz, Zehn), c(Kreuz, Neun), c(Kreuz, Sieben)]),
        // H's Kreuz König on the Karo Dame proves H has no Trumpf.
        "partner-lead.changed" => with(&[
            c(Karo, Zehn),
            c(Karo, Ass),
            c(Kreuz, Bube),
            c(Karo, Dame),
            c(Karo, Neun),
            c(Kreuz, Koenig),
        ]),
        // H's Herz 9 on the Pik König proves H has no Trumpf.
        "partner-lead.boundary" => with(&[
            c(Karo, Bube),
            c(Herz, Bube),
            c(Pik, Ass),
            c(Pik, Dame),
            c(Pik, Acht),
            c(Kreuz, Bube),
            c(Pik, Koenig),
            c(Herz, Neun),
            c(Pik, Neun),
        ]),
        // H's Kreuz König on the Herz Bube proves H has no Trumpf.
        "partner-lead.transfer" => with(&[
            c(Herz, Zehn),
            c(Herz, Ass),
            c(Pik, Bube),
            c(Herz, Bube),
            c(Kreuz, Koenig),
            c(Kreuz, Bube),
        ]),
        // Before the first lead: no table card and no Trumpf in Null.
        "null-exposure.intro"
        | "null-exposure.changed"
        | "null-exposure.boundary"
        | "null-exposure.transfer" => vec![O::OwnHand, O::SeatOrder],
        // The suit-reading families (#691): the suit's cards on the table and
        // the led and non-following card of each trick that proves a void in
        // it; for public reading the own hand too, if it sharpens the asked
        // seat's answer (only the boundary case). Last-trick news: the cards
        // of the last completed trick, nothing for a zero answer.
        "follow-suit.intro" => vec![c(Kreuz, Ass), c(Kreuz, Sieben), c(Herz, Sieben)],
        "follow-suit.changed" => vec![c(Pik, Ass), c(Karo, Acht), c(Pik, Sieben)],
        "follow-suit.boundary" => vec![c(Karo, Ass), c(Pik, Acht), c(Karo, Sieben)],
        "follow-suit.transfer" => vec![c(Karo, Sieben), c(Karo, Ass), c(Kreuz, Acht)],
        "public-reading.intro" => vec![c(Pik, Ass), c(Karo, Acht), c(Pik, Acht)],
        "public-reading.changed" => vec![c(Karo, Ass), c(Pik, Acht), c(Karo, Sieben)],
        "public-reading.boundary" => {
            vec![c(Pik, Ass), c(Pik, Koenig), c(Pik, Sieben), O::OwnHand]
        }
        "public-reading.transfer" => vec![c(Karo, Sieben), c(Karo, Ass), c(Kreuz, Acht)],
        "trick-news.intro" => vec![c(Kreuz, Ass), c(Kreuz, Sieben), c(Pik, Acht)],
        "trick-news.changed" => vec![c(Herz, Ass), c(Herz, Koenig), c(Kreuz, Sieben)],
        "trick-news.boundary" => vec![],
        "trick-news.transfer" => vec![c(Pik, Ass), c(Karo, Sieben), c(Kreuz, Sieben)],
        // Augen balance (#693): the tricks the asked side has won, the table
        // cards if it takes this trick too, and the own known Skat.
        // The defenders take the first trick with the named Trumpf.
        "augen-balance.intro" => vec![c(Kreuz, Zehn), c(Kreuz, Ass)],
        // The declarer takes the first trick and counts the own discard.
        "augen-balance.changed" => vec![
            c(Pik, Sieben),
            c(Pik, Neun),
            c(Karo, Zehn),
            c(Karo, Dame),
        ],
        // Two defender tricks and the third one the defenders are taking.
        "augen-balance.boundary" => vec![
            c(Karo, Sieben),
            c(Karo, Zehn),
            c(Karo, Ass),
            c(Kreuz, Ass),
            c(Kreuz, Sieben),
            c(Kreuz, Zehn),
            c(Pik, Ass),
            c(Pik, Koenig),
        ],
        // The declarer loses the trick: only the discard counts.
        "augen-balance.transfer" => vec![c(Herz, Zehn), c(Kreuz, Koenig)],
        // Augen target (#693). Open: both sides' tricks and, for the unplayed
        // Augen, the own hand; V has won all four tricks.
        "augen-target.intro" => with_hand(&[
            c(Kreuz, Ass),
            c(Kreuz, Sieben),
            c(Kreuz, Acht),
            c(Pik, Ass),
            c(Pik, Sieben),
            c(Pik, Acht),
            c(Herz, Ass),
            c(Herz, Sieben),
            c(Herz, Acht),
            c(Karo, Ass),
            c(Karo, Sieben),
            c(Karo, Acht),
        ]),
        // Out of reach: only the other side's three tricks limit the declarer.
        "augen-target.changed" => with_hand(&[
            c(Kreuz, Sieben),
            c(Kreuz, Ass),
            c(Kreuz, Zehn),
            c(Pik, Ass),
            c(Pik, Zehn),
            c(Pik, Sieben),
            c(Herz, Ass),
            c(Herz, Zehn),
            c(Herz, Sieben),
        ]),
        "augen-target.boundary" => with_hand(&[
            c(Kreuz, Ass),
            c(Kreuz, Zehn),
            c(Kreuz, Koenig),
            c(Pik, Ass),
            c(Pik, Zehn),
            c(Pik, Koenig),
            c(Herz, Zehn),
            c(Herz, Sieben),
            c(Herz, Acht),
            c(Karo, Neun),
            c(Karo, Sieben),
            c(Karo, Acht),
        ]),
        // Reached by the defenders' two tricks alone.
        "augen-target.transfer" => vec![
            c(Pik, Sieben),
            c(Pik, Ass),
            c(Pik, Zehn),
            c(Herz, Sieben),
            c(Herz, Ass),
            c(Herz, Acht),
        ],
        // The Trumpf-bound families (#690): the Trumpf count, the own hand if
        // it holds Trumpf, every played Trumpf and the cards of another seat
        // that failed to follow Trumpf. All hands are bounded alike, so no
        // seat order.
        "trumpf-standing.intro"
        | "trumpf-standing.boundary"
        // Four side-suit tricks: no Trumpf shown, no Trumpf void.
        | "opposing-trumpf.intro"
        | "trumpf-range.intro" => bound(&[]),
        "trumpf-standing.changed" => bound(&[c(Kreuz, Bube), c(Karo, Bube), c(Pik, Bube)]),
        // The lead of this first trick was no Trumpf.
        "trumpf-standing.transfer" => bound(&[c(Pik, Neun)]),
        // M's Karo 7 on the Kreuz Bube proves the void.
        "opposing-trumpf.changed" => bound(&[c(Kreuz, Bube), c(Karo, Sieben), c(Karo, Bube)]),
        // M's two Karo cards on the Pik Ass and Pik 10 prove the void.
        "opposing-trumpf.boundary" => bound(&[
            c(Pik, Ass),
            c(Karo, Sieben),
            c(Pik, Acht),
            c(Pik, Zehn),
            c(Karo, Acht),
            c(Pik, Sieben),
        ]),
        // H's Pik 9 on the Karo Ass proves the void.
        "opposing-trumpf.transfer" => bound(&[c(Karo, Ass), c(Karo, Sieben), c(Pik, Neun)]),
        "trumpf-range.changed" => bound(&[c(Kreuz, Bube), c(Karo, Acht), c(Karo, Sieben)]),
        "trumpf-range.boundary" => bound(&[c(Kreuz, Bube), c(Kreuz, Sieben), c(Pik, Sieben)]),
        // The viewer holds no Trumpf and none was played.
        "trumpf-range.transfer" => vec![O::TrumpfCount],
        other => panic!("no reference for {other}"),
    }
}

#[test]
fn every_catalogue_case_accepts_its_hand_written_set() {
    for case in PRACTICE_CASES {
        let position = case.position().unwrap();
        let accepted = position.accepted_observations();
        let expected = reference(case.id());
        assert_eq!(accepted.len(), expected.len(), "{}", case.id());
        assert!(
            expected.iter().all(|o| accepted.contains(o)),
            "{}",
            case.id()
        );
        let options = position.observation_options();
        assert!(accepted.iter().all(|o| options.contains(o)));
        // Options are public table cards, in an Augen case the declarer's own
        // known Skat, and fixed kinds; never the hand's cards.
        let view = position.view();
        let augen = matches!(case.family(), Some(F::AugenBalance | F::AugenTarget));
        let skat = view
            .own_skat
            .filter(|_| augen && !view.contract.unwrap().hand);
        let table: Vec<_> = view
            .tricks
            .iter()
            .flat_map(|t| t.cards)
            .chain(view.current_trick.cards.iter().flatten().copied())
            .chain(skat.into_iter().flat_map(|s| s.iter()))
            .collect();
        for o in &options {
            if let O::Card(card) = o {
                assert!(table.contains(card), "{}", case.id());
            }
        }
        assert_eq!(
            options.iter().filter(|o| matches!(o, O::Card(_))).count(),
            table.len()
        );
    }
}

fn goto(family: F, id: &str, h: &mut LearningHistory) -> TrainingSession {
    let mut s = TrainingSession::catalogue(family, A::AnswerBeforeReveal, h, true)
        .unwrap()
        .with_observation_step();
    while s.focus_view().unwrap().entry.task.id != id {
        s.execute_focus(C::Skip, h, true).unwrap();
        s.execute_focus(C::Next, h, true).unwrap();
    }
    s
}

#[test]
fn step_withholds_feedback_and_keeps_answer_separate() {
    let mut h = LearningHistory::new();
    let mut s = goto(F::SideCardVulnerability, "side-card.changed", &mut h);
    let before = h.observation_entries().len();
    s.execute_focus(C::Answer(R::Possible), &mut h, true)
        .unwrap();
    let v = s.focus_view().unwrap();
    assert!(!v.settled && v.feedback.is_none());
    assert_eq!(v.entry.action, FocusAction::Presented, "answer hidden");
    let step = v.observation.unwrap();
    assert!(step.pending && step.options.contains(&c(Pik, Sieben)));
    // Answer is already stored and scored; Retry/Next/Answer are closed.
    let answer = h.focus_entries().last().unwrap().clone();
    assert_eq!(answer.correct(), Some(true));
    assert!(s.execute_focus(C::Next, &mut h, true).is_err());
    assert!(s.execute_focus(C::Retry, &mut h, true).is_err());
    assert!(s.execute_focus(C::Answer(R::Absent), &mut h, true).is_err());
    // An option that is not offered is refused.
    assert!(
        s.execute_focus(C::Observe(c(Herz, Ass)), &mut h, true)
            .is_err()
    );
    assert_eq!(h.observation_entries().len(), before);
    s.execute_focus(C::Observe(c(Pik, Sieben)), &mut h, true)
        .unwrap();
    let v = s.focus_view().unwrap();
    assert!(v.settled && v.feedback.is_some());
    assert_eq!(v.entry.correct(), Some(true));
    assert!(v.entry.unseen_correct(), "eligibility untouched");
    let e = h.observation_entries().last().unwrap();
    assert_eq!(e.response, ObservationResponse::Chosen(c(Pik, Sieben)));
    assert!(e.matching && !e.assisted);
    assert_eq!(h.focus_entries().last().unwrap(), &answer);
    assert!(
        s.execute_focus(C::Observe(O::OwnHand), &mut h, true)
            .is_err()
    );
    s.execute_focus(C::Next, &mut h, true).unwrap();
}

#[test]
fn step_is_off_by_default_and_omitted_without_provenance() {
    let mut h = LearningHistory::new();
    let mut s =
        TrainingSession::catalogue(F::ProvenVoid, A::AnswerBeforeReveal, &mut h, true).unwrap();
    s.execute_focus(C::Answer(R::Count(1)), &mut h, true)
        .unwrap();
    assert!(s.focus_view().unwrap().settled);
    assert!(s.focus_view().unwrap().observation.is_none());
    for (family, id, answer) in [
        (F::RemainingTrumpf, "remaining-trumpf.intro", R::Count(5)),
        (F::ProvenVoid, "proven-void.boundary", R::Count(0)),
        (F::SideCardVulnerability, "side-card.boundary", R::Absent),
        (
            F::PartnerOvertaking,
            "partner-overtaking.boundary",
            R::Absent,
        ),
    ] {
        let mut s = goto(family, id, &mut h);
        s.execute_focus(C::Answer(answer), &mut h, true).unwrap();
        let v = s.focus_view().unwrap();
        assert!(
            v.settled && v.feedback.is_some() && v.observation.is_none(),
            "{id}"
        );
    }
    assert!(h.observation_entries().is_empty());
}

#[test]
fn skip_help_and_a_nonmatching_choice_are_recorded_with_sticky_assistance() {
    let mut h = LearningHistory::new();
    // Skip: no choice, feedback revealed, answer unaided.
    let mut s = goto(F::ProvenVoid, "proven-void.intro", &mut h);
    s.execute_focus(C::Answer(R::Count(1)), &mut h, true)
        .unwrap();
    s.execute_focus(C::Skip, &mut h, true).unwrap();
    let e = h.observation_entries().last().unwrap().clone();
    assert_eq!(e.response, ObservationResponse::Skipped);
    assert!(!e.matching && !e.assisted);
    assert!(s.focus_view().unwrap().feedback.is_some());
    assert!(matches!(
        h.focus_entries().last().unwrap().action,
        FocusAction::Answer { .. }
    ));
    // Help during the step reveals feedback and marks only the observation.
    s.execute_focus(C::Retry, &mut h, true).unwrap();
    s.execute_focus(C::Answer(R::Count(1)), &mut h, true)
        .unwrap();
    s.execute_focus(C::Help, &mut h, true).unwrap();
    let v = s.focus_view().unwrap();
    assert!(v.feedback.is_some() && !v.settled && v.observation.unwrap().pending);
    s.execute_focus(C::Observe(O::OwnHand), &mut h, true)
        .unwrap();
    let e = h.observation_entries().last().unwrap();
    assert!(e.assisted && !e.matching, "own hand does not prove a void");
    let answer = h.focus_entries().last().unwrap();
    assert!(!answer.assisted, "the answer stays unaided");
    // Help before the answer: sticky into the observation.
    s.execute_focus(C::Retry, &mut h, true).unwrap();
    s.execute_focus(C::Help, &mut h, true).unwrap();
    s.execute_focus(C::Answer(R::Count(1)), &mut h, true)
        .unwrap();
    s.execute_focus(C::Observe(c(Kreuz, Ass)), &mut h, true)
        .unwrap();
    let e = h.observation_entries().last().unwrap();
    assert!(e.assisted && e.matching);
    let counts = h.observation_counts();
    assert_eq!(
        (
            counts.responses,
            counts.chosen,
            counts.matching,
            counts.skipped
        ),
        (3, 2, 1, 1)
    );
    assert_eq!((counts.unaided_chosen, counts.unaided_matching), (0, 0));
    assert_eq!(h.summary().observation_responses, counts);
}

#[test]
fn reopen_keeps_responses_and_old_formats_gain_none() {
    let mut h = LearningHistory::new();
    let mut s = goto(F::SideCardVulnerability, "side-card.changed", &mut h);
    s.execute_focus(C::Answer(R::Possible), &mut h, true)
        .unwrap();
    s.execute_focus(C::Observe(O::SeatOrder), &mut h, true)
        .unwrap();
    let again = roundtrip(&h);
    assert_eq!(again, h);
    assert_eq!(again.observation_entries().len(), 1);
    let mut json: serde_json::Value = serde_json::to_value(&h).unwrap();
    assert_eq!(json["format"], skat_app::LEARNING_FORMAT);
    // A format 7 file has no observations: it migrates losslessly, invents none.
    let obs = json
        .as_object_mut()
        .unwrap()
        .remove("observations")
        .unwrap();
    json["format"] = 7.into();
    let old = LearningHistory::read_local(json.to_string().as_bytes()).unwrap();
    assert!(old.observation_entries().is_empty());
    assert_eq!(old.focus_entries(), h.focus_entries());
    assert_eq!(old.attempts(), h.attempts());
    assert_eq!(old.observation_counts(), Default::default());
    // Format 7 cannot hold observations.
    json["observations"] = obs.clone();
    assert!(LearningHistory::read_local(json.to_string().as_bytes()).is_err());
    // Tampered, orphaned or unsupported entries are refused.
    json["format"] = skat_app::LEARNING_FORMAT.into();
    json["observations"][0]["matching"] = false.into();
    assert!(LearningHistory::read_local(json.to_string().as_bytes()).is_err());
    json["observations"] = obs.clone();
    json["observations"][0]["attempt"] = 9999.into();
    assert!(LearningHistory::read_local(json.to_string().as_bytes()).is_err());
    json["observations"] = obs.clone();
    json["observations"][0]["response"] = serde_json::json!({"Chosen": {"Card": 0}});
    assert!(LearningHistory::read_local(json.to_string().as_bytes()).is_err());
    json["observations"] = serde_json::json!([obs[0], obs[0]]);
    assert!(LearningHistory::read_local(json.to_string().as_bytes()).is_err());
    // Reset forgets them with everything else.
    h.reset();
    assert!(h.observation_entries().is_empty());
}

#[test]
fn a_response_needs_a_stored_answer_and_an_offered_step() {
    let mut h = LearningHistory::new();
    let mut s = goto(F::ProvenVoid, "proven-void.boundary", &mut h);
    s.execute_focus(C::Answer(R::Count(0)), &mut h, true)
        .unwrap();
    let mut entry = skat_app::ObservationEntry {
        attempt: h.focus_entries().last().unwrap().attempt,
        task: h.focus_entries().last().unwrap().task.clone(),
        response: ObservationResponse::Skipped,
        matching: false,
        assistance: A::AnswerBeforeReveal,
        assisted: false,
    };
    assert_eq!(
        h.record_observation(&entry),
        Err(LearningError::InvalidProvenance),
        "no accepted set: step omitted"
    );
    entry.task.id = "nope".into();
    assert!(h.record_observation(&entry).is_err());
    assert!(h.observation_entries().is_empty());
}

#[test]
fn suit_reading_families_offer_the_step_in_fresh_positions_and_store_nothing_new() {
    for (family, answer) in [
        (F::FollowSuit, R::Possible),
        (F::PublicReading, R::Possible),
        (F::TrickNews, R::Count(1)),
    ] {
        let mut h = LearningHistory::new();
        let mut catalogue = TrainingSession::catalogue(family, A::AnswerBeforeReveal, &mut h, true)
            .unwrap()
            .with_observation_step();
        catalogue.execute_focus(C::Skip, &mut h, true).unwrap();
        let mut s = catalogue.fresh_position(&mut h).unwrap();
        // A position whose evidence names nothing settles at once.
        let step = loop {
            s.execute_focus(C::Answer(answer), &mut h, true).unwrap();
            let v = s.focus_view().unwrap();
            if let Some(step) = v.observation {
                assert!(!v.settled && v.feedback.is_none());
                assert_eq!(v.entry.action, FocusAction::Presented);
                break step;
            }
            s.execute_focus(C::Next, &mut h, true).unwrap();
        };
        assert!(step.pending);
        s.execute_focus(C::Observe(step.options[0]), &mut h, true)
            .unwrap();
        let v = s.focus_view().unwrap();
        assert!(v.settled && v.feedback.is_some() && !v.observation.unwrap().pending);
        // Retry shows the same position and offers the step again; Skip
        // settles it. The history gains no observation and still reopens.
        s.execute_focus(C::Retry, &mut h, true).unwrap();
        s.execute_focus(C::Answer(answer), &mut h, true).unwrap();
        s.execute_focus(C::Skip, &mut h, true).unwrap();
        assert!(s.focus_view().unwrap().settled, "{family:?}");
        assert!(h.observation_entries().is_empty());
        assert_eq!(roundtrip(&h), h);
    }
}
