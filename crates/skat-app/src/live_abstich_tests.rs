// SPDX-License-Identifier: EUPL-1.2

use super::*;
use crate::live_abstich::live_position;
use crate::practice_catalogue::Observation;
use crate::training::ObservationResponse;
use crate::{
    AttemptKind, FocusAnswer as A, LearningHistory, LiveAbstichAction as L, LiveAbstichId,
    MechanismResponse as R,
};
#[path = "../../skat-analysis/tests/common/mod.rs"]
mod common;
use common::*;
use skat_core::{Announcement, Card, Deal, GameType, PlayerView, Suit};

// Independent expectations and exact legal setups fixed by the commissioning
// brief and skat-analysis/tests/mechanisms.rs:185-312, not the classifier.
fn fixture(which: u8, swapped: bool) -> Session {
    let low = if swapped {
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 C8 C7 HA HT HK DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "HQ H9",
        )
    } else {
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        )
    };
    let (deal, setup, plays) = match which {
        1 => (
            deal(
                "CJ SJ HA HT HK HQ H9 SA ST CA",
                "DJ H8 H7 SK SQ S9 CK CQ C9 DA",
                "HJ S8 S7 CT C8 C7 DT DK DQ D9",
                "D8 D7",
            ),
            vec![
                Action::Hand,
                Action::Announce(Announcement::plain(GameType::Farbe(Suit::Herz))),
            ],
            vec!["CJ", "H7", "HJ", "HA", "H8", "S7"],
        ),
        2 => (
            deal(
                "CJ SJ CA CT CK SA SK HA HT DA",
                "HJ DJ CQ C9 HK HQ H9 DK DQ D7",
                "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
                "C8 C7",
            ),
            vec![
                Action::TakeSkat,
                Action::Discard(cards("HT DA")),
                Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
            ],
            vec!["CJ", "C9", "D8", "SK", "D7", "S7"],
        ),
        _ => (
            low,
            if which == 4 {
                vec![
                    Action::TakeSkat,
                    Action::Discard(cards("C8 C7")),
                    Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
                ]
            } else {
                vec![
                    Action::Hand,
                    Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
                ]
            },
            vec!["CJ", "C9", "D8", "SK", "D7", "S7"],
        ),
    };
    at_position(deal, setup, plays)
}
fn at_position(deal: Deal, setup: Vec<Action>, plays: Vec<&str>) -> Session {
    at_position_as(Seat::Vorhand, deal, setup, plays)
}
/// The human sits on `human`; Vorhand is always the declarer's seat in `setup`.
fn at_position_as(human: Seat, deal: Deal, setup: Vec<Action>, plays: Vec<&str>) -> Session {
    let bids = vec![Action::Bid(18), Action::Hold, Action::Pass, Action::Pass];
    at_position_bids(human, deal, bids, setup, plays)
}
fn at_position_bids(
    human: Seat,
    deal: Deal,
    bids: Vec<Action>,
    setup: Vec<Action>,
    plays: Vec<&str>,
) -> Session {
    let mut s = Session::new(SessionConfig {
        kontra_re: false,
        ..SessionConfig::default()
    });
    s.dealer = crate::PlayerId(((5 - human.index()) % 3) as u8);
    assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
    s.game = Game::from_deal(deal, RuleConfig { kontra_re: false });
    s.recording.deal = deal;
    let actions = bids
        .into_iter()
        .chain(setup)
        .chain(plays.into_iter().map(|s| Action::Play(c(s))));
    for a in actions {
        if s.game.current_seat() == Some(human) {
            s.execute(Command::Act(a)).unwrap();
        } else {
            s.apply(a).unwrap();
        }
    }
    assert_eq!(s.human_decision().unwrap().number, 1);
    s
}
fn select(s: &mut Session, card: &str) -> LiveAbstichId {
    s.execute(Command::StartLiveAbstich).unwrap();
    s.execute(Command::SelectLiveAbstich(
        s.live_abstich().map_or((0, 0, 0), |v| v.boundary),
        c(card),
    ))
    .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}
fn answer(s: &mut Session, id: LiveAbstichId, given: A) -> R {
    s.execute(Command::LiveAbstich(id, L::Answer(given)))
        .unwrap();
    s.live_abstich().unwrap().response.unwrap()
}
fn persist(h: &mut LearningHistory, attempt: crate::AttemptId, s: &Session) {
    h.record_live_abstich(attempt, s.live_abstich_observations())
        .unwrap();
}
fn reload(h: &LearningHistory) -> LearningHistory {
    LearningHistory::read_local(serde_json::to_vec(h).unwrap().as_slice()).unwrap()
}

#[test]
fn live_fixed_evidence_classifies_all_explicit_answers_and_never_plays() {
    for (which, card, expected) in [
        (
            1,
            "CA",
            [
                (A::Certain, R::OverstatedCertainty),
                (A::Absent, R::DeniedPossibility),
                (A::Possible, R::Correct),
            ],
        ),
        (
            2,
            "SA",
            [
                (A::Possible, R::UnderstatedCertainty),
                (A::Certain, R::Correct),
                (A::Absent, R::DeniedPossibility),
            ],
        ),
        (
            3,
            "SA",
            [
                (A::Certain, R::OverstatedCertainty),
                (A::Absent, R::DeniedPossibility),
                (A::Possible, R::Correct),
            ],
        ),
    ] {
        for (given, response) in expected {
            let mut s = fixture(which, false);
            let before = s.export_current_recording_privileged().unwrap();
            let sheet = s.view().sheet;
            let legal = s.view().legal_actions;
            let id = select(&mut s, card);
            assert_eq!(id.opponent, Some(Seat::Mittelhand));
            assert!(s.live_abstich().unwrap().evidence.is_none());
            assert!(s.live_abstich().unwrap().response.is_none());
            assert_eq!(
                s.execute(Command::RequestAdvice),
                Err(AppError::QuestionPending)
            );
            assert_eq!(answer(&mut s, id, given), response);
            assert!(s.live_abstich().unwrap().evidence.is_some());
            s.execute(Command::CloseLiveAbstich).unwrap();
            assert_eq!(s.export_current_recording_privileged().unwrap(), before);
            assert_eq!(s.view().sheet, sheet);
            assert_eq!(s.view().legal_actions, legal);
            for action in legal {
                s.clone().execute(Command::Act(action)).unwrap();
            }
        }
    }
}

#[test]
fn live_help_skip_unanswered_duplicates_and_roundtrip_remain_separate() {
    let mut s = fixture(1, false);
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    let id = select(&mut s, "CA");
    persist(&mut h, a, &s);
    let first = h.clone();
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(select(&mut s, "CA"), id);
    persist(&mut h, a, &s);
    assert_eq!(h, first);
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    persist(&mut h, a, &s);
    s.execute(Command::CloseLiveAbstich).unwrap();
    let id = select(&mut s, "CA");
    assert!(s.live_abstich().unwrap().assisted);
    assert_eq!(answer(&mut s, id, A::Possible), R::Correct);
    persist(&mut h, a, &s);
    s.execute(Command::LiveAbstich(id, L::Answer(A::Absent)))
        .unwrap();
    persist(&mut h, a, &s);
    h = reload(&h);
    let rows = h.live_abstich_summary();
    assert_eq!(rows[1].1.presented, 1);
    assert_eq!(rows[1].1.answered, 1);
    assert_eq!(rows[1].1.correct, 1);
    assert_eq!(rows[0].1.presented, 0);
    s.execute(Command::SelectLiveAbstich(
        s.live_abstich().unwrap().boundary,
        c("SA"),
    ))
    .unwrap();
    let other = s.live_abstich().unwrap().id.unwrap();
    assert_ne!(other, id);
    s.execute(Command::LiveAbstich(other, L::Skip)).unwrap();
    assert!(s.live_abstich().unwrap().evidence.is_none());
    persist(&mut h, a, &s);
    s.execute(Command::SelectLiveAbstich(
        s.live_abstich().unwrap().boundary,
        c("ST"),
    ))
    .unwrap();
    persist(&mut h, a, &s);
    let rows = reload(&h).live_abstich_summary();
    assert_eq!(rows[0].1.skipped, 1);
    assert_eq!(rows[0].1.unanswered, 1);
    assert_eq!(rows[0].1.answered, 0);
    assert_eq!(h.events().len(), 0);
    assert_eq!(h.focus_entries().len(), 0);
    assert!(!h.is_empty());
    let practice = h
        .begin_attempt(AttemptKind::Practice { attempt: 1 })
        .unwrap();
    assert_eq!(
        h.record_live_abstich(practice, s.live_abstich_observations()),
        Err(crate::LearningError::InvalidContext)
    );
}

#[test]
fn live_empty_is_unsupported_never_absent_and_stale_commands_are_refused() {
    for (which, card) in [(1, "SJ"), (4, "CK")] {
        let mut s = fixture(which, false);
        let id = select(&mut s, card);
        assert!(s.live_abstich().unwrap().unsupported);
        assert_eq!(id.opponent, None);
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(A::Absent))),
            Err(AppError::StaleLiveAbstich)
        );
        let mut h = LearningHistory::new();
        let a = h.begin_attempt(AttemptKind::Series).unwrap();
        persist(&mut h, a, &s);
        let rows = reload(&h).live_abstich_summary();
        assert_eq!(rows[0].1.unsupported, 1);
        assert_eq!(rows[0].1.scored, 0);
        assert_eq!(rows[0].1.answered, 0);
        assert_eq!(rows[0].1.false_presence, 0);
        s.execute(Command::CloseLiveAbstich).unwrap();
        s.execute(Command::Act(s.view().legal_actions[0])).unwrap();
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Help)),
            Err(AppError::StaleLiveAbstich)
        );
        assert_eq!(
            s.execute(Command::SelectLiveAbstich(
                s.live_abstich().map_or((0, 0, 0), |v| v.boundary),
                c(card)
            )),
            Err(AppError::StaleLiveAbstich)
        );
    }
}

#[test]
fn live_hidden_substitution_has_identical_prompt_evidence_and_category() {
    let mut x = fixture(3, false);
    let mut y = fixture(3, true);
    let xi = select(&mut x, "SA");
    let yi = select(&mut y, "SA");
    let mut xv = x.live_abstich().unwrap();
    let mut yv = y.live_abstich().unwrap();
    xv.id.as_mut().unwrap().lineage = 0;
    yv.id.as_mut().unwrap().lineage = 0;
    xv.boundary.0 = 0;
    yv.boundary.0 = 0;
    assert_eq!(xv, yv);
    assert_eq!(answer(&mut x, xi, A::Certain), R::OverstatedCertainty);
    assert_eq!(answer(&mut y, yi, A::Certain), R::OverstatedCertainty);
    assert_eq!(
        x.live_abstich().unwrap().evidence,
        y.live_abstich().unwrap().evidence
    );
}

#[test]
fn live_history_rejects_tampered_target_version_and_context_preserves_reset_counter() {
    let mut s = fixture(2, false);
    let id = select(&mut s, "SA");
    answer(&mut s, id, A::Certain);
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    let value = serde_json::to_value(&h).unwrap();
    for (field, bad) in [
        ("version", serde_json::json!(9)),
        ("opponent", serde_json::json!("Hinterhand")),
    ] {
        let mut v = value.clone();
        v["live_abstich"][0]["observation"]["id"][field] = bad;
        assert!(LearningHistory::read_local(serde_json::to_vec(&v).unwrap().as_slice()).is_err());
    }
    let mut v = value.clone();
    v["live_abstich"][0]["observation"]["provenance"]["own_skat"] = serde_json::Value::Null;
    assert!(LearningHistory::read_local(serde_json::to_vec(&v).unwrap().as_slice()).is_err());
    // A stored expected answer cannot replace shared analysis.
    let mut v = value;
    v["live_abstich"][0]["observation"]["expected"] = serde_json::json!("Absent");
    assert!(LearningHistory::read_local(serde_json::to_vec(&v).unwrap().as_slice()).is_err());
    let mut h = reload(&h);
    h.reset();
    assert!(h.live_abstich_entries().is_empty());
    let b = reload(&h).begin_attempt(AttemptKind::Series).unwrap();
    assert!(b > a);
}

#[test]
fn live_excludes_open_god_practice_ouvert_null_other_phase_forced_and_final_seat() {
    for excluded in 0..7 {
        let mut s = fixture(1, false);
        match excluded {
            0 => s.config.display = TableDisplay::Open,
            1 => s.config.opponents = Opponents::GodMode,
            2 => s.practice = true,
            3 => {
                // Reach an actual legal Ouvert contract, before its first lead.
                let d = s.recording.deal;
                s = at_position(
                    d,
                    vec![
                        Action::Hand,
                        Action::Announce(Announcement {
                            game: GameType::Farbe(Suit::Herz),
                            schneider: true,
                            schwarz: true,
                            ouvert: true,
                        }),
                    ],
                    vec![],
                );
            }
            4 => {
                let d = s.recording.deal;
                s = at_position(
                    d,
                    vec![
                        Action::Hand,
                        Action::Announce(Announcement {
                            ouvert: true,
                            ..Announcement::plain(GameType::Null)
                        }),
                    ],
                    vec![],
                );
            }
            5 => s = Session::new(SessionConfig::default()),
            6 => {
                // Legal play until the human has only one legal action.
                while s.game.phase() == Phase::Spiel
                    && (s.human_decision().is_none() || s.game.legal_actions().len() != 1)
                {
                    s.apply(s.game.legal_actions()[0]).unwrap();
                }
                assert_eq!(s.game.legal_actions().len(), 1);
            }
            _ => unreachable!(),
        }
        s.execute(Command::StartLiveAbstich).unwrap();
        let v = s.live_abstich().unwrap();
        assert!(v.unsupported, "exclusion {excluded}");
        assert!(s.live_abstich_observations().is_empty());
        if let Some(&card) = v.candidates.first() {
            assert_eq!(
                s.execute(Command::SelectLiveAbstich(v.boundary, card)),
                Err(AppError::StaleLiveAbstich)
            );
        }
    }
    // A legal final-seat decision has no later target, even for a full card.
    let mut s = fixture(1, false);
    for card in ["H9", "DJ", "D9", "SK", "S8"] {
        s.apply(Action::Play(c(card))).unwrap();
    }
    assert_eq!(s.game.view(Seat::Vorhand).current_trick.len(), 2);
    s.execute(Command::StartLiveAbstich).unwrap();
    let v = s.live_abstich().unwrap();
    for card in v.candidates {
        s.execute(Command::SelectLiveAbstich(v.boundary, card))
            .unwrap();
        assert!(s.live_abstich().unwrap().unsupported);
    }
}

#[test]
fn live_stale_selection_target_attempt_and_boundary_never_collide() {
    let mut s = fixture(1, false);
    let id = select(&mut s, "CA");
    let boundary = s.live_abstich().unwrap().boundary;
    let mut wrong = id;
    wrong.opponent = Some(Seat::Hinterhand);
    assert_eq!(
        s.execute(Command::LiveAbstich(wrong, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, c("D7"))),
        Err(AppError::StaleLiveAbstich)
    );
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    let b = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, b, &s);
    assert_eq!(reload(&h).live_abstich_summary()[0].1.presented, 2);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("CA")))).unwrap();
    s.run_opponents();
    if s.human_decision().is_some() {
        s.execute(Command::StartLiveAbstich).unwrap();
        let card = s.live_abstich().unwrap().candidates[0];
        assert_eq!(
            s.execute(Command::SelectLiveAbstich(boundary, card)),
            Err(AppError::StaleLiveAbstich)
        );
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Help)),
            Err(AppError::StaleLiveAbstich)
        );
    }
}

#[test]
fn live_supported_history_versions_migrate_without_reordering_existing_records() {
    // Real historical event shape; formats1/2 have no provenance,3+ do.
    let legacy = serde_json::json!({"format":1,"next_attempt":2,"attempts":[{"id":1,"kind":"Series"}],"events":[
        {"attempt":1,"event":{"id":{"series":7,"game":1,"trick":3},"question":"TrumpfOutside","action":"Opportunity","assistance":"AnswerBeforeReveal","assisted":false}},
        {"attempt":1,"event":{"id":{"series":7,"game":1,"trick":3},"question":"TrumpfOutside","action":{"Answer":{"given":4,"correct":false}},"assistance":"AnswerBeforeReveal","assisted":false}}
    ]});
    for version in 1..=5 {
        let mut original = legacy.clone();
        original["format"] = version.into();
        let mut h =
            LearningHistory::read_local(serde_json::to_vec(&original).unwrap().as_slice()).unwrap();
        let events = h.events().to_vec();
        let attempts = h.attempts().to_vec();
        let mut s = fixture(1, false);
        select(&mut s, "CA");
        let a = h.begin_attempt(AttemptKind::Series).unwrap();
        persist(&mut h, a, &s);
        let h = reload(&h);
        assert_eq!(h.events(), events);
        assert_eq!(&h.attempts()[..1], attempts);
        assert_eq!(h.live_abstich_summary()[0].1.unanswered, 1);
        assert_eq!(h.summary().totals.answers, 1);
    }
}

#[test]
fn live_late_coach_results_stay_withheld() {
    let mut s = fixture(1, false);
    s.set_coach_budget(Budget {
        samples: 1,
        nodes_per_task: 500,
    });
    s.execute(Command::RequestAdvice).unwrap();
    let job = s.coach_job().unwrap();
    let id = select(&mut s, "CA");
    // Settings remain available at any time; enabling an aid during the
    // question must not disclose it or introduce a second pending quiz.
    s.execute(Command::SetCoach(s.coach_settings())).unwrap();
    s.execute(Command::SetAssist(crate::AssistSettings {
        counting_aid: true,
        quiz: true,
        ..crate::AssistSettings::default()
    }))
    .unwrap();
    assert_eq!(s.view().assist.counting, crate::CountingState::Off);
    assert!(s.view().assist.quiz.question.is_none());
    let before = s.export_current_recording_privileged().unwrap();
    s.finish_coach(job.run(None)).unwrap();
    assert_eq!(s.view().coach, CoachView::withheld(s.coach_settings()));
    assert!(s.live_abstich().unwrap().evidence.is_none());
    assert_eq!(s.export_current_recording_privileged().unwrap(), before);
    assert_eq!(answer(&mut s, id, A::Possible), R::Correct);
}

// Proven absence (version 2): fixture 4 discards C8 C7 and C9 was played, so
// no Trumpf is unseen; nobody can trump SA.
#[test]
fn live_proven_absence_accepts_absent_and_scores_possible_and_certain_as_overstated_danger() {
    for (given, response) in [
        (A::Absent, R::Correct),
        (A::Possible, R::FalsePresence),
        (A::Certain, R::FalsePresence),
    ] {
        let mut s = fixture(4, false);
        let id = select(&mut s, "SA");
        assert_eq!((id.opponent, id.version), (Some(Seat::Mittelhand), 2));
        let v = s.live_abstich().unwrap();
        assert!(!v.unsupported && v.evidence.is_none() && v.absence.is_none());
        assert_eq!(answer(&mut s, id, given), response);
        let v = s.live_abstich().unwrap();
        let a = v.absence.unwrap();
        assert!(v.evidence.is_none() && a.trumpf_unseen.is_empty());
        let mut h = LearningHistory::new();
        let at = h.begin_attempt(AttemptKind::Series).unwrap();
        persist(&mut h, at, &s);
        let rows = reload(&h).live_abstich_summary();
        assert_eq!(rows[0].1.scored, 1);
        assert_eq!(rows[0].1.correct, u32::from(given == A::Absent));
    }
    // Counting proves absence without a Trumpf count of zero: MH must hold a
    // Herz because HH cannot hold Trumpf and Karo cannot fill MH's hand.
    let mut s = fixture(2, false);
    let id = select(&mut s, "HA");
    assert_eq!((id.opponent, id.version), (Some(Seat::Mittelhand), 2));
    assert_eq!(answer(&mut s, id, A::Absent), R::Correct);
    assert!(
        !s.live_abstich()
            .unwrap()
            .absence
            .unwrap()
            .trumpf_unseen
            .is_empty()
    );
    // Help reveals the facts and stays sticky.
    let mut s = fixture(4, false);
    let id = select(&mut s, "SA");
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.absence.is_some() && v.response.is_none());
}

// Near miss: one unseen Trumpf (C7) that MH may hold: Possible, never Absent.
#[test]
fn live_single_unseen_trumpf_is_a_near_miss_not_absence() {
    let d = deal(
        "CJ SJ HJ DJ CA CT CK CQ C8 SA",
        "C9 HA HT HK HQ H9 DA DK DQ D7",
        "ST SQ S9 S8 SK H8 H7 DT D9 D8",
        "C7 S7",
    );
    let mut s = at_position(
        d,
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["CJ", "C9", "D8"],
    );
    let id = select(&mut s, "SA");
    assert_eq!((id.opponent, id.version), (Some(Seat::Mittelhand), 1));
    assert_eq!(answer(&mut s, id, A::Absent), R::DeniedPossibility);
    assert!(s.live_abstich().unwrap().absence.is_none());
}

// Exhaustive comparison with enumeration of every compatible hidden
// distribution, Farbspiel and Grand, declarer and defender.
#[test]
fn live_absence_proof_matches_enumeration_of_all_compatible_distributions() {
    use skat_analysis::mechanism::absence;
    use skat_analysis::sampling::HiddenCards;
    use skat_core::{Game, Phase, RuleConfig};
    // [Farbe declarer, Farbe defender, Grand declarer, Grand defender] x [absent, present]
    let mut seen = [[0usize; 2]; 4];
    for seed in 0..300u64 {
        let game_type = match seed % 3 {
            0 => GameType::Grand,
            1 => GameType::Farbe(Suit::ALL[(seed / 3 % 4) as usize]),
            _ => GameType::Farbe(Suit::Herz),
        };
        for cards in [13, 16, 19, 22, 25, 28] {
            let mut g = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step) = (0, seed);
            while played < cards && !g.legal_actions().is_empty() {
                let legal = g.legal_actions();
                let a = match g.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(18)) && g.bid() == 0 => {
                        Action::Bid(18)
                    }
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                    _ => {
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                g.apply(a).unwrap();
            }
            let Some(seat) = g.current_seat().filter(|_| g.phase() == Phase::Spiel) else {
                continue;
            };
            let view = g.view(seat);
            let Some(worlds) = HiddenCards::from_view(&view).unwrap().enumerate(20_000) else {
                continue;
            };
            let game = view.contract.unwrap().game;
            let declarer = view.declarer.unwrap();
            let before: Vec<skat_core::Card> =
                view.current_trick.cards.iter().flatten().copied().collect();
            let leader = view.current_trick.leader.unwrap_or(seat);
            for &act in &view.legal_actions {
                let Action::Play(card) = act else { continue };
                let led = before.first().copied().unwrap_or(card);
                let mut best = led;
                for &b in &before {
                    if game.beats(b, best, led) {
                        best = b;
                    }
                }
                let wins = before.is_empty() || game.beats(card, best, led);
                let later: Vec<Seat> = (before.len() + 1..3)
                    .map(|i| Seat::from_index(leader.index() + i))
                    .filter(|&x| seat == declarer || x == declarer)
                    .collect();
                let eligible = !game.is_trump(card)
                    && matches!(card.rank(), skat_core::Rank::Ass | skat_core::Rank::Zehn)
                    && game.follow(led) == game.follow(card)
                    && wins
                    && !later.is_empty();
                let suit = game.cards_of(game.follow(card));
                let none_can = worlds.iter().all(|w| {
                    later.iter().all(|x| {
                        let h = w.hands[x.index()];
                        !((h & suit).is_empty() && !(h & game.trumps()).is_empty())
                    })
                });
                let proof = absence(&view, card);
                assert_eq!(
                    proof.is_some(),
                    eligible && none_can,
                    "seed {seed} {card:?}"
                );
                if let Some(p) = proof {
                    assert_eq!(p.seat, *later.iter().min_by_key(|s| s.index()).unwrap());
                }
                if eligible {
                    let i = usize::from(matches!(game, GameType::Grand)) * 2
                        + usize::from(seat != declarer);
                    seen[i][usize::from(!none_can)] += 1;
                }
            }
        }
    }
    assert!(seen.iter().all(|r| r[0] > 0 && r[1] > 0), "{seen:?}");
}

// Earlier unsupported (version 1) entries for a card that is now provably
// absent still load unchanged; a version 2 entry cannot be tampered into one.
#[test]
fn live_old_unsupported_entry_for_provable_absence_loads_unchanged() {
    let mut s = fixture(4, false);
    let id = select(&mut s, "SA");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    let value = serde_json::to_value(&h).unwrap();
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    let mut old = value.clone();
    old["live_abstich"][0]["observation"]["id"]["version"] = serde_json::json!(1);
    old["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::Value::Null;
    let rows = load(&old).unwrap().live_abstich_summary();
    assert_eq!((rows[0].1.unsupported, rows[0].1.scored), (1, 0));
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["version"] = serde_json::json!(1);
    assert!(load(&bad).is_err());
    assert_eq!(id.version, 2);
    assert!(load(&value).is_ok());
}

// ---- Partner overtaking: the human defends second after the declarer's lead ----

/// Kreuz Hand by Vorhand; trick 2: VH led SK, the human on Mittelhand decides.
fn overtake_fixture() -> Session {
    at_position_as(
        Seat::Mittelhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["CJ", "C9", "D8", "SK"],
    )
}

/// Independent expectation: enumerate every hidden distribution compatible with
/// the human's permitted view and ask whether the partner, playing last, can
/// legally beat the declarer's card that still wins after `card`.
fn enumerated_overtake(view: &PlayerView, card: Card) -> Option<A> {
    enumerated(view, card).flatten()
}
/// `None`: too many distributions to enumerate.
fn enumerated(view: &PlayerView, card: Card) -> Option<Option<A>> {
    use skat_analysis::sampling::HiddenCards;
    let game = view.contract?.game;
    let best = *view.current_trick.cards.iter().flatten().next()?;
    if game.beats(card, best, best) {
        return Some(None);
    }
    let partner = Seat::ALL
        .into_iter()
        .find(|&x| x != view.seat && Some(x) != view.declarer)?;
    let worlds = HiddenCards::from_view(view).ok()?.enumerate(50_000)?;
    let can = |w: &skat_analysis::sampling::World| {
        skat_core::legal_cards(game, w.hands[partner.index()], Some(best))
            .iter()
            .any(|x| game.beats(x, best, best))
    };
    let some = worlds.iter().any(can);
    let all = worlds.iter().all(can);
    Some(match (some, all) {
        (_, true) => Some(A::Certain),
        (true, false) => Some(A::Possible),
        _ => None,
    })
}

#[test]
fn live_overtake_is_its_own_question_with_enumerated_certain_evidence() {
    let mut s = overtake_fixture();
    let view = s.game.view(Seat::Mittelhand);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Overtake);
    for card in s.live_abstich().unwrap().candidates {
        let boundary = s.live_abstich().unwrap().boundary;
        s.execute(Command::SelectLiveAbstich(boundary, card))
            .unwrap();
        let id = s.live_abstich().unwrap().id.unwrap();
        assert_eq!(id.kind, crate::LiveKind::Overtake);
        assert_eq!(id.opponent, Some(Seat::Hinterhand));
        assert_eq!(enumerated_overtake(&view, card), Some(A::Certain));
        let v = s.live_abstich().unwrap();
        assert!(v.overtake.is_none() && v.evidence.is_none() && v.response.is_none());
        assert_eq!(answer(&mut s, id, A::Certain), R::Correct);
        assert_eq!(
            s.live_abstich().unwrap().overtake.unwrap().higher,
            cards("SA ST")
        );
    }
    // Selection and answers never play or change the game.
    assert_eq!(s.game.view(Seat::Mittelhand), view);
}

#[test]
fn live_overtake_answers_help_skip_return_and_stale_commands() {
    let mut s = overtake_fixture();
    let id = select(&mut s, "D7");
    let boundary = s.live_abstich().unwrap().boundary;
    assert_eq!(answer(&mut s, id, A::Possible), R::UnderstatedCertainty);
    // A settled answer cannot change.
    assert_eq!(answer(&mut s, id, A::Certain), R::UnderstatedCertainty);
    let id = select(&mut s, "H9");
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.overtake.is_some() && v.response.is_none());
    assert_eq!(answer(&mut s, id, A::Absent), R::DeniedPossibility);
    let id = select(&mut s, "DQ");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    assert!(s.live_abstich().unwrap().overtake.is_none());
    let id = select(&mut s, "DK");
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(s.live_abstich_observations().len(), 4);
    assert_eq!(
        s.live_abstich_observations()
            .iter()
            .filter(|o| o.response() == R::Unanswered)
            .count(),
        1
    );
    // A card of the old decision is refused after the game moves on.
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("D7")))).unwrap();
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, c("D7"))),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_overtake_is_unsupported_without_a_possible_overtake_and_in_ineligible_modes() {
    // The declarer's SA cannot be beaten: unsupported, never an expected Absent.
    let mut s = at_position_as(
        Seat::Mittelhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["CJ", "C9", "D8", "SK", "D7", "S7", "SA"],
    );
    // Trick 3: Vorhand leads SA; only a Trumpf lead of the partner could beat it.
    let view = s.game.view(Seat::Mittelhand);
    assert_eq!(view.current_trick.len(), 1);
    s.execute(Command::StartLiveAbstich).unwrap();
    let boundary = s.live_abstich().unwrap().boundary;
    for card in s.live_abstich().unwrap().candidates {
        s.execute(Command::SelectLiveAbstich(boundary, card))
            .unwrap();
        let v = s.live_abstich().unwrap();
        assert!(v.unsupported && v.overtake.is_none() && v.id.unwrap().opponent.is_none());
        assert_eq!(enumerated_overtake(&view, card), None);
        assert_eq!(
            s.execute(Command::LiveAbstich(v.id.unwrap(), L::Answer(A::Possible))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    for excluded in 0..3 {
        let mut s = overtake_fixture();
        match excluded {
            0 => s.config.display = TableDisplay::Open,
            1 => s.config.opponents = Opponents::GodMode,
            _ => s.practice = true,
        }
        s.execute(Command::StartLiveAbstich).unwrap();
        let v = s.live_abstich().unwrap();
        assert!(v.unsupported);
        assert_eq!(
            s.execute(Command::SelectLiveAbstich(v.boundary, v.candidates[0])),
            Err(AppError::StaleLiveAbstich)
        );
        assert!(s.live_abstich_observations().is_empty());
    }
}

// Random legal positions: the app's Possible/Certain/unsupported result equals
// the enumeration of every compatible hidden distribution.
#[test]
fn live_overtake_matches_enumeration_of_all_compatible_distributions() {
    let (mut possible, mut certain, mut none, mut skipped) = (0, 0, 0, 0);
    for seed in 0..120u64 {
        let game_type = match seed % 3 {
            0 => GameType::Grand,
            1 => GameType::Farbe(Suit::ALL[(seed / 3 % 4) as usize]),
            _ => GameType::Farbe(Suit::Herz),
        };
        for cards_played in [4, 7, 10, 13, 16, 19, 22, 25] {
            let mut s = Session::new(SessionConfig {
                kontra_re: false,
                ..SessionConfig::default()
            });
            s.dealer = crate::PlayerId(1);
            s.game = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step) = (0, seed);
            let mut stop = false;
            while !stop && !s.game.legal_actions().is_empty() {
                let legal = s.game.legal_actions();
                let a = match s.game.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(18)) && s.game.bid() == 0 => {
                        Action::Bid(18)
                    }
                    Phase::Reizen if legal.contains(&Action::Hold) => Action::Hold,
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                    _ => {
                        let view = s.game.view(Seat::Mittelhand);
                        if played >= cards_played
                            && s.game.current_seat() == Some(Seat::Mittelhand)
                            && view.declarer == Some(Seat::Vorhand)
                            && view.current_trick.len() == 1
                            && view.current_trick.leader == Some(Seat::Vorhand)
                            && legal.len() > 1
                        {
                            stop = true;
                            break;
                        }
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                if s.game.current_seat() == Some(Seat::Mittelhand) {
                    s.execute(Command::Act(a)).unwrap();
                } else {
                    s.apply(a).unwrap();
                }
            }
            if !stop {
                continue;
            }
            let view = s.game.view(Seat::Mittelhand);
            s.execute(Command::StartLiveAbstich).unwrap();
            let boundary = s.live_abstich().unwrap().boundary;
            for card in s.live_abstich().unwrap().candidates {
                s.execute(Command::SelectLiveAbstich(boundary, card))
                    .unwrap();
                let v = s.live_abstich().unwrap();
                let id = v.id.unwrap();
                assert_eq!(id.kind, crate::LiveKind::Overtake);
                let Some(want) = enumerated(&view, card) else {
                    skipped += 1;
                    continue;
                };
                assert_eq!(v.unsupported, want.is_none(), "seed {seed} {card:?}");
                let Some(want) = want else {
                    none += 1;
                    continue;
                };
                assert_eq!(answer(&mut s, id, want), R::Correct, "seed {seed} {card:?}");
                if want == A::Certain {
                    certain += 1;
                } else {
                    possible += 1;
                }
            }
        }
    }
    assert!(
        possible > 0 && certain > 0 && none > 0,
        "{possible} {certain} {none} {skipped}"
    );
}

#[test]
fn live_overtake_persists_with_its_own_denominators_and_migrates() {
    let mut s = overtake_fixture();
    let id = select(&mut s, "D7");
    assert_eq!(answer(&mut s, id, A::Certain), R::Correct);
    select(&mut s, "H9");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_overtake_summary(),
        h.live_overtake_summary(),
    ] {
        assert_eq!(
            (rows[0].1.presented, rows[0].1.correct, rows[0].1.unanswered),
            (2, 1, 1)
        );
    }
    // The Abstich denominators are untouched.
    assert_eq!(reload(&h).live_abstich_summary()[0].1.presented, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind.
    let mut old = value.clone();
    old["format"] = serde_json::json!(8);
    assert!(load(&old).is_err());
    // Tampered target or version is refused.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::json!("Vorhand");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["version"] = serde_json::json!(2);
    assert!(load(&bad).is_err());
    // An Abstich entry recorded before the kind existed (no field) reads unchanged,
    // even if it was an unsupported selection at what is now an overtake position.
    let mut legacy = value.clone();
    legacy["format"] = serde_json::json!(8);
    for e in legacy["live_abstich"].as_array_mut().unwrap() {
        let id = e["observation"]["id"].as_object_mut().unwrap();
        id.remove("kind");
        id.insert("opponent".into(), serde_json::Value::Null);
        e["observation"]["given"] = serde_json::Value::Null;
        e["observation"]["assisted"] = serde_json::json!(false);
    }
    let rows = load(&legacy).unwrap().live_abstich_summary();
    assert_eq!((rows[0].1.presented, rows[0].1.unsupported), (2, 2));
    assert_eq!(
        load(&legacy).unwrap().live_overtake_summary()[0]
            .1
            .presented,
        0
    );
}

// ---- Observation step after an unaided answer (#546) ----

fn with_step(mut s: Session) -> Session {
    s.offer_live_observation_step();
    s
}
fn observe(s: &mut Session, id: LiveAbstichId, o: Observation) -> Result<(), AppError> {
    s.execute(Command::LiveAbstich(id, L::Observe(o)))
        .map(|_| ())
}
fn step_view(s: &Session) -> crate::training::ObservationView {
    s.live_abstich().unwrap().observation.unwrap()
}

#[test]
fn live_step_withholds_feedback_and_never_changes_the_stored_answer() {
    let mut plain = fixture(1, false);
    let id = select(&mut plain, "CA");
    let expected = answer(&mut plain, id, A::Possible);
    let mut s = with_step(fixture(1, false));
    let id = select(&mut s, "CA");
    assert!(s.live_abstich().unwrap().observation.is_none());
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.evidence.is_none() && v.response.is_none() && !v.assisted);
    let step = v.observation.unwrap();
    assert!(step.pending && step.response.is_none() && !step.options.is_empty());
    // The answer is already stored and scored; return keeps the open step.
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    assert_eq!(h.live_abstich_summary()[0].1.correct, 1);
    assert!(h.live_observation_entries().is_empty());
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(select(&mut s, "CA"), id);
    assert!(step_view(&s).pending);
    // Options never name a hidden card; an outside option is refused.
    let outside = skat_core::CardSet::ALL
        .into_iter()
        .find(|k| !step.options.contains(&Observation::Card(*k)))
        .unwrap();
    assert_eq!(
        observe(&mut s, id, Observation::Card(outside)),
        Err(AppError::StaleLiveAbstich)
    );
    assert!(step_view(&s).pending);
    let accepted = live_position(&s.live_abstich.observations[0]).accepted_observations();
    let other = step
        .options
        .iter()
        .copied()
        .find(|o| !accepted.contains(o))
        .unwrap();
    observe(&mut s, id, other).unwrap();
    let v = s.live_abstich().unwrap();
    assert_eq!(v.response, Some(expected));
    assert!(v.evidence.is_some());
    let step = v.observation.unwrap();
    assert!(!step.pending && !step.matching);
    // A second response is refused and changes nothing.
    assert_eq!(
        observe(&mut s, id, accepted[0]),
        Err(AppError::StaleLiveAbstich)
    );
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    assert_eq!(h.live_observation_entries().len(), 1);
    let counts = h.live_observation_counts(crate::LiveKind::Abstich);
    assert_eq!(
        (counts.responses, counts.chosen, counts.matching),
        (1, 1, 0)
    );
    assert_eq!(
        h.live_observation_counts(crate::LiveKind::Overtake)
            .responses,
        0
    );
    assert_eq!(h.live_abstich_summary()[0].1.correct, 1);
    assert_eq!(reload(&h), h);
}

#[test]
fn live_step_skip_help_stale_and_unaided_only() {
    // Skip settles the step only.
    let mut s = with_step(fixture(1, false));
    let id = select(&mut s, "CA");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Certain)))
        .unwrap();
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let v = s.live_abstich().unwrap();
    assert_eq!(v.response, Some(R::OverstatedCertainty));
    assert_eq!(
        v.observation.unwrap().response,
        Some(ObservationResponse::Skipped)
    );
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    assert_eq!(
        h.live_observation_counts(crate::LiveKind::Abstich).skipped,
        1
    );
    // Help in the step reveals the feedback, marks only the response, and the
    // choice stays possible.
    let mut s = with_step(fixture(1, false));
    let id = select(&mut s, "CA");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.evidence.is_some() && !v.assisted && v.observation.unwrap().pending);
    let pick = live_position(&s.live_abstich.observations[0]).accepted_observations()[0];
    observe(&mut s, id, pick).unwrap();
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    assert!(
        h.live_abstich_summary()[0].1.correct == 1 && h.live_abstich_summary()[1].1.presented == 0
    );
    let counts = h.live_observation_counts(crate::LiveKind::Abstich);
    assert_eq!((counts.matching, counts.unaided_chosen), (1, 0));
    // An assisted answer gets no step; observing outside a step is stale.
    let mut s = with_step(fixture(1, false));
    let id = select(&mut s, "CA");
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    assert!(s.live_abstich().unwrap().observation.is_none());
    assert_eq!(
        observe(&mut s, id, Observation::OwnHand),
        Err(AppError::StaleLiveAbstich)
    );
    // Without the switch, nothing changes for a frontend that has no step.
    let mut s = fixture(1, false);
    let id = select(&mut s, "CA");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    assert!(s.live_abstich().unwrap().observation.is_none());
    // Advancing the decision invalidates the old step.
    let mut s = with_step(fixture(1, false));
    let id = select(&mut s, "CA");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("CA")))).unwrap();
    assert_eq!(
        observe(&mut s, id, Observation::OwnHand),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_step_overtake_persists_with_own_counts_and_rejects_tampering() {
    let mut s = with_step(overtake_fixture());
    let id = select(&mut s, "D7");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Certain)))
        .unwrap();
    assert!(step_view(&s).pending && s.live_abstich().unwrap().overtake.is_none());
    let pick = live_position(&s.live_abstich.observations[0]).accepted_observations()[0];
    observe(&mut s, id, pick).unwrap();
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    assert_eq!(
        h.live_observation_counts(crate::LiveKind::Overtake)
            .matching,
        1
    );
    assert_eq!(
        h.live_observation_counts(crate::LiveKind::Abstich)
            .responses,
        0
    );
    let summary = reload(&h).summary();
    assert_eq!(summary.overtake_observation_responses.responses, 1);
    assert_eq!(summary.live_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain responses; a file without them migrates.
    let mut old = value.clone();
    old["format"] = serde_json::json!(9);
    assert!(load(&old).is_err());
    old.as_object_mut().unwrap().remove("live_observations");
    assert_eq!(load(&old).unwrap().live_observation_entries().len(), 0);
    // `matching` must follow the shared accepted set.
    let mut bad = value.clone();
    bad["live_observations"][0]["matching"] = serde_json::json!(false);
    assert!(load(&bad).is_err());
    // A response needs its stored, unaided answer.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::Value::Null;
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["assisted"] = serde_json::json!(true);
    assert!(load(&bad).is_err());
    // Reset forgets the responses with everything else.
    let mut h = reload(&h);
    h.reset();
    assert!(h.live_observation_entries().is_empty());
}

// ---- Who leads next: the human defends last in the trick (#556) ----

/// Kreuz Hand by Vorhand; trick 2: VH led SK, MH played D7, the human on
/// Hinterhand must follow suit with ST SQ S9 S8 S7.
fn next_lead_fixture() -> Session {
    at_position_as(
        Seat::Hinterhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["CJ", "C9", "D8", "SK", "D7"],
    )
}

fn lead(leader: Seat, declarer_position: u8) -> A {
    A::NextLead(skat_analysis::mechanism::NextLead {
        leader,
        declarer_position,
    })
}

#[test]
fn live_next_lead_is_its_own_question_scored_against_the_exact_seats() {
    let mut s = next_lead_fixture();
    let view = s.game.view(Seat::Hinterhand);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::NextLead);
    for (card, want) in [
        ("ST", lead(Seat::Hinterhand, 2)),
        ("SQ", lead(Seat::Vorhand, 1)),
        ("S9", lead(Seat::Vorhand, 1)),
    ] {
        let boundary = s.live_abstich().unwrap().boundary;
        s.execute(Command::SelectLiveAbstich(boundary, c(card)))
            .unwrap();
        let id = s.live_abstich().unwrap().id.unwrap();
        assert_eq!(id.kind, crate::LiveKind::NextLead);
        // The target is the declarer, never the answer.
        assert_eq!(id.opponent, Some(Seat::Vorhand));
        let v = s.live_abstich().unwrap();
        assert!(v.next_lead.is_none() && v.response.is_none() && !v.unsupported);
        // Wrong in position, wrong in seat, then exact.
        let other = lead(Seat::Mittelhand, 3);
        assert_eq!(answer(&mut s, id, other), R::Incorrect);
        assert_eq!(
            s.live_abstich().unwrap().next_lead.map(A::NextLead),
            Some(want)
        );
    }
    let id = select(&mut s, "S8");
    assert_eq!(answer(&mut s, id, lead(Seat::Vorhand, 1)), R::Correct);
    // The three conditional answers and impossible positions are refused.
    let id = select(&mut s, "S7");
    for bad in [
        A::Possible,
        A::Certain,
        A::Absent,
        A::Count(1),
        lead(Seat::Vorhand, 0),
        lead(Seat::Vorhand, 4),
    ] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(bad))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    // Selection and answers never play or change the game.
    assert_eq!(s.game.view(Seat::Hinterhand), view);
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        None,
        "unsettled"
    );
}

#[test]
fn live_next_lead_help_skip_return_stale_and_ineligible() {
    let mut s = next_lead_fixture();
    let id = select(&mut s, "ST");
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.next_lead.is_some() && v.response.is_none());
    assert_eq!(answer(&mut s, id, lead(Seat::Hinterhand, 2)), R::Correct);
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::NextLead)
    );
    let id = select(&mut s, "SQ");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let v = s.live_abstich().unwrap();
    assert_eq!(v.response, Some(R::Skipped));
    assert!(v.next_lead.is_none());
    let id = select(&mut s, "S9");
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(s.live_abstich_observations().len(), 3);
    // A stale boundary or identity is refused after the game moves on.
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("S9")))).unwrap();
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, c("S8"))),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    for excluded in 0..3 {
        let mut s = next_lead_fixture();
        match excluded {
            0 => s.config.display = TableDisplay::Open,
            1 => s.config.opponents = Opponents::GodMode,
            _ => s.practice = true,
        }
        s.execute(Command::StartLiveAbstich).unwrap();
        let v = s.live_abstich().unwrap();
        assert!(v.unsupported);
        assert_eq!(
            s.execute(Command::SelectLiveAbstich(v.boundary, v.candidates[0])),
            Err(AppError::StaleLiveAbstich)
        );
        assert!(s.live_abstich_observations().is_empty());
    }
}

#[test]
fn live_next_lead_is_unsupported_in_the_last_trick() {
    let mut checked = 0;
    for seed in 0..40u64 {
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId(0);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        let mut step = seed;
        while !s.game.legal_actions().is_empty() {
            let legal = s.game.legal_actions();
            let view = s.game.view(Seat::Hinterhand);
            if view.phase == Phase::Spiel
                && s.game.current_seat() == Some(Seat::Hinterhand)
                && view.declarer.is_some_and(|d| d != Seat::Hinterhand)
                && view.current_trick.len() == 2
                && view.hand.len() == 1
            {
                s.execute(Command::StartLiveAbstich).unwrap();
                let v = s.live_abstich().unwrap();
                assert!(v.unsupported);
                assert_eq!(
                    s.execute(Command::SelectLiveAbstich(v.boundary, v.candidates[0])),
                    Err(AppError::StaleLiveAbstich)
                );
                checked += 1;
                break;
            }
            let a = match s.game.phase() {
                Phase::Reizen if legal.contains(&Action::Bid(18)) && s.game.bid() == 0 => {
                    Action::Bid(18)
                }
                Phase::Reizen if legal.contains(&Action::Hold) => Action::Hold,
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme => Action::Hand,
                Phase::Ansage => Action::Announce(Announcement::plain(GameType::Grand)),
                _ => {
                    step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    legal[(step >> 33) as usize % legal.len()]
                }
            };
            if s.game.current_seat() == Some(Seat::Hinterhand) {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
    }
    assert!(checked > 0);
}

// Random legal positions: the exact seats equal core's trick winner.
#[test]
fn live_next_lead_matches_core_trick_winner_on_random_positions() {
    let (mut checked, mut leads_self, mut leads_declarer) = (0, 0, 0);
    for seed in 0..150u64 {
        let game_type = match seed % 3 {
            0 => GameType::Grand,
            1 => GameType::Farbe(Suit::ALL[(seed / 3 % 4) as usize]),
            _ => GameType::Farbe(Suit::Herz),
        };
        for cards_played in [5, 8, 11, 14, 17, 20, 23, 26] {
            let mut s = Session::new(SessionConfig {
                kontra_re: false,
                ..SessionConfig::default()
            });
            s.dealer = crate::PlayerId(0);
            let human = Seat::Hinterhand;
            assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
            s.game = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step) = (0, seed);
            let mut stop = false;
            while !stop && !s.game.legal_actions().is_empty() {
                let legal = s.game.legal_actions();
                let a = match s.game.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(18)) && s.game.bid() == 0 => {
                        Action::Bid(18)
                    }
                    Phase::Reizen if legal.contains(&Action::Hold) => Action::Hold,
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                    _ => {
                        let view = s.game.view(human);
                        if played >= cards_played
                            && s.game.current_seat() == Some(human)
                            && view.declarer.is_some_and(|d| d != human)
                            && view.current_trick.len() == 2
                            && legal.len() > 1
                        {
                            stop = true;
                            break;
                        }
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                if s.game.current_seat() == Some(human) {
                    s.execute(Command::Act(a)).unwrap();
                } else {
                    s.apply(a).unwrap();
                }
            }
            if !stop {
                continue;
            }
            let view = s.game.view(human);
            let game = view.contract.unwrap().game;
            let declarer = view.declarer.unwrap();
            let leader = view.current_trick.leader.unwrap();
            let [Some(first), Some(second), None] = view.current_trick.cards else {
                panic!("two cards on the table");
            };
            s.execute(Command::StartLiveAbstich).unwrap();
            let boundary = s.live_abstich().unwrap().boundary;
            for card in s.live_abstich().unwrap().candidates {
                s.execute(Command::SelectLiveAbstich(boundary, card))
                    .unwrap();
                let id = s.live_abstich().unwrap().id.unwrap();
                assert_eq!(id.kind, crate::LiveKind::NextLead);
                // Independent of the analysis: play the trick out in core.
                let winner = (0..3)
                    .map(|i| Seat::from_index(leader.index() + i))
                    .zip([first, second, card])
                    .reduce(|best, x| {
                        if game.beats(x.1, best.1, first) {
                            x
                        } else {
                            best
                        }
                    })
                    .unwrap()
                    .0;
                let position = ((declarer.index() + 3 - winner.index()) % 3 + 1) as u8;
                assert_eq!(
                    answer(&mut s, id, lead(winner, position)),
                    R::Correct,
                    "seed {seed} {card:?}"
                );
                assert_eq!(
                    answer(&mut s, id, lead(winner, position % 3 + 1)),
                    R::Correct,
                    "settled answers never change"
                );
                checked += 1;
                leads_self += usize::from(winner == human);
                leads_declarer += usize::from(winner == declarer);
            }
        }
    }
    assert!(
        checked > 100 && leads_self > 0 && leads_declarer > 0,
        "{checked} {leads_self} {leads_declarer}"
    );
}

#[test]
fn live_next_lead_persists_with_its_own_denominators_and_migrates() {
    let mut s = with_step(next_lead_fixture());
    let id = select(&mut s, "ST");
    s.execute(Command::LiveAbstich(
        id,
        L::Answer(lead(Seat::Hinterhand, 2)),
    ))
    .unwrap();
    assert!(step_view(&s).pending && s.live_abstich().unwrap().next_lead.is_none());
    let pick = live_position(&s.live_abstich.observations[0]).accepted_observations()[0];
    observe(&mut s, id, pick).unwrap();
    let id = select(&mut s, "SQ");
    s.execute(Command::LiveAbstich(
        id,
        L::Answer(lead(Seat::Mittelhand, 3)),
    ))
    .unwrap();
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select(&mut s, "S9");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_next_lead_summary(),
        h.live_next_lead_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!(
            (c.presented, c.scored, c.correct, c.incorrect, c.unanswered),
            (3, 2, 1, 1, 1)
        );
    }
    assert_eq!(reload(&h).live_abstich_summary()[0].1.presented, 0);
    assert_eq!(reload(&h).live_overtake_summary()[0].1.presented, 0);
    let summary = reload(&h).summary();
    assert_eq!(summary.live_next_lead[0].presented, 3);
    assert_eq!(summary.next_lead_observation_responses.responses, 2);
    assert_eq!(summary.live_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 10] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(10);
    assert_eq!(
        load(&empty).unwrap().live_next_lead_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, and the target to the declarer.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::json!("Possible");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::json!("Hinterhand");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["version"] = serde_json::json!(2);
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] =
        serde_json::to_value(lead(Seat::Vorhand, 7)).unwrap();
    assert!(load(&bad).is_err());
    // A stored Abstich entry at this position (older format) keeps its kind.
    let mut legacy = value.clone();
    legacy["format"] = serde_json::json!(8);
    legacy["live_observations"] = serde_json::json!([]);
    for e in legacy["live_abstich"].as_array_mut().unwrap() {
        let id = e["observation"]["id"].as_object_mut().unwrap();
        id.remove("kind");
        id.insert("opponent".into(), serde_json::Value::Null);
        e["observation"]["given"] = serde_json::Value::Null;
        e["observation"]["assisted"] = serde_json::json!(false);
        e["observation"]["skipped"] = serde_json::json!(false);
    }
    let rows = load(&legacy).unwrap().live_abstich_summary();
    assert_eq!((rows[0].1.presented, rows[0].1.unsupported), (3, 3));
}

// --- Null declarer: can a later defender still take the trick? (#557) ------

/// Null Hand; the human declares from Vorhand and leads. Hearts and clubs
/// leave Possible, Certain and Absent (SA) for different cards.
fn null_first_seat() -> Session {
    at_position(
        deal(
            "C7 C9 CK H8 HQ S7 SA D8 DT DA",
            "C8 CT CA H7 H9 HJ S8 SQ DQ DK",
            "CJ CQ HT HK HA S9 ST SJ D9 DJ",
            "D7 SK",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Null)),
        ],
        vec![],
    )
}

/// After a lost first trick Hinterhand leads CQ: the human is second.
fn null_second_seat() -> Session {
    at_position(
        deal(
            "C7 C9 CK H8 HQ S7 SA D8 DT DA",
            "C8 CT CA H7 H9 HJ S8 SQ DQ DK",
            "CJ CQ HT HK HA S9 ST SJ D9 DJ",
            "D7 SK",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Null)),
        ],
        vec!["C7", "C8", "CJ", "CQ"],
    )
}

#[test]
fn live_null_overtake_asks_possible_certain_absent_from_the_first_seat() {
    let mut s = null_first_seat();
    let view = s.game.view(Seat::Vorhand);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
    for (card, _want, wrong) in [
        ("SA", A::Absent, A::Possible),
        ("CK", A::Possible, A::Certain),
        ("S7", A::Certain, A::Absent),
    ] {
        let boundary = s.live_abstich().unwrap().boundary;
        s.execute(Command::SelectLiveAbstich(boundary, c(card)))
            .unwrap();
        let id = s.live_abstich().unwrap().id.unwrap();
        assert_eq!(id.kind, crate::LiveKind::NullOvertake);
        // Mittelhand is the first defender playing later.
        assert_eq!(id.opponent, Some(Seat::Mittelhand));
        let v = s.live_abstich().unwrap();
        assert!(v.null_overtake.is_none() && v.response.is_none() && !v.unsupported);
        assert_ne!(answer(&mut s, id, wrong), R::Correct);
        let shown = s.live_abstich().unwrap().null_overtake.unwrap();
        assert_eq!(shown.later, vec![Seat::Mittelhand, Seat::Hinterhand]);
        assert_eq!(shown.card, c(card));
    }
    // The answers are scored once; a fresh question is Correct when exact.
    for (card, want) in [("SA", A::Absent), ("CK", A::Possible), ("S7", A::Certain)] {
        let mut s = null_first_seat();
        let id = select(&mut s, card);
        assert_eq!(answer(&mut s, id, want), R::Correct, "{card}");
    }
    // The next-lead and count answers are not accepted here.
    let mut s = null_first_seat();
    let id = select(&mut s, "S7");
    for bad in [A::Count(1), lead(Seat::Vorhand, 1)] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(bad))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    // Nothing plays or changes the game.
    assert_eq!(s.game.view(Seat::Vorhand), view);
}

#[test]
fn live_null_overtake_in_the_second_seat_and_unsupported_modes() {
    let mut s = null_second_seat();
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
    // CK takes the trick so far; only Mittelhand plays later.
    let id = select(&mut s, "CK");
    assert_eq!(id.opponent, Some(Seat::Mittelhand));
    assert_eq!(answer(&mut s, id, A::Possible), R::Correct);
    assert_eq!(
        s.live_abstich().unwrap().null_overtake.unwrap().later,
        vec![Seat::Mittelhand]
    );
    // C9 does not win the trick so far: unsupported, nothing to answer.
    let id = select(&mut s, "C9");
    let v = s.live_abstich().unwrap();
    assert!(v.unsupported && id.opponent.is_none());
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(A::Possible))),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_null_overtake_help_skip_return_stale_and_family() {
    let mut s = null_first_seat();
    let id = select(&mut s, "CK");
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.null_overtake.is_some() && v.response.is_none());
    assert_eq!(
        answer(&mut s, id, A::Possible),
        R::Correct,
        "assisted answers are still settled"
    );
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::NullOvertaking)
    );
    let id = select(&mut s, "S7");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    // A stale boundary or another card's identity is refused.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(
            (boundary.0, boundary.1, boundary.2 + 1),
            c("S7")
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Defenders, the last seat and Null Ouvert stay unsupported.
    let mut defender = at_position_as(
        Seat::Hinterhand,
        deal(
            "C7 C9 CK H8 HQ S7 SA D8 DT DA",
            "C8 CT CA H7 H9 HJ S8 SQ DQ DK",
            "CJ CQ HT HK HA S9 ST SJ D9 DJ",
            "D7 SK",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Null)),
        ],
        vec!["C7", "C8"],
    );
    defender.execute(Command::StartLiveAbstich).unwrap();
    assert!(defender.live_abstich().unwrap().unsupported);
    assert_eq!(
        defender.execute(Command::SelectLiveAbstich(
            defender.live_abstich().unwrap().boundary,
            c("CJ")
        )),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_null_overtake_matches_enumeration_of_every_distribution() {
    use skat_analysis::mechanism::Overtaking;
    use skat_analysis::sampling::HiddenCards;
    let (mut checked, mut seen) = (0, [0usize; 3]);
    for seed in 0..400u64 {
        for cards_played in [0, 3, 6, 9, 12, 15, 18, 21, 24] {
            let mut s = Session::new(SessionConfig {
                kontra_re: false,
                ..SessionConfig::default()
            });
            s.dealer = crate::PlayerId(1);
            let human = Seat::Mittelhand;
            assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
            s.game = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step, mut stop) = (0, seed, false);
            while !stop && !s.game.legal_actions().is_empty() {
                let legal = s.game.legal_actions();
                let a = match s.game.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                        Action::Bid(23)
                    }
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(GameType::Null)),
                    _ => {
                        let view = s.game.view(human);
                        if played >= cards_played
                            && s.game.current_seat() == Some(human)
                            && view.current_trick.len() < 2
                            && legal.len() > 1
                        {
                            stop = true;
                            break;
                        }
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                if s.game.current_seat() == Some(human) {
                    s.execute(Command::Act(a)).unwrap();
                } else {
                    s.apply(a).unwrap();
                }
            }
            let view = s.game.view(human);
            if !stop || view.declarer != Some(human) {
                continue;
            }
            let worlds = HiddenCards::from_view(&view)
                .ok()
                .and_then(|h| h.enumerate(100_000));
            let Some(worlds) = worlds else { continue };
            let before: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
            let led = before.first().copied();
            let leader = view.current_trick.leader.unwrap_or(human);
            let later: Vec<Seat> = (before.len() + 1..3)
                .map(|i| Seat::from_index(leader.index() + i))
                .collect();
            s.execute(Command::StartLiveAbstich).unwrap();
            let boundary = s.live_abstich().unwrap().boundary;
            for card in s.live_abstich().unwrap().candidates {
                s.execute(Command::SelectLiveAbstich(boundary, card))
                    .unwrap();
                let id = s.live_abstich().unwrap().id.unwrap();
                assert_eq!(id.kind, crate::LiveKind::NullOvertake);
                let led = led.unwrap_or(card);
                let wins = before
                    .iter()
                    .all(|&b| !GameType::Null.beats(b, card, led) || b == card);
                if !wins {
                    assert!(id.opponent.is_none(), "seed {seed} {card:?}");
                    continue;
                }
                let takes = |w: &skat_analysis::sampling::World| {
                    later.iter().any(|x| {
                        skat_core::legal_cards(GameType::Null, w.hands[x.index()], Some(led))
                            .iter()
                            .any(|h| GameType::Null.beats(h, card, led))
                    })
                };
                let n = worlds.iter().filter(|w| takes(w)).count();
                let outcome = match n {
                    0 => Overtaking::Never,
                    n if n == worlds.len() => Overtaking::Certain,
                    _ => Overtaking::Possible,
                };
                seen[outcome as usize] += 1;
                let want = match outcome {
                    Overtaking::Never => A::Absent,
                    Overtaking::Possible => A::Possible,
                    Overtaking::Certain => A::Certain,
                };
                assert_eq!(id.opponent, Some(later[0]));
                assert_eq!(answer(&mut s, id, want), R::Correct, "seed {seed} {card:?}");
                checked += 1;
            }
        }
    }
    assert!(
        checked > 100 && seen.iter().all(|&n| n > 0),
        "{checked} {seen:?}"
    );
}

#[test]
fn live_null_overtake_persists_with_its_own_denominators_and_migrates() {
    let mut s = with_step(null_first_seat());
    let id = select(&mut s, "CK");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    // The observation step offers what the shared catalogue position names.
    assert!(step_view(&s).pending && s.live_abstich().unwrap().null_overtake.is_none());
    let pick = live_position(&s.live_abstich.observations[0]).accepted_observations()[0];
    observe(&mut s, id, pick).unwrap();
    let id = select(&mut s, "S7");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Absent)))
        .unwrap();
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select(&mut s, "SA");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_null_overtake_summary(),
        h.live_null_overtake_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (3, 2, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_overtake_summary(),
        reload(&h).live_next_lead_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    let summary = reload(&h).summary();
    assert_eq!(summary.live_null_overtake[0].presented, 3);
    assert_eq!(summary.null_overtake_observation_responses.responses, 2);
    assert_eq!(summary.live_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 10, 11] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(11);
    assert_eq!(
        load(&empty).unwrap().live_null_overtake_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, and the kind to the game.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] =
        serde_json::json!({"NextLead": {"leader": "Vorhand", "declarer_position": 1}});
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["kind"] = serde_json::json!("Abstich");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::json!("Vorhand");
    assert!(load(&bad).is_err());
}

// --- Null defender: can the declarer still stay under? (#568) --------------

const NULL_DEAL: [&str; 4] = [
    "C7 C9 CK H8 HQ S7 SA D8 DT DA",
    "C8 CT CA H7 H9 HJ S8 SQ DQ DK",
    "CJ CQ HT HK HA S9 ST SJ D9 DJ",
    "D7 SK",
];

fn null_defender(human: Seat, plays: Vec<&str>) -> Session {
    at_position_as(
        human,
        deal(NULL_DEAL[0], NULL_DEAL[1], NULL_DEAL[2], NULL_DEAL[3]),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Null)),
        ],
        plays,
    )
}

/// Hinterhand wins the first trick and leads: the declarer plays second.
fn null_defender_lead() -> Session {
    null_defender(Seat::Hinterhand, vec!["C7", "C8", "CJ"])
}

/// Mittelhand wins the first trick and leads: Hinterhand, the partner, plays
/// between the human and the declarer.
fn null_defender_between() -> Session {
    null_defender(Seat::Mittelhand, vec!["C7", "CA", "CJ"])
}

/// Mittelhand leads a Herz; the human on Hinterhand plays second, the declarer last.
fn null_defender_second() -> Session {
    null_defender(Seat::Hinterhand, vec!["C7", "CA", "CJ", "H7"])
}

/// Hinterhand wins the first trick with the Kreuz Ass and leads; every card of
/// the declarer's is above any card of the same suit that Hinterhand holds,
/// so the declarer takes the trick whatever is led.
fn null_defender_forced() -> Session {
    at_position_as(
        Seat::Hinterhand,
        deal(
            "CT HQ HK HA SK SA DJ DQ DK DA",
            "C7 C8 CJ CQ S7 S8 S9 D7 D8 D9",
            "CA H7 H8 H9 HT HJ ST SJ SQ DT",
            "C9 CK",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Null)),
        ],
        vec!["CT", "C8", "CA"],
    )
}

/// The exact result by enumeration of every compatible distribution of the
/// hidden cards: the declarer stays under after every legal reply of a partner
/// playing between.
/// `None` where the hidden cards allow too many distributions to enumerate.
fn enumerated_stay(s: &Session, card: Card) -> Option<skat_analysis::mechanism::Staying> {
    use skat_analysis::mechanism::Staying;
    use skat_analysis::sampling::HiddenCards;
    let me = human_seat(s);
    let view = s.game.view(me);
    let declarer = view.declarer.unwrap();
    let worlds = HiddenCards::from_view(&view).unwrap().enumerate(100_000)?;
    let before: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    let led = before.first().copied().unwrap_or(card);
    let leader = view.current_trick.leader.unwrap_or(me);
    let partner = Seat::ALL
        .into_iter()
        .find(|&x| x != me && x != declarer)
        .unwrap();
    let declarer_pos = (declarer.index() + 3 - leader.index()) % 3;
    let beats = |a: Card, b: Card| GameType::Null.beats(a, b, led);
    let best = |cards: &[Card]| {
        cards
            .iter()
            .fold(led, |b, &c| if beats(c, b) { c } else { b })
    };
    let stays = |hand: skat_core::CardSet, table: &[Card]| {
        let top = best(table);
        skat_core::legal_cards(GameType::Null, hand, Some(led))
            .iter()
            .any(|h| !beats(h, top))
    };
    let n = worlds
        .iter()
        .filter(|w| {
            let table: Vec<Card> = before.iter().copied().chain([card]).collect();
            let hand = w.hands[declarer.index()];
            if declarer_pos == 2 && before.is_empty() {
                let replies =
                    skat_core::legal_cards(GameType::Null, w.hands[partner.index()], Some(led));
                replies.iter().all(|r| {
                    let mut t = table.clone();
                    t.push(r);
                    stays(hand, &t)
                })
            } else {
                stays(hand, &table)
            }
        })
        .count();
    Some(match n {
        0 => Staying::Never,
        n if n == worlds.len() => Staying::Certain,
        _ => Staying::Possible,
    })
}

/// The exact result of the shared analysis, for positions too early to enumerate.
fn analysed_stay(s: &Session, card: Card) -> skat_analysis::mechanism::Staying {
    let view = s.game.view(human_seat(s));
    skat_analysis::mechanism::null_stay_under(&view, card)
        .unwrap()
        .outcome
}

fn stay_answer(o: skat_analysis::mechanism::Staying) -> A {
    use skat_analysis::mechanism::Staying;
    match o {
        Staying::Never => A::Absent,
        Staying::Possible => A::Possible,
        Staying::Certain => A::Certain,
    }
}

#[test]
fn live_null_stay_asks_possible_certain_absent_of_every_defender_position() {
    let mut seen: Vec<A> = Vec::new();
    for make in [
        null_defender_lead,
        null_defender_between,
        null_defender_second,
    ] {
        let mut s = make();
        let view = s.game.view(human_seat(&s));
        s.execute(Command::StartLiveAbstich).unwrap();
        assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::NullStay);
        let candidates = s.live_abstich().unwrap().candidates;
        assert!(candidates.len() > 1);
        for card in candidates {
            let mut s = make();
            let id = select_card(&mut s, card);
            assert_eq!(id.kind, crate::LiveKind::NullStay);
            assert_eq!(
                id.opponent,
                Some(Seat::Vorhand),
                "the declarer is the target"
            );
            let v = s.live_abstich().unwrap();
            assert!(v.null_stay.is_none() && v.response.is_none() && !v.unsupported);
            let want = stay_answer(analysed_stay(&s, card));
            seen.push(want);
            assert_eq!(answer(&mut s, id, want), R::Correct, "{card:?}");
            assert!(s.live_abstich().unwrap().null_stay.is_some());
            assert_eq!(
                s.live_abstich().unwrap().practice_family(),
                Some(crate::practice_catalogue::PracticeFamily::NullDefender)
            );
            // The other answers of the kind are scored, never accepted blindly.
            let mut s = make();
            let id = select_card(&mut s, card);
            let wrong = [A::Possible, A::Certain, A::Absent]
                .into_iter()
                .find(|&a| a != want)
                .unwrap();
            assert_ne!(answer(&mut s, id, wrong), R::Correct);
        }
        // Nothing plays or changes the game.
        assert_eq!(s.game.view(human_seat(&s)), view);
    }
    assert!(
        seen.contains(&A::Possible) && seen.contains(&A::Certain),
        "{seen:?}"
    );
}

fn select_card(s: &mut Session, card: Card) -> LiveAbstichId {
    s.execute(Command::StartLiveAbstich).unwrap();
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveAbstich(boundary, card))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

#[test]
fn live_null_stay_help_skip_return_stale_and_unsupported_modes() {
    let mut s = null_defender_lead();
    let id = select(&mut s, "CQ");
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.null_stay.is_some() && v.response.is_none());
    let want = stay_answer(analysed_stay(&s, c("CQ")));
    // Hand-derived: the declarer may hold Kreuz 9 or 10, or only King and Ass.
    assert_eq!(want, A::Possible);
    assert_eq!(answer(&mut s, id, want), R::Correct);
    let id = select(&mut s, "HA");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    // The count and next-lead answers are not accepted by this kind.
    let id = select(&mut s, "HK");
    for bad in [A::Count(1), lead(Seat::Vorhand, 1)] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(bad))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    // A stale boundary is refused.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(
            (boundary.0, boundary.1, boundary.2 + 1),
            c("HK")
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Returning restores the game action; the declarer, a defender playing
    // after the declarer and the last decision stay unsupported.
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("CQ")))).unwrap();
    let mut declarer = null_first_seat();
    declarer.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        declarer.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
    let mut after = null_defender(Seat::Hinterhand, vec!["C7", "C8"]);
    after.execute(Command::StartLiveAbstich).unwrap();
    assert!(after.live_abstich().unwrap().unsupported);
    assert_eq!(
        after.execute(Command::SelectLiveAbstich(
            after.live_abstich().unwrap().boundary,
            c("CJ")
        )),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_null_stay_matches_enumeration_of_every_distribution() {
    use skat_analysis::mechanism::Staying;
    let (mut checked, mut seen) = (0, [0usize; 3]);
    for seed in 0..400u64 {
        for cards_played in [0, 3, 6, 9, 12, 15, 18, 21, 24] {
            let mut s = Session::new(SessionConfig {
                kontra_re: false,
                ..SessionConfig::default()
            });
            s.dealer = crate::PlayerId(if seed % 2 == 0 { 1 } else { 0 });
            let human = crate::PlayerId::HUMAN.seat(s.dealer);
            s.game = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step, mut stop) = (0, seed, false);
            while !stop && !s.game.legal_actions().is_empty() {
                let legal = s.game.legal_actions();
                let a = match s.game.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                        Action::Bid(23)
                    }
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(GameType::Null)),
                    _ => {
                        let view = s.game.view(human);
                        let before_declarer = view.declarer.is_some_and(|d| {
                            let leader = view.current_trick.leader.unwrap_or(human);
                            d != human
                                && (d.index() + 3 - leader.index()) % 3 > view.current_trick.len()
                        });
                        if played >= cards_played
                            && s.game.current_seat() == Some(human)
                            && before_declarer
                            && legal.len() > 1
                        {
                            stop = true;
                            break;
                        }
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                if s.game.current_seat() == Some(human) {
                    s.execute(Command::Act(a)).unwrap();
                } else {
                    s.apply(a).unwrap();
                }
            }
            if !stop {
                continue;
            }
            s.execute(Command::StartLiveAbstich).unwrap();
            let boundary = s.live_abstich().unwrap().boundary;
            for card in s.live_abstich().unwrap().candidates {
                s.execute(Command::SelectLiveAbstich(boundary, card))
                    .unwrap();
                let id = s.live_abstich().unwrap().id.unwrap();
                assert_eq!(id.kind, crate::LiveKind::NullStay);
                let Some(outcome) = enumerated_stay(&s, card) else {
                    continue;
                };
                seen[outcome as usize] += 1;
                assert_eq!(id.opponent, s.game.view(human).declarer);
                assert_eq!(
                    answer(&mut s, id, stay_answer(outcome)),
                    R::Correct,
                    "seed {seed} {card:?}"
                );
                checked += 1;
            }
        }
    }
    let _ = Staying::Never;
    assert!(
        checked > 100 && seen.iter().all(|&n| n > 0),
        "{checked} {seen:?}"
    );
}

#[test]
fn live_null_stay_persists_with_its_own_denominators_and_migrates() {
    let mut s = with_step(null_defender_lead());
    let id = select(&mut s, "CQ");
    let want = stay_answer(analysed_stay(&s, c("CQ")));
    s.execute(Command::LiveAbstich(id, L::Answer(want)))
        .unwrap();
    // The observation step is offered only where the shared position names options.
    let pending = step_view(&s).pending;
    assert!(pending);
    let pick = live_position(&s.live_abstich.observations[0]).accepted_observations()[0];
    observe(&mut s, id, pick).unwrap();
    let id = select(&mut s, "HA");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select(&mut s, "HK");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_null_stay_summary(),
        h.live_null_stay_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (3, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_overtake_summary(),
        reload(&h).live_next_lead_summary(),
        reload(&h).live_null_overtake_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    let summary = reload(&h).summary();
    assert_eq!(summary.live_null_stay[0].presented, 3);
    assert_eq!(summary.null_stay_observation_responses.responses, 1);
    assert_eq!(summary.null_overtake_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 11, 12] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(12);
    assert_eq!(
        load(&empty).unwrap().live_null_stay_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, the target to the declarer, and the
    // kind to the game.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] =
        serde_json::json!({"NextLead": {"leader": "Vorhand", "declarer_position": 1}});
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["kind"] = serde_json::json!("NullOvertake");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::json!("Mittelhand");
    assert!(load(&bad).is_err());
}

// The Augen question (#569) at the last seat. Expected counts are summed by
// hand from the tricks of the fixed deals, not from `augen_balance`.
fn augen_defender() -> Session {
    next_lead_fixture()
}

/// Hinterhand declares a hand Herz game and plays last in the second trick.
fn augen_declarer() -> Session {
    at_position_bids(
        Seat::Hinterhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![Action::Bid(18), Action::Pass, Action::Bid(20), Action::Pass],
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Herz))),
        ],
        vec!["CJ", "HA", "H8", "SK", "D7"],
    )
}

fn count(n: u8) -> A {
    A::Count(n)
}

fn open_augen(s: &mut Session) {
    s.execute(Command::StartLiveAugen).unwrap();
    assert_eq!(
        s.live_abstich().unwrap().kind,
        crate::LiveKind::AugenBalance
    );
}

#[test]
fn live_augen_defender_chooses_between_the_two_questions() {
    let mut s = augen_defender();
    let view = s.game.view(Seat::Hinterhand);
    // Neither question is shown automatically; entry decides.
    assert!(s.live_abstich().is_none());
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::NextLead);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_augen(&mut s);
    // The defenders hold 0 Augen before; ST takes 14, SK wins otherwise.
    for (card, lacking, right) in [("ST", 46, true), ("SQ", 60, false), ("S9", 60, true)] {
        let boundary = s.live_abstich().unwrap().boundary;
        s.execute(Command::SelectLiveAbstich(boundary, c(card)))
            .unwrap();
        let id = s.live_abstich().unwrap().id.unwrap();
        assert_eq!(id.kind, crate::LiveKind::AugenBalance);
        let v = s.live_abstich().unwrap();
        assert!(v.augen.is_none() && v.response.is_none() && !v.unsupported);
        let given = if right { lacking } else { lacking - 1 };
        let want = if right { R::Correct } else { R::Incorrect };
        assert_eq!(answer(&mut s, id, count(given)), want);
        let shown = s.live_abstich().unwrap().augen.unwrap();
        assert_eq!((shown.lacking, shown.declarer), (lacking, false));
        assert!(!shown.skat_not_counted);
    }
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::AugenBalance)
    );
    // Only numbers are answers; the conditional and lead answers are refused.
    let id = select_open(&mut s, "S8");
    for bad in [A::Possible, A::Certain, A::Absent, A::Value(3), count(121)] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(bad))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    // Nothing was played, and the kind of #556 refuses a number.
    assert_eq!(s.game.view(Seat::Hinterhand), view);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::StartLiveAbstich).unwrap();
    let id = select_open(&mut s, "S7");
    assert_eq!(id.kind, crate::LiveKind::NextLead);
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(count(60)))),
        Err(AppError::StaleLiveAbstich)
    );
}

fn select_open(s: &mut Session, card: &str) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveAbstich(boundary, c(card)))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

#[test]
fn live_augen_declarer_without_a_known_skat_states_it_is_not_counted() {
    let mut s = augen_declarer();
    // The plain start keeps asking Abstich (no later target); Augen is opened apart.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_augen(&mut s);
    // ST wins 4 + 10 for the declarer; SQ loses the trick to the king.
    let id = select_open(&mut s, "ST");
    assert_eq!(answer(&mut s, id, count(47)), R::Correct);
    let shown = s.live_abstich().unwrap().augen.unwrap();
    assert_eq!(
        (shown.lacking, shown.own_augen, shown.trick_augen),
        (47, 14, 14)
    );
    assert!(shown.declarer && shown.skat_not_counted);
    let id = select_open(&mut s, "SQ");
    assert_eq!(answer(&mut s, id, count(61)), R::Correct);
    // Help reveals the number and marks the answer assisted; skip settles.
    let id = select_open(&mut s, "S9");
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    assert_eq!(s.live_abstich().unwrap().augen.unwrap().lacking, 61);
    assert!(s.live_abstich().unwrap().assisted);
    let id = select_open(&mut s, "S8");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    // Return, then a stale boundary and a card that is not held are refused.
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, c("S7"))),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::StartLiveAugen).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich((0, 0, 0), c("S7"))),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, c("CA"))),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_augen_is_unsupported_elsewhere() {
    // Other seats of a Farbspiel: first and second seat have no last-seat card.
    let mut s = fixture(1, false);
    s.execute(Command::StartLiveAugen).unwrap();
    assert_ne!(
        s.live_abstich().unwrap().kind,
        crate::LiveKind::AugenBalance
    );
    // Null and Null Ouvert never ask it.
    for mut s in [null_first_seat(), null_second_seat()] {
        s.execute(Command::StartLiveAugen).unwrap();
        assert_ne!(
            s.live_abstich().unwrap().kind,
            crate::LiveKind::AugenBalance
        );
    }
}

#[test]
fn live_augen_hidden_deal_changes_nothing_with_the_same_view() {
    let mut a = augen_defender();
    // Swap the two hidden Skat cards: the acting seat's view is unchanged.
    let mut b = at_position_as(
        Seat::Hinterhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C7 C8",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["CJ", "C9", "D8", "SK", "D7"],
    );
    open_augen(&mut a);
    open_augen(&mut b);
    for card in ["ST", "SQ", "S8"] {
        let (ia, ib) = (select_open(&mut a, card), select_open(&mut b, card));
        assert_eq!(
            (ia.card, ia.opponent, ia.kind),
            (ib.card, ib.opponent, ib.kind)
        );
        assert_eq!(answer(&mut a, ia, count(46)), answer(&mut b, ib, count(46)));
        let (va, vb) = (a.live_abstich().unwrap(), b.live_abstich().unwrap());
        assert_eq!((va.augen, va.response), (vb.augen, vb.response));
    }
}

#[test]
fn live_augen_persists_with_its_own_denominators_and_migrates() {
    let mut s = with_step(augen_defender());
    open_augen(&mut s);
    let id = select_open(&mut s, "ST");
    s.execute(Command::LiveAbstich(id, L::Answer(count(46))))
        .unwrap();
    // The observation step (#693): the count stays hidden until it is settled.
    let v = s.live_abstich().unwrap();
    assert!(v.augen.is_none() && v.response.is_none() && step_view(&s).pending);
    // ST takes the trick: its two table cards are what the defenders get.
    observe(&mut s, id, Observation::Card(c("SK"))).unwrap();
    assert!(step_view(&s).matching);
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
    // SQ loses it and the defenders have won nothing: no step.
    let id = select_open(&mut s, "SQ");
    assert_eq!(answer(&mut s, id, count(59)), R::Incorrect);
    assert!(s.live_abstich().unwrap().observation.is_none());
    let id = select_open(&mut s, "S9");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_open(&mut s, "S8");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_augen_balance_summary(),
        h.live_augen_balance_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!(
            (c.presented, c.scored, c.correct, c.incorrect, c.skipped),
            (4, 2, 1, 1, 1)
        );
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_next_lead_summary(),
        reload(&h).live_null_overtake_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    let summary = reload(&h).summary();
    assert_eq!(summary.augen_balance_observation_responses.matching, 1);
    assert_eq!(summary.augen_target_observation_responses.responses, 0);
    assert_eq!(summary.live_augen_balance[0].presented, 4);
    assert_eq!(summary.live_next_lead[0].presented, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the kind; older files still load.
    for older in [8, 11, 12, 13] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(13);
    assert_eq!(
        load(&empty).unwrap().live_augen_balance_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, and the kind to the decision.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::json!("Possible");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["kind"] = serde_json::json!("NullOvertake");
    assert!(load(&bad).is_err());
}

// Comparison with the trick that was actually played (#558).

fn human_seat(s: &Session) -> Seat {
    crate::PlayerId::HUMAN.seat(s.dealer)
}

/// Selects `card`, answers it with `given` (if any), returns to play and plays
/// it; the opponents then finish the trick. Returns the index of that trick.
fn answer_and_play(s: &mut Session, card: Card, given: Option<A>) -> usize {
    s.execute(Command::StartLiveAbstich).unwrap();
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveAbstich(boundary, card))
        .unwrap();
    let id = s.live_abstich().unwrap().id.unwrap();
    if let Some(given) = given {
        s.execute(Command::LiveAbstich(id, L::Answer(given)))
            .unwrap();
    }
    s.execute(Command::CloseLiveAbstich).unwrap();
    let index = s.game.view(human_seat(s)).tricks.len();
    s.execute(Command::Act(Action::Play(card))).unwrap();
    s.run_opponents();
    index
}

/// What happened in the played trick, computed from public cards only.
fn expected_occurred(s: &Session, v: &crate::LiveCompareView, index: usize) -> bool {
    let me = human_seat(s);
    let view = s.game.view(me);
    let game = view.contract.unwrap().game;
    let t = view.tricks[index];
    let winner = (1..3).fold(0, |best, i| {
        if game.beats(t.cards[i], t.cards[best], t.cards[0]) {
            i
        } else {
            best
        }
    });
    let seat_of = |i: usize| Seat::ALL[(t.leader.index() + i) % 3];
    assert_eq!(v.winner, seat_of(winner));
    assert_eq!(
        v.trick,
        (0..3).map(|i| (seat_of(i), t.cards[i])).collect::<Vec<_>>()
    );
    match v.kind {
        crate::LiveKind::Abstich => {
            (0..3).any(|i| Some(seat_of(i)) == v.id.opponent && game.is_trump(t.cards[i]))
        }
        crate::LiveKind::Overtake => Some(v.winner) == v.id.opponent,
        crate::LiveKind::NextLead => v.evidence.next_lead.is_some_and(|n| n.leader == v.winner),
        crate::LiveKind::NullOvertake => v.winner != me,
        crate::LiveKind::NullStay => Some(v.winner) != v.id.opponent,
        crate::LiveKind::TrickSafety => v.winner != me,
        crate::LiveKind::PartnerLead => Some(v.winner) == v.id.opponent,
        crate::LiveKind::NullExposure => (0..3).any(|i| {
            seat_of(i) != me
                && t.cards[i].suit() == v.id.card.suit()
                && game.beats(v.id.card, t.cards[i], t.cards[i])
        }),
        crate::LiveKind::PublicReading
        | crate::LiveKind::FollowSuit
        | crate::LiveKind::TrickNews => {
            unreachable!("no card is named")
        }
        crate::LiveKind::AugenBalance
        | crate::LiveKind::AugenTarget
        | crate::LiveKind::TrumpfRange
        | crate::LiveKind::TrumpfLeft
        | crate::LiveKind::TrumpfStanding
        | crate::LiveKind::HandValue
        | crate::LiveKind::Discard => {
            unreachable!("a count or counting bound has no compare view")
        }
    }
}

type Make = fn() -> Session;
const COMPARE_FIXTURES: [Make; 13] = [
    || fixture(0, false),
    || fixture(0, true),
    || fixture(1, false),
    || fixture(2, false),
    || fixture(4, false),
    overtake_fixture,
    next_lead_fixture,
    null_first_seat,
    null_second_seat,
    null_defender_lead,
    null_defender_between,
    null_defender_second,
    null_defender_forced,
];

fn candidates(make: Make) -> Vec<Card> {
    let mut s = make();
    s.execute(Command::StartLiveAbstich).unwrap();
    s.live_abstich().unwrap().candidates
}

#[test]
fn live_compare_reports_what_publicly_happened_for_every_kind() {
    let mut seen = std::collections::HashSet::new();
    for make in COMPARE_FIXTURES {
        for card in candidates(make) {
            let mut s = make();
            let before = s.game.view(human_seat(&s));
            let supported = {
                s.execute(Command::StartLiveAbstich).unwrap();
                let b = s.live_abstich().unwrap().boundary;
                s.execute(Command::SelectLiveAbstich(b, card)).unwrap();
                !s.live_abstich().unwrap().unsupported
            };
            let mut s = make();
            assert!(s.live_compare().is_none());
            // Answer with the first answer of the kind; the comparison does not
            // depend on whether it was right.
            let kind = {
                s.execute(Command::StartLiveAbstich).unwrap();
                s.live_abstich().unwrap().kind
            };
            let given = if kind == crate::LiveKind::NextLead {
                lead(Seat::Vorhand, 1)
            } else {
                A::Possible
            };
            let index = answer_and_play(&mut s, card, supported.then_some(given));
            let Some(v) = s.live_compare() else {
                assert!(!supported, "settled supported question has a comparison");
                continue;
            };
            assert!(supported);
            assert_eq!((v.id.card, v.answer, v.kind), (card, given, kind));
            let occurred = expected_occurred(&s, &v, index);
            assert_eq!(v.occurred, occurred, "{card:?} {kind:?}");
            seen.insert((kind, occurred));
            drop(before);
        }
    }
    // Both outcomes are observed (the partner of the overtake fixture always
    // takes the trick: its other outcome is forced in the next test).
    assert!(seen.contains(&(crate::LiveKind::Overtake, true)));
    for kind in [
        crate::LiveKind::Abstich,
        crate::LiveKind::NullOvertake,
        crate::LiveKind::NullStay,
    ] {
        assert!(seen.contains(&(kind, true)), "{kind:?} occurred");
        assert!(seen.contains(&(kind, false)), "{kind:?} not occurred");
    }
    assert!(seen.contains(&(crate::LiveKind::NextLead, true)));
}

#[test]
fn live_compare_does_not_refute_a_possibility_by_an_outcome_that_did_not_occur() {
    let mut s = overtake_fixture();
    let id = select(&mut s, "D7");
    assert_eq!(answer(&mut s, id, A::Certain), R::Correct);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("D7")))).unwrap();
    assert!(s.live_compare().is_none(), "trick not yet complete");
    // The partner (last) follows suit without overtaking the declarer's SK.
    s.apply(Action::Play(c("S7"))).unwrap();
    let v = s.live_compare().unwrap();
    assert_eq!(v.kind, crate::LiveKind::Overtake);
    assert!(!v.occurred && v.winner == Seat::Vorhand);
    // The stored answer, evidence and category are those of the question.
    assert_eq!((v.answer, v.response), (A::Certain, R::Correct));
    assert_eq!(v.evidence.overtake.unwrap().higher, cards("SA ST"));
    assert!(v.evidence.abstich.is_none() && v.evidence.next_lead.is_none());
    assert_eq!(
        v.trick,
        vec![
            (Seat::Vorhand, c("SK")),
            (Seat::Mittelhand, c("D7")),
            (Seat::Hinterhand, c("S7"))
        ]
    );
}

#[test]
fn live_compare_is_withheld_unless_a_settled_supported_question_was_played() {
    // Another card was played.
    let mut s = overtake_fixture();
    let id = select(&mut s, "D7");
    answer(&mut s, id, A::Certain);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("DK")))).unwrap();
    s.run_opponents();
    assert!(s.live_compare().is_none());
    // Skipped, unanswered and unsupported questions.
    for skip in [true, false] {
        let mut s = overtake_fixture();
        let id = select(&mut s, "D7");
        if skip {
            s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
        }
        s.execute(Command::CloseLiveAbstich).unwrap();
        s.execute(Command::Act(Action::Play(c("D7")))).unwrap();
        s.run_opponents();
        assert!(s.live_compare().is_none(), "skip {skip}");
    }
    let mut s = fixture(0, false);
    let unsupported = candidates(|| fixture(0, false))
        .into_iter()
        .find(|&card| {
            let mut t = fixture(0, false);
            t.execute(Command::StartLiveAbstich).unwrap();
            let b = t.live_abstich().unwrap().boundary;
            t.execute(Command::SelectLiveAbstich(b, card)).unwrap();
            t.live_abstich().unwrap().unsupported
        })
        .expect("an unsupported candidate");
    answer_and_play(&mut s, unsupported, None);
    assert!(s.live_compare().is_none());
    // The open observation step has not settled the question.
    let mut s = with_step(overtake_fixture());
    let id = select(&mut s, "D7");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Certain)))
        .unwrap();
    assert!(step_view(&s).pending);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("D7")))).unwrap();
    s.run_opponents();
    assert!(s.live_compare().is_none());
}

#[test]
fn live_compare_changes_nothing_and_is_discarded_with_a_new_game() {
    let mut s = overtake_fixture();
    let mut history = LearningHistory::new();
    let attempt = history.begin_attempt(AttemptKind::Series).unwrap();
    let id = select(&mut s, "D7");
    answer(&mut s, id, A::Certain);
    persist(&mut history, attempt, &s);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(c("D7")))).unwrap();
    s.run_opponents();
    let recording = s.recording.actions.clone();
    let view = s.game.view(human_seat(&s));
    let observations = s.live_abstich_observations().to_vec();
    let stored = serde_json::to_vec(&history).unwrap();
    let first = s.live_compare().unwrap();
    assert_eq!(s.live_compare().unwrap(), first, "repeatable reading");
    assert_eq!(s.recording.actions, recording);
    assert_eq!(s.game.view(human_seat(&s)), view);
    assert_eq!(s.live_abstich_observations(), observations);
    assert_eq!(serde_json::to_vec(&history).unwrap(), stored);
    assert!(s.live_abstich().is_none());
    // Only the learner's public and permitted facts are in the view.
    let json = serde_json::to_string(&first).unwrap();
    assert!(!json.contains("seed") && !json.contains("skat"));
    s.next_game();
    assert!(s.live_compare().is_none());
    s.forget_live_abstich();
    assert!(s.live_compare().is_none());
}

// --- Null declarer: can a low lead of a suit be undercut? (#658) -----------

/// Opens the exposure question at this decision and selects the suit of `card`.
fn select_exposure(s: &mut Session, card: Card) -> LiveAbstichId {
    s.execute(Command::StartLiveNullExposure).unwrap();
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveAbstich(boundary, card))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

/// The answer from every distribution consistent with a first-trick view: the
/// unknown Skat takes any two unseen cards (none when the own Skat is known),
/// the defenders hold the rest.
fn enumerated_exposure(view: &PlayerView, lowest: Card) -> A {
    assert!(view.tricks.is_empty() && view.current_trick.is_empty());
    let seen: crate::CardSet = view
        .hand
        .iter()
        .chain(view.own_skat.iter().flat_map(|s| s.iter()))
        .collect();
    let unseen: Vec<Card> = crate::CardSet::ALL
        .iter()
        .filter(|c| !seen.contains(*c))
        .collect();
    let lower: Vec<Card> = unseen
        .iter()
        .copied()
        .filter(|&h| h.suit() == lowest.suit() && GameType::Null.beats(lowest, h, h))
        .collect();
    let skats: Vec<Vec<Card>> = if view.own_skat.is_some() {
        vec![Vec::new()]
    } else {
        (0..unseen.len())
            .flat_map(|i| (i + 1..unseen.len()).map(move |j| (i, j)))
            .map(|(i, j)| vec![unseen[i], unseen[j]])
            .collect()
    };
    match skats
        .iter()
        .filter(|skat| lower.iter().any(|c| !skat.contains(c)))
        .count()
    {
        0 => A::Absent,
        n if n == skats.len() => A::Certain,
        _ => A::Possible,
    }
}

#[test]
fn live_null_exposure_is_chosen_beside_the_overtaking_question_and_asks_per_suit() {
    let mut s = null_first_seat();
    let view = s.game.view(Seat::Vorhand);
    // The plain entry keeps asking the overtaking question over all cards.
    s.execute(Command::StartLiveAbstich).unwrap();
    let default = s.live_abstich().unwrap();
    assert_eq!(default.kind, crate::LiveKind::NullOvertake);
    assert_eq!(default.candidates.len(), 10);
    s.execute(Command::StartLiveNullExposure).unwrap();
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::NullExposure);
    // One candidate per held suit: its lowest own card, in suit order.
    assert_eq!(v.candidates, ["C7", "S7", "H8", "D8"].map(c));
    // Another card of a held suit is not a candidate.
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(v.boundary, c("CK"))),
        Err(AppError::StaleLiveAbstich)
    );
    for (card, want) in [
        ("C7", A::Absent),
        ("S7", A::Absent),
        ("H8", A::Possible),
        ("D8", A::Possible),
    ] {
        assert_eq!(enumerated_exposure(&view, c(card)), want, "{card}");
        let id = select_exposure(&mut s, c(card));
        assert_eq!(id.opponent, Some(Seat::Vorhand));
        let q = s.live_abstich().unwrap();
        assert!(q.null_exposure.is_none() && q.response.is_none() && !q.unsupported);
        assert_eq!(answer(&mut s, id, want), R::Correct, "{card}");
        let found = s.live_abstich().unwrap().null_exposure.unwrap();
        assert_eq!((found.lowest, found.suit), (c(card), c(card).suit()));
    }
    // Nothing was played or recommended.
    assert_eq!(s.game.view(Seat::Vorhand), view);
    // The same card is a separate question of each kind.
    let id = select(&mut s, "C7");
    assert_eq!(id.kind, crate::LiveKind::NullOvertake);
    assert!(s.live_abstich().unwrap().response.is_none());
    assert_eq!(
        select_exposure(&mut s, c("C7")).kind,
        crate::LiveKind::NullExposure
    );
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
}

#[test]
fn live_null_exposure_help_skip_return_stale_family_and_ineligible() {
    use crate::practice_catalogue::PracticeFamily;
    let mut s = null_first_seat();
    let id = select_exposure(&mut s, c("H8"));
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.null_exposure.is_some() && v.response.is_none());
    assert_eq!(v.practice_family(), None);
    assert_eq!(answer(&mut s, id, A::Certain), R::OverstatedCertainty);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.practice_family(), Some(PracticeFamily::NullExposure));
    assert!(v.observation.is_none());
    let id = select_exposure(&mut s, c("D8"));
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    // A count or a seat answer is refused.
    let id = select_exposure(&mut s, c("S7"));
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(count(1)))),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::StartLiveNullExposure).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(
            (boundary.0, boundary.1, boundary.2 + 1),
            c("S7")
        )),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::CloseLiveAbstich).unwrap();
    // After the card is played the identity is stale.
    s.execute(Command::Act(Action::Play(c("C7")))).unwrap();
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    // Where the declarer does not lead, the entry asks the default question.
    for mut other in [null_second_seat(), null_defender_lead(), augen_defender()] {
        other.execute(Command::StartLiveNullExposure).unwrap();
        assert_ne!(
            other.live_abstich().unwrap().kind,
            crate::LiveKind::NullExposure
        );
    }
}

#[test]
fn live_null_exposure_compare_reports_a_lower_defender_card() {
    for card in ["C7", "S7", "H8", "D8"] {
        let mut s = null_first_seat();
        let id = select_exposure(&mut s, c(card));
        s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
            .unwrap();
        s.execute(Command::CloseLiveAbstich).unwrap();
        s.execute(Command::Act(Action::Play(c(card)))).unwrap();
        s.run_opponents();
        let v = s.live_compare().unwrap();
        assert_eq!(v.kind, crate::LiveKind::NullExposure);
        assert!(v.evidence.null_exposure.is_some());
        assert_eq!(v.occurred, expected_occurred(&s, &v, 0), "{card}");
        if matches!(card, "C7" | "S7") {
            assert!(!v.occurred);
        }
    }
}

// A Null declarer who takes a trick has lost, so the declarer only ever
// leads the first trick: these are all the positions of the live question.
#[test]
fn live_null_exposure_matches_enumeration_of_every_distribution() {
    let (mut checked, mut seen, mut known_skat) = (0, [0usize; 3], 0);
    for seed in 0..120u64 {
        let hand_game = seed % 2 == 0;
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId(2);
        let human = Seat::Vorhand;
        assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        while s.game.phase() != Phase::Spiel {
            let mine = s.game.current_seat() == Some(human);
            let a = match s.game.phase() {
                Phase::Reizen if mine => s
                    .game
                    .legal_actions()
                    .into_iter()
                    .find(|&a| a != Action::Pass)
                    .unwrap(),
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme if hand_game => Action::Hand,
                Phase::SkatAufnahme => Action::TakeSkat,
                Phase::Druecken => {
                    let hand: Vec<Card> = s.game.view(human).hand.iter().collect();
                    let first = seed as usize % 11;
                    Action::Discard([hand[first], hand[first + 1]].into_iter().collect())
                }
                _ => Action::Announce(Announcement::plain(GameType::Null)),
            };
            if mine {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
        let view = s.game.view(human);
        s.execute(Command::StartLiveNullExposure).unwrap();
        let candidates = s.live_abstich().unwrap().candidates;
        assert_eq!(
            candidates.len(),
            skat_core::Suit::ALL
                .iter()
                .filter(|&&suit| view.hand.iter().any(|h| h.suit() == suit))
                .count()
        );
        for card in candidates {
            let want = enumerated_exposure(&view, card);
            let id = select_exposure(&mut s, card);
            assert_eq!(id.kind, crate::LiveKind::NullExposure);
            assert_eq!(answer(&mut s, id, want), R::Correct, "seed {seed} {card:?}");
            seen[match want {
                A::Absent => 0,
                A::Possible => 1,
                _ => 2,
            }] += 1;
            known_skat += usize::from(view.own_skat.is_some());
            checked += 1;
        }
    }
    assert!(
        checked > 300 && known_skat > 0 && seen.iter().all(|&n| n > 0),
        "{checked} {known_skat} {seen:?}"
    );
}

#[test]
fn live_null_exposure_ignores_the_hidden_deal() {
    // The Skat and a defender card change places: the declarer's view is equal.
    let other = at_position(
        deal(
            "C7 C9 CK H8 HQ S7 SA D8 DT DA",
            "D7 CT CA H7 H9 HJ S8 SQ DQ DK",
            "CJ CQ HT HK HA S9 ST SJ D9 DJ",
            "C8 SK",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Null)),
        ],
        vec![],
    );
    let screens = [null_first_seat(), other].map(|mut s| {
        let id = select_exposure(&mut s, c("D8"));
        let before = s.live_abstich().unwrap();
        s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
            .unwrap();
        let mut after = s.live_abstich().unwrap();
        // Session lineages differ between the two sessions.
        let mut before = before;
        for v in [&mut before, &mut after] {
            v.boundary.0 = 0;
            v.id.as_mut().unwrap().lineage = 0;
        }
        (before, after)
    });
    assert_eq!(screens[0], screens[1]);
}

#[test]
fn live_null_exposure_persists_with_its_own_denominators_and_migrates() {
    let mut s = with_step(null_first_seat());
    let id = select_exposure(&mut s, c("H8"));
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    // The step (#692): the finding stays hidden until it is settled.
    let v = s.live_abstich().unwrap();
    assert!(v.response.is_none() && v.null_exposure.is_none() && step_view(&s).pending);
    observe(&mut s, id, Observation::OwnHand).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.response.is_some() && v.null_exposure.is_some() && step_view(&s).matching);
    let id = select_exposure(&mut s, c("C7"));
    s.execute(Command::LiveAbstich(id, L::Answer(A::Certain)))
        .unwrap();
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let id = select_exposure(&mut s, c("D8"));
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_exposure(&mut s, c("S7"));
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_null_exposure_summary(),
        h.live_null_exposure_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (4, 2, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_null_overtake_summary(),
        reload(&h).live_null_stay_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_null_exposure[0].presented, 4);
    let steps = reload(&h).summary().null_exposure_observation_responses;
    assert_eq!(
        (steps.responses, steps.chosen, steps.matching, steps.skipped),
        (2, 1, 1, 1)
    );
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [12, 14, 15] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(15);
    assert_eq!(
        load(&empty).unwrap().live_null_exposure_summary()[0]
            .1
            .presented,
        0
    );
    // The kind belongs to the lead of a lowest own card.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["kind"] = serde_json::json!("NullStay");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["card"] = serde_json::to_value(c("CK")).unwrap();
    assert!(load(&bad).is_err());
}

// --- Declarer: can a later defender still beat the card? (#656) ------------

fn open_safety(s: &mut Session) {
    s.execute(Command::StartLiveTrickSafety).unwrap();
}
fn select_safety(s: &mut Session, card: &str) -> LiveAbstichId {
    open_safety(s);
    select_open(s, card)
}

/// The exact frequency by enumeration of every compatible distribution of the
/// hidden cards: some later defender holds a legal card that beats `card`.
/// `None` where there are too many distributions to enumerate.
fn enumerated_safety(
    view: &PlayerView,
    card: Card,
) -> Option<(skat_analysis::trick_safety::Safety, Seat)> {
    use skat_analysis::sampling::HiddenCards;
    use skat_analysis::trick_safety::Safety;
    let worlds = HiddenCards::from_view(view)
        .ok()
        .and_then(|h| h.enumerate(100_000))?;
    let game = view.contract?.game;
    let before: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    let led = before.first().copied().unwrap_or(card);
    let leader = view.current_trick.leader.unwrap_or(view.seat);
    let later: Vec<Seat> = (before.len() + 1..3)
        .map(|i| Seat::from_index(leader.index() + i))
        .collect();
    let n = worlds
        .iter()
        .filter(|w| {
            later.iter().any(|x| {
                skat_core::legal_cards(game, w.hands[x.index()], Some(led))
                    .iter()
                    .any(|h| game.beats(h, card, led))
            })
        })
        .count();
    let outcome = match n {
        0 => Safety::Absent,
        n if n == worlds.len() => Safety::Certain,
        _ => Safety::Possible,
    };
    Some((outcome, later[0]))
}

fn safety_answer(o: skat_analysis::trick_safety::Safety) -> A {
    use skat_analysis::trick_safety::Safety;
    match o {
        Safety::Absent => A::Absent,
        Safety::Possible => A::Possible,
        Safety::Certain => A::Certain,
    }
}

#[test]
fn live_trick_safety_is_chosen_beside_abstich_and_scores_the_exact_answer() {
    let mut s = fixture(0, false);
    // The default question of this decision stays Abstich; the learner chooses.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_safety(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::TrickSafety);
    assert!(!v.unsupported && v.id.is_none() && v.trick_safety.is_none());
    // The top Trumpf cannot be beaten by any later card.
    let id = select_open(&mut s, "SJ");
    assert_eq!(
        (id.kind, id.opponent),
        (crate::LiveKind::TrickSafety, Some(Seat::Mittelhand))
    );
    let hidden = s.live_abstich().unwrap();
    assert!(hidden.trick_safety.is_none() && hidden.response.is_none());
    assert_eq!(answer(&mut s, id, A::Possible), R::FalsePresence);
    assert_eq!(
        s.live_abstich().unwrap().trick_safety.unwrap().any,
        skat_analysis::trick_safety::Safety::Absent
    );
    // A side Ass can be trumped by a defender who cannot follow.
    let id = select_open(&mut s, "SA");
    assert_eq!(answer(&mut s, id, A::Possible), R::Correct);
    let id = select_open(&mut s, "CA");
    assert_eq!(answer(&mut s, id, A::Absent), R::Correct);
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::TrickSafety)
    );
    // Nothing was played.
    assert_eq!(s.game.view(Seat::Vorhand).tricks.len(), 2);
}

#[test]
fn live_trick_safety_help_skip_return_stale_and_unsupported_modes() {
    let mut s = fixture(0, false);
    let id = select_safety(&mut s, "SA");
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.trick_safety.is_some() && v.response.is_none());
    assert_eq!(answer(&mut s, id, A::Possible), R::Correct);
    let id = select_open(&mut s, "SJ");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    // The count and next-lead answers belong to other kinds.
    open_safety(&mut s);
    let id = select_open(&mut s, "CA");
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(A::Count(3)))),
        Err(AppError::StaleLiveAbstich)
    );
    // A stale boundary is refused.
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(
            (boundary.0, boundary.1, boundary.2 + 1),
            c("SA")
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Null, Ouvert and the last seat have no such question: it is opened but
    // nothing is supported (the default kind of the decision remains).
    let mut null = null_first_seat();
    open_safety(&mut null);
    assert_eq!(
        null.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
    let mut defender = fixture(0, false);
    defender.dealer = crate::PlayerId(0);
    assert!(defender.game.view(Seat::Mittelhand).declarer != Some(Seat::Mittelhand));
}

#[test]
fn live_trick_safety_matches_enumeration_of_every_distribution() {
    use skat_analysis::trick_safety::Safety;
    let (mut checked, mut seen, mut first, mut second) = (0, [0usize; 3], 0, 0);
    for seed in 0..400u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        for cards_played in [0, 3, 6, 9, 12, 15, 18, 21, 24] {
            let mut s = Session::new(SessionConfig {
                kontra_re: false,
                ..SessionConfig::default()
            });
            s.dealer = crate::PlayerId(1);
            let human = Seat::Mittelhand;
            assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
            s.game = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step, mut stop) = (0, seed, false);
            while !stop && !s.game.legal_actions().is_empty() {
                let legal = s.game.legal_actions();
                let a = match s.game.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                        Action::Bid(23)
                    }
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                    _ => {
                        let view = s.game.view(human);
                        if played >= cards_played
                            && s.game.current_seat() == Some(human)
                            && view.current_trick.len() < 2
                            && legal.len() > 1
                        {
                            stop = true;
                            break;
                        }
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                if s.game.current_seat() == Some(human) {
                    s.execute(Command::Act(a)).unwrap();
                } else {
                    s.apply(a).unwrap();
                }
            }
            let view = s.game.view(human);
            if !stop || view.declarer != Some(human) {
                continue;
            }
            if view.current_trick.is_empty() {
                first += 1;
            } else {
                second += 1;
            }
            open_safety(&mut s);
            let boundary = s.live_abstich().unwrap().boundary;
            for card in s.live_abstich().unwrap().candidates {
                s.execute(Command::SelectLiveAbstich(boundary, card))
                    .unwrap();
                let id = s.live_abstich().unwrap().id.unwrap();
                assert_eq!(id.kind, crate::LiveKind::TrickSafety);
                let Some((outcome, target)) = enumerated_safety(&view, card) else {
                    continue;
                };
                let supported = skat_analysis::trick_safety::trick_safety(&view, card).is_some();
                assert_eq!(id.opponent.is_some(), supported, "seed {seed} {card:?}");
                if !supported {
                    continue;
                }
                seen[outcome as usize] += 1;
                assert_eq!(id.opponent, Some(target));
                assert_eq!(
                    answer(&mut s, id, safety_answer(outcome)),
                    R::Correct,
                    "seed {seed} {card:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(
        checked > 100 && seen.iter().all(|&n| n > 0) && first > 0 && second > 0,
        "{checked} {seen:?} {first} {second}"
    );
    let _ = Safety::Absent;
}

#[test]
fn live_trick_safety_persists_with_its_own_denominators_and_migrates() {
    let mut s = fixture(0, false);
    let id = select_safety(&mut s, "SA");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    let id = select_open(&mut s, "SJ");
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    let id = select_open(&mut s, "CA");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_open(&mut s, "CT");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_trick_safety_summary(),
        h.live_trick_safety_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (4, 2, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_overtake_summary(),
        reload(&h).live_null_overtake_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    let summary = reload(&h).summary();
    assert_eq!(summary.live_trick_safety[0].presented, 4);
    assert_eq!(summary.live_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 15, 16, 17] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(17);
    assert_eq!(
        load(&empty).unwrap().live_trick_safety_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, the kind to the position.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::json!({"Count": 3});
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::json!("Hinterhand");
    assert!(load(&bad).is_err());
}

#[test]
fn live_trick_safety_compare_reports_whether_a_defender_took_the_trick() {
    for card in ["SJ", "SA"] {
        let mut s = fixture(0, false);
        let id = select_safety(&mut s, card);
        s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
            .unwrap();
        s.execute(Command::CloseLiveAbstich).unwrap();
        let index = s.game.view(Seat::Vorhand).tricks.len();
        s.execute(Command::Act(Action::Play(c(card)))).unwrap();
        s.run_opponents();
        let v = s.live_compare().unwrap();
        assert_eq!(v.kind, crate::LiveKind::TrickSafety);
        assert!(v.evidence.trick_safety.is_some());
        assert_eq!(v.occurred, expected_occurred(&s, &v, index));
    }
}

// --- Seat to lead: is a named Augen threshold reached? (#667) ---------------

fn target(side: crate::practice_catalogue::TargetSide, threshold: u8) -> crate::LiveTarget {
    crate::LiveTarget { side, threshold }
}
fn all_targets() -> impl Iterator<Item = crate::LiveTarget> {
    use crate::practice_catalogue::TargetSide::{Declarer, Defenders};
    [Declarer, Defenders]
        .into_iter()
        .flat_map(|s| [31, 61, 90].map(|t| target(s, t)))
}
fn open_target(s: &mut Session) {
    s.execute(Command::StartLiveAugenTarget).unwrap();
}
fn select_target(s: &mut Session, t: crate::LiveTarget) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveAugenTarget(boundary, t))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

/// Independent reference: every compatible distribution of the hidden cards;
/// per Skat the side's final Augen lie between its smallest and largest total.
/// `None` where there are too many distributions to enumerate.
fn enumerated_target(view: &PlayerView, t: crate::LiveTarget) -> Option<(u8, u8, A)> {
    use crate::practice_catalogue::TargetSide;
    use skat_analysis::sampling::HiddenCards;
    let worlds = HiddenCards::from_view(view)
        .ok()
        .and_then(|h| h.enumerate(100_000))?;
    let (mut won_d, mut won_f) = (0u8, 0u8);
    for trick in &view.tricks {
        if Some(trick.winner) == view.declarer {
            won_d += trick.augen();
        } else {
            won_f += trick.augen();
        }
    }
    let totals: Vec<(u8, u8)> = worlds
        .iter()
        .map(|w| {
            let skat = view.own_skat.unwrap_or(w.skat).augen();
            match t.side {
                TargetSide::Declarer => (won_d + skat, 120 - won_f),
                TargetSide::Defenders => (won_f, 120 - won_d - skat),
            }
        })
        .collect();
    let low = totals.iter().map(|t| t.0).min()?;
    let high = totals.iter().map(|t| t.1).max()?;
    let answer = if totals.iter().all(|&(lo, _)| lo >= t.threshold) {
        A::Certain
    } else if totals.iter().all(|&(_, hi)| hi < t.threshold) {
        A::Absent
    } else {
        A::Possible
    };
    Some((low, high, answer))
}

#[test]
fn live_augen_target_is_chosen_beside_abstich_and_scores_the_shared_bound() {
    use crate::practice_catalogue::TargetSide::{Declarer, Defenders};
    let mut s = fixture(0, false);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_target(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::AugenTarget);
    assert!(!v.unsupported && v.id.is_none() && v.candidates.is_empty());
    let view = s.game.view(Seat::Vorhand);
    for t in all_targets() {
        let (min, max, expected) = enumerated_target(&view, t).unwrap();
        let id = select_target(&mut s, t);
        assert_eq!(
            (id.kind, id.target),
            (crate::LiveKind::AugenTarget, Some(t))
        );
        let hidden = s.live_abstich().unwrap();
        assert!(hidden.augen_target.is_none() && hidden.response.is_none());
        assert_eq!(answer(&mut s, id, expected), R::Correct, "{t:?}");
        let v = s.live_abstich().unwrap();
        let e = v.augen_target.unwrap();
        assert_eq!(
            (e.side, e.threshold, e.min, e.max),
            (t.side, t.threshold, min, max)
        );
        assert_eq!(
            v.practice_family(),
            Some(crate::practice_catalogue::PracticeFamily::AugenTarget)
        );
        assert!(v.observation.is_none());
    }
    // Each side and threshold is its own observation; reselecting reuses it.
    assert_eq!(s.live_abstich_observations().len(), 6);
    let first = select_target(&mut s, target(Declarer, 31));
    assert_eq!(s.live_abstich_observations().len(), 6);
    assert_eq!(s.live_abstich().unwrap().id, Some(first));
    // A wrong answer is classified like the other conditional answers.
    let mut s = fixture(0, false);
    open_target(&mut s);
    let id = select_target(&mut s, target(Defenders, 90));
    let wrong = if enumerated_target(&view, id.target.unwrap()).unwrap().2 == A::Absent {
        (A::Possible, R::FalsePresence)
    } else {
        (A::Absent, R::DeniedPossibility)
    };
    assert_eq!(answer(&mut s, id, wrong.0), wrong.1);
    // Nothing was played, and playing a card offers no comparison.
    assert_eq!(s.game.view(Seat::Vorhand).tricks.len(), 2);
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(id.card))).unwrap();
    s.run_opponents();
    assert!(s.live_compare().is_none());
}

#[test]
fn live_augen_target_help_skip_return_stale_and_unsupported_modes() {
    use crate::practice_catalogue::TargetSide::{Declarer, Defenders};
    let mut s = fixture(0, false);
    open_target(&mut s);
    let boundary = s.live_abstich().unwrap().boundary;
    let id = select_target(&mut s, target(Declarer, 61));
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.augen_target.is_some() && v.response.is_none());
    let id = select_target(&mut s, target(Defenders, 31));
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    // Number answers, unknown thresholds, card selections and a stale
    // boundary are refused.
    let id = select_target(&mut s, target(Declarer, 90));
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(A::Count(90)))),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAugenTarget(
            boundary,
            target(Declarer, 60)
        )),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, id.card)),
        Err(AppError::StaleLiveAbstich)
    );
    let stale = (boundary.0, boundary.1, boundary.2 + 1);
    assert_eq!(
        s.execute(Command::SelectLiveAugenTarget(stale, target(Declarer, 61))),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(
        s.execute(Command::SelectLiveAugenTarget(
            boundary,
            target(Declarer, 61)
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // The target command belongs to this kind only.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAugenTarget(
            boundary,
            target(Declarer, 61)
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Before the first completed trick, inside a trick and in Null there is no
    // such question: the default kind of the decision remains.
    let first_lead = at_position(
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Grand)),
        ],
        vec![],
    );
    for mut other in [first_lead, null_first_seat(), augen_declarer()] {
        open_target(&mut other);
        let v = other.live_abstich().unwrap();
        assert_ne!(v.kind, crate::LiveKind::AugenTarget);
        assert_eq!(
            other.execute(Command::SelectLiveAugenTarget(
                v.boundary,
                target(Declarer, 61)
            )),
            Err(AppError::StaleLiveAbstich)
        );
    }
}

#[test]
fn live_augen_target_hidden_substitution_changes_nothing() {
    let (mut a, mut b) = (fixture(0, false), fixture(0, true));
    assert_eq!(a.game.view(Seat::Vorhand), b.game.view(Seat::Vorhand));
    assert_ne!(a.recording.deal, b.recording.deal);
    open_target(&mut a);
    open_target(&mut b);
    // Only the session lineage differs between the two sessions.
    let normalised = |s: &Session| {
        let mut v = s.live_abstich().unwrap();
        v.boundary.0 = 0;
        v.id.as_mut().unwrap().lineage = 0;
        v
    };
    for t in all_targets() {
        let (x, y) = (select_target(&mut a, t), select_target(&mut b, t));
        assert_eq!(normalised(&a), normalised(&b));
        assert_eq!((x.card, x.opponent), (y.card, y.opponent));
        for s in [&mut a, &mut b] {
            let id = s.live_abstich().unwrap().id.unwrap();
            s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
                .unwrap();
        }
        assert_eq!(normalised(&a), normalised(&b));
    }
}

#[test]
fn live_augen_target_matches_enumeration_of_every_distribution() {
    let (mut checked, mut seen, mut declarer, mut defender, mut discarded) =
        (0, [0usize; 3], 0, 0, 0);
    for seed in 0..300u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        let human = Seat::from_index((seed % 3) as usize);
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId(((5 - human.index()) % 3) as u8);
        assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        let mut step = seed;
        while !s.game.legal_actions().is_empty() {
            let legal = s.game.legal_actions();
            let a = match s.game.phase() {
                Phase::Reizen if legal.contains(&Action::Bid(18)) && s.game.bid() == 0 => {
                    Action::Bid(18)
                }
                Phase::Reizen if legal.contains(&Action::Hold) => Action::Hold,
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme if seed % 2 == 0 => Action::TakeSkat,
                Phase::SkatAufnahme => Action::Hand,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                _ => {
                    let view = s.game.view(human);
                    if s.game.phase() == Phase::Spiel
                        && s.game.current_seat() == Some(human)
                        && view.current_trick.is_empty()
                        && view.tricks.len() >= 5
                        && legal.len() > 1
                    {
                        open_target(&mut s);
                        for t in all_targets() {
                            let Some((min, max, expected)) = enumerated_target(&view, t) else {
                                continue;
                            };
                            let id = select_target(&mut s, t);
                            assert_eq!(id.opponent, view.declarer);
                            assert_eq!(answer(&mut s, id, expected), R::Correct, "seed {seed}");
                            let e = s.live_abstich().unwrap().augen_target.unwrap();
                            assert_eq!((e.min, e.max), (min, max), "seed {seed} {t:?}");
                            seen[[A::Certain, A::Possible, A::Absent]
                                .iter()
                                .position(|a| *a == expected)
                                .unwrap()] += 1;
                            checked += 1;
                        }
                        if view.declarer == Some(human) {
                            declarer += 1;
                            discarded += usize::from(view.own_skat.is_some());
                        } else {
                            defender += 1;
                        }
                        s.execute(Command::CloseLiveAbstich).unwrap();
                    }
                    step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    legal[(step >> 33) as usize % legal.len()]
                }
            };
            if s.game.current_seat() == Some(human) {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
    }
    assert!(
        checked > 200
            && seen.iter().all(|&n| n > 0)
            && declarer > 0
            && defender > 0
            && discarded > 0,
        "{checked} {seen:?} {declarer} {defender} {discarded}"
    );
}

#[test]
fn live_augen_target_step_follows_an_unaided_answer_and_counts_apart() {
    use crate::practice_catalogue::TargetSide::Declarer;
    let mut s = with_step(fixture(0, false));
    let expected = enumerated_target(&s.game.view(Seat::Vorhand), target(Declarer, 31))
        .unwrap()
        .2;
    open_target(&mut s);
    let id = select_target(&mut s, target(Declarer, 31));
    s.execute(Command::LiveAbstich(id, L::Answer(expected)))
        .unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.augen_target.is_none() && v.response.is_none() && step_view(&s).pending);
    let accepted = live_position(&s.live_abstich.observations[0]).accepted_observations();
    observe(&mut s, id, accepted[0]).unwrap();
    assert!(step_view(&s).matching);
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
    // Help before the answer: no step.
    let id = select_target(&mut s, target(Declarer, 61));
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    s.execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    assert!(s.live_abstich().unwrap().observation.is_none());
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    let summary = reload(&h).summary();
    assert_eq!(summary.augen_target_observation_responses.matching, 1);
    assert_eq!(summary.augen_balance_observation_responses.responses, 0);
    assert_eq!(reload(&h), h);
}

#[test]
fn live_augen_target_persists_with_its_own_denominators_and_migrates() {
    use crate::practice_catalogue::TargetSide::{Declarer, Defenders};
    let mut s = fixture(0, false);
    let expected = enumerated_target(&s.game.view(Seat::Vorhand), target(Declarer, 31))
        .unwrap()
        .2;
    open_target(&mut s);
    let id = select_target(&mut s, target(Declarer, 31));
    s.execute(Command::LiveAbstich(id, L::Answer(expected)))
        .unwrap();
    let id = select_target(&mut s, target(Declarer, 61));
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_target(&mut s, target(Defenders, 90));
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_augen_target_summary(),
        h.live_augen_target_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct, c.skipped), (3, 1, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_augen_balance_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_augen_target[0].presented, 3);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 19, 20] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut abstich = fixture(0, false);
    let id = select(&mut abstich, "SA");
    abstich
        .execute(Command::LiveAbstich(id, L::Answer(A::Possible)))
        .unwrap();
    let mut older = LearningHistory::new();
    let a = older.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut older, a, &abstich);
    let mut v = serde_json::to_value(&older).unwrap();
    assert!(v["live_abstich"][0]["observation"]["id"]["target"].is_null());
    v["format"] = serde_json::json!(20);
    assert_eq!(load(&v).unwrap(), older);
    // Target, placeholder card and named seat must belong to the position.
    let id_path = |v: &mut serde_json::Value, key: &str, new: serde_json::Value| {
        v["live_abstich"][0]["observation"]["id"][key] = new;
    };
    for (key, new) in [
        ("target", serde_json::Value::Null),
        (
            "target",
            serde_json::json!({"side": "Declarer", "threshold": 60}),
        ),
        ("card", serde_json::to_value(c("SA")).unwrap()),
        ("opponent", serde_json::json!("Hinterhand")),
        ("kind", serde_json::json!("Abstich")),
    ] {
        let mut bad = value.clone();
        id_path(&mut bad, key, new.clone());
        assert!(load(&bad).is_err(), "{key} {new}");
    }
}

// The public-reading question (#669). Expectations by enumeration of every
// distribution, never by the analysis under test.
fn open_reading(s: &mut Session) {
    s.execute(Command::StartLivePublicReading).unwrap();
}
fn select_reading(s: &mut Session, suit: Suit, seat: Seat) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLivePublicReading(boundary, suit, seat))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

/// Per seat, whether some or all distributions of the unplayed cards that fit
/// only the public facts (hand sizes and shown voids) give it a card of
/// `class`. Plain counting over places V, M, H, Skat; `own` additionally fixes
/// the viewer's hand and discard.
fn counted(view: &PlayerView, suit: Suit, own: bool) -> [skat_analysis::following::Following; 3] {
    use skat_analysis::following::Following::{Absent, Certain, Possible};
    use skat_core::{CardSet, Follow};
    use std::collections::HashMap;
    let game = view.contract.unwrap().game;
    let class = game.cards_of(Follow::Farbe(suit));
    let mut unplayed = CardSet::ALL;
    let mut voids = [CardSet::EMPTY; 3];
    for t in &view.tricks {
        for (i, &card) in t.cards.iter().enumerate() {
            unplayed.remove(card);
            let seat = (t.leader.index() + i) % 3;
            let led = game.follow(t.cards[0]);
            if game.follow(card) != led {
                voids[seat] |= game.cards_of(led);
            }
        }
    }
    let size = 10 - view.tricks.len();
    let mut sizes = [size, size, size, 2];
    let mut got = [false; 3];
    if own {
        let me = view.seat.index();
        for card in view.hand {
            unplayed.remove(card);
            got[me] |= class.contains(card);
        }
        sizes[me] = 0;
        for card in view.own_skat.into_iter().flatten() {
            unplayed.remove(card);
            sizes[3] -= 1;
        }
    }
    // State: cards left per place and which seats got a card of the class.
    let mut states: HashMap<([usize; 4], [bool; 3]), u128> = HashMap::new();
    states.insert((sizes, got), 1);
    for card in unplayed {
        let mut next = HashMap::new();
        for ((left, got), n) in states {
            for place in 0..4 {
                if left[place] == 0 || (place < 3 && voids[place].contains(card)) {
                    continue;
                }
                let (mut left, mut got) = (left, got);
                left[place] -= 1;
                if place < 3 {
                    got[place] |= class.contains(card);
                }
                *next.entry((left, got)).or_insert(0) += n;
            }
        }
        states = next;
    }
    assert!(!states.is_empty());
    [0, 1, 2].map(|seat| {
        let with: u128 = states
            .iter()
            .filter(|(k, _)| k.1[seat])
            .map(|(_, n)| n)
            .sum();
        let all: u128 = states.values().sum();
        match with {
            0 => Absent,
            n if n == all => Certain,
            _ => Possible,
        }
    })
}

fn reading_answer(f: skat_analysis::following::Following) -> A {
    use skat_analysis::following::Following;
    match f {
        Following::Absent => A::Absent,
        Following::Possible => A::Possible,
        Following::Certain => A::Certain,
    }
}

#[test]
fn live_public_reading_is_chosen_beside_abstich_and_scores_the_public_answer() {
    let mut s = fixture(0, false);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_reading(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::PublicReading);
    assert!(!v.unsupported && v.id.is_none() && v.public_reading.is_none());
    // Kreuz is Trumpf: only the three side suits can be named.
    let suits: Vec<Suit> = v.candidates.iter().map(|c| c.suit()).collect();
    assert_eq!(suits.len(), 3);
    assert!(!suits.contains(&Suit::Kreuz));
    let id = select_reading(&mut s, Suit::Pik, Seat::Mittelhand);
    assert_eq!(
        (id.kind, id.opponent),
        (crate::LiveKind::PublicReading, Some(Seat::Mittelhand))
    );
    let hidden = s.live_abstich().unwrap();
    assert!(hidden.public_reading.is_none() && hidden.response.is_none());
    let view = s.game.view(Seat::Vorhand);
    let public = counted(&view, Suit::Pik, false);
    let private = counted(&view, Suit::Pik, true);
    assert_eq!(answer(&mut s, id, reading_answer(public[1])), R::Correct);
    let shown = s.live_abstich().unwrap();
    let e = shown.public_reading.unwrap();
    assert_eq!((e.public, e.private), (public, private));
    assert_eq!(e.sharpened, [0, 1, 2].map(|i| public[i] != private[i]));
    assert_eq!(
        shown.practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::PublicReading)
    );
    // Another seat of the same suit is its own question; returning to the
    // first one keeps its settled answer.
    let other = select_reading(&mut s, Suit::Pik, Seat::Hinterhand);
    assert!(s.live_abstich().unwrap().response.is_none());
    assert_ne!(id, other);
    assert_eq!(select_reading(&mut s, Suit::Pik, Seat::Mittelhand), id);
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
    assert_eq!(s.live_abstich_observations().len(), 2);
    // Nothing was played, and no card is compared afterwards: the identity
    // card is a marker even if that very card is led.
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(s.game.view(Seat::Vorhand).tricks.len(), 2);
    assert!(s.game.legal_actions().contains(&Action::Play(id.card)) || id.card == c("S7"));
    if s.game.legal_actions().contains(&Action::Play(id.card)) {
        s.execute(Command::Act(Action::Play(id.card))).unwrap();
        s.run_opponents();
        assert!(s.live_compare().is_none());
    }
}

#[test]
fn live_public_reading_help_skip_return_stale_and_unsupported_modes() {
    let mut s = fixture(0, false);
    open_reading(&mut s);
    let boundary = s.live_abstich().unwrap().boundary;
    let id = select_reading(&mut s, Suit::Herz, Seat::Hinterhand);
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.public_reading.is_some() && v.response.is_none());
    let id = select_reading(&mut s, Suit::Karo, Seat::Vorhand);
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let v = s.live_abstich().unwrap();
    assert_eq!(v.response, Some(R::Skipped));
    assert!(v.public_reading.is_none());
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    open_reading(&mut s);
    // Stale boundary, the Trumpf suit, a bare card selection and a count are
    // refused.
    for command in [
        Command::SelectLivePublicReading(
            (boundary.0, boundary.1, boundary.2 + 1),
            Suit::Pik,
            Seat::Mittelhand,
        ),
        Command::SelectLivePublicReading(boundary, Suit::Kreuz, Seat::Mittelhand),
        Command::SelectLiveAbstich(boundary, c("S7")),
    ] {
        assert_eq!(s.execute(command), Err(AppError::StaleLiveAbstich));
    }
    let id = select_reading(&mut s, Suit::Pik, Seat::Mittelhand);
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(A::Count(1)))),
        Err(AppError::StaleLiveAbstich)
    );
    // Another kind's entry does not accept a suit and seat.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLivePublicReading(
            boundary,
            Suit::Pik,
            Seat::Mittelhand
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Null: the question is not offered; the default kind remains.
    let mut null = null_first_seat();
    open_reading(&mut null);
    assert_eq!(
        null.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
    // Before the first completed trick it is not offered either.
    let mut early = at_position(
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Grand)),
        ],
        vec![],
    );
    open_reading(&mut early);
    let v = early.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::Abstich);
    assert_eq!(
        early.execute(Command::SelectLivePublicReading(
            v.boundary,
            Suit::Pik,
            Seat::Mittelhand
        )),
        Err(AppError::StaleLiveAbstich)
    );
}

/// Random Farbspiel and Grand games; the human asks every suit and seat at
/// each own lead after a completed trick.
#[test]
fn live_public_reading_matches_enumeration_of_every_distribution() {
    let (mut checked, mut seen, mut sharpened) = (0, [0usize; 3], 0);
    for seed in 0..60u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId(1);
        let human = Seat::Mittelhand;
        assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        let mut step = seed;
        while !s.game.legal_actions().is_empty() {
            let legal = s.game.legal_actions();
            let a = match s.game.phase() {
                Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                    Action::Bid(23)
                }
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme => Action::Hand,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                _ => {
                    let view = s.game.view(human);
                    if s.game.current_seat() == Some(human)
                        && view.current_trick.is_empty()
                        && !view.tricks.is_empty()
                        && legal.len() > 1
                    {
                        open_reading(&mut s);
                        for card in s.live_abstich().unwrap().candidates {
                            for seat in Seat::ALL {
                                let id = select_reading(&mut s, card.suit(), seat);
                                let public = counted(&view, card.suit(), false);
                                let expected = public[seat.index()];
                                seen[expected as usize] += 1;
                                assert_eq!(
                                    answer(&mut s, id, reading_answer(expected)),
                                    R::Correct,
                                    "seed {seed} {:?} {seat:?}",
                                    card.suit()
                                );
                                let e = s.live_abstich().unwrap().public_reading.unwrap();
                                assert_eq!(e.private, counted(&view, card.suit(), true));
                                sharpened += usize::from(e.sharpened[seat.index()]);
                                checked += 1;
                            }
                        }
                        s.execute(Command::CloseLiveAbstich).unwrap();
                    }
                    step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    legal[(step >> 33) as usize % legal.len()]
                }
            };
            if s.game.current_seat() == Some(human) {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
    }
    assert!(
        checked > 250 && seen.iter().all(|&n| n > 0) && sharpened > 0,
        "{checked} {seen:?} {sharpened}"
    );
}

#[test]
fn live_public_reading_hidden_substitution_changes_nothing() {
    let ask = |swapped| {
        let mut s = fixture(0, swapped);
        open_reading(&mut s);
        let id = select_reading(&mut s, Suit::Herz, Seat::Mittelhand);
        let before = s.live_abstich().unwrap();
        s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
        (
            s.game.view(Seat::Vorhand),
            before,
            s.live_abstich().unwrap().public_reading,
        )
    };
    let (a, b) = (ask(false), ask(true));
    assert_eq!(a.0, b.0, "the two deals share the permitted view");
    assert_eq!((a.1.candidates, a.2), (b.1.candidates, b.2));
}

#[test]
fn live_public_reading_persists_with_its_own_denominators_and_migrates() {
    let mut s = fixture(0, false);
    open_reading(&mut s);
    let id = select_reading(&mut s, Suit::Pik, Seat::Mittelhand);
    let public = counted(&s.game.view(Seat::Vorhand), Suit::Pik, false);
    answer(&mut s, id, reading_answer(public[1]));
    let id = select_reading(&mut s, Suit::Herz, Seat::Hinterhand);
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_reading(&mut s, Suit::Karo, Seat::Vorhand);
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_public_reading_summary(),
        h.live_public_reading_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (3, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_trick_safety_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_public_reading[0].presented, 3);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 20, 21] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(21);
    assert_eq!(
        load(&empty).unwrap().live_public_reading_summary()[0]
            .1
            .presented,
        0
    );
    // The named seat and the marker card are part of the validated identity.
    for (field, bad_value) in [
        ("opponent", serde_json::Value::Null),
        ("card", serde_json::to_value(c("SA")).unwrap()),
    ] {
        let mut bad = value.clone();
        bad["live_abstich"][0]["observation"]["id"][field] = bad_value;
        assert!(load(&bad).is_err(), "{field}");
    }
}

// --- Leading defender: the Trumpf range of declarer or partner (#668) -------

use crate::practice_catalogue::{RangeBound, RangeSeat};

fn range(whose: RangeSeat, bound: RangeBound) -> crate::LiveRange {
    crate::LiveRange { whose, bound }
}
fn all_ranges() -> impl Iterator<Item = crate::LiveRange> {
    use RangeBound::{Largest, Smallest};
    use RangeSeat::{Declarer, Partner};
    [Declarer, Partner]
        .into_iter()
        .flat_map(|w| [Smallest, Largest].map(|b| range(w, b)))
}
/// Mittelhand declares a Kreuz hand game; the human Vorhand leads first.
fn leading_defender_with(swapped: bool, announcement: Announcement) -> Session {
    let (others, skat) = if swapped {
        ("C9 C8 C7 HA HT HK DA DK DQ D7", "HQ H9")
    } else {
        ("C9 HA HT HK HQ H9 DA DK DQ D7", "C8 C7")
    };
    at_position_bids(
        Seat::Vorhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            others,
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            skat,
        ),
        vec![Action::Bid(18), Action::Pass, Action::Pass],
        vec![Action::Hand, Action::Announce(announcement)],
        vec![],
    )
}
fn leading_defender(swapped: bool) -> Session {
    leading_defender_with(swapped, Announcement::plain(GameType::Farbe(Suit::Kreuz)))
}
fn open_range(s: &mut Session) {
    s.execute(Command::StartLiveTrumpfRange).unwrap();
}
fn select_range(s: &mut Session, r: crate::LiveRange) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveTrumpfRange(boundary, r))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}
fn role_seat(view: &PlayerView, whose: RangeSeat) -> Seat {
    let declarer = view.declarer.unwrap();
    match whose {
        RangeSeat::Declarer => declarer,
        RangeSeat::Partner => Seat::ALL
            .into_iter()
            .find(|&s| s != declarer && s != view.seat)
            .unwrap(),
    }
}
/// Independent reference: the fewest and most Trumpf of the asked seat over
/// every compatible distribution of the hidden cards. `None` where there are
/// too many distributions to enumerate.
fn enumerated_range(view: &PlayerView, whose: RangeSeat) -> Option<(u8, u8)> {
    use skat_analysis::sampling::HiddenCards;
    let trumps = view.contract?.game.trumps();
    let seat = role_seat(view, whose);
    let counts: Vec<u8> = HiddenCards::from_view(view)
        .ok()
        .and_then(|h| h.enumerate(100_000))?
        .iter()
        .map(|w| (w.hands[seat.index()] & trumps).len() as u8)
        .collect();
    Some((*counts.iter().min()?, *counts.iter().max()?))
}
fn asked_end((min, max): (u8, u8), bound: RangeBound) -> u8 {
    if bound == RangeBound::Smallest {
        min
    } else {
        max
    }
}

#[test]
fn live_trumpf_range_is_chosen_beside_abstich_and_scores_the_exact_count() {
    let mut s = leading_defender(false);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_range(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::TrumpfRange);
    assert!(!v.unsupported && v.id.is_none() && v.candidates.is_empty());
    let view = s.game.view(Seat::Vorhand);
    // Own hand: four Buben, CA CT CK CQ; three Trumpf are unseen.
    for r in all_ranges() {
        let id = select_range(&mut s, r);
        assert_eq!(
            (id.kind, id.range, id.opponent),
            (
                crate::LiveKind::TrumpfRange,
                Some(r),
                Some(role_seat(&view, r.whose))
            )
        );
        let hidden = s.live_abstich().unwrap();
        assert!(hidden.trumpf_range.is_none() && hidden.response.is_none());
        let expected = asked_end((0, 3), r.bound);
        assert_eq!(answer(&mut s, id, A::Count(expected)), R::Correct, "{r:?}");
        let v = s.live_abstich().unwrap();
        let e = v.trumpf_range.unwrap();
        assert_eq!((e.min, e.max, e.own, e.played, e.unseen), (0, 3, 8, 0, 3));
        assert_eq!(
            v.practice_family(),
            Some(crate::practice_catalogue::PracticeFamily::TrumpfRange)
        );
        assert!(v.observation.is_none());
    }
    // Each role and bound is its own observation; reselecting reuses it.
    assert_eq!(s.live_abstich_observations().len(), 4);
    let r = range(RangeSeat::Declarer, RangeBound::Smallest);
    let first = select_range(&mut s, r);
    assert_eq!(s.live_abstich_observations().len(), 4);
    assert_eq!(s.live_abstich().unwrap().id, Some(first));
    // A wrong number is simply incorrect.
    let mut s = leading_defender(false);
    open_range(&mut s);
    let id = select_range(&mut s, r);
    assert_eq!(answer(&mut s, id, A::Count(2)), R::Incorrect);
    // Nothing was played, and playing a card offers no comparison.
    assert!(s.game.view(Seat::Vorhand).current_trick.is_empty());
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(id.card))).unwrap();
    s.run_opponents();
    assert!(s.live_compare().is_none());
}

#[test]
fn live_trumpf_range_help_skip_return_stale_and_unsupported_modes() {
    use RangeBound::{Largest, Smallest};
    use RangeSeat::{Declarer, Partner};
    let mut s = leading_defender(false);
    open_range(&mut s);
    let boundary = s.live_abstich().unwrap().boundary;
    let id = select_range(&mut s, range(Declarer, Smallest));
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.trumpf_range.is_some() && v.response.is_none());
    let id = select_range(&mut s, range(Partner, Largest));
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    // Other answer shapes, impossible counts, card selections, the other
    // selection command and a stale boundary are refused.
    let id = select_range(&mut s, range(Declarer, Largest));
    for given in [A::Possible, A::Count(12)] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(given))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    let r = range(Declarer, Largest);
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, id.card)),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAugenTarget(
            boundary,
            target(crate::practice_catalogue::TargetSide::Declarer, 61)
        )),
        Err(AppError::StaleLiveAbstich)
    );
    let stale = (boundary.0, boundary.1, boundary.2 + 1);
    assert_eq!(
        s.execute(Command::SelectLiveTrumpfRange(stale, r)),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(
        s.execute(Command::SelectLiveTrumpfRange(boundary, r)),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveTrumpfRange(boundary, r)),
        Err(AppError::StaleLiveAbstich)
    );
    // The declarer, Null, Null Ouvert, a Grand Ouvert, inside a trick, and the
    // open, God Mode and practice modes have no such question.
    let ouvert = |game| {
        leading_defender_with(
            false,
            Announcement {
                game,
                schneider: game != GameType::Null,
                schwarz: game != GameType::Null,
                ouvert: true,
            },
        )
    };
    let mut others = vec![
        fixture(0, false),
        null_first_seat(),
        fixture(1, false),
        leading_defender_with(false, Announcement::plain(GameType::Null)),
        ouvert(GameType::Null),
        ouvert(GameType::Grand),
    ];
    for mode in 0..3 {
        let mut s = leading_defender(false);
        match mode {
            0 => s.config.display = TableDisplay::Open,
            1 => s.config.opponents = Opponents::GodMode,
            _ => s.practice = true,
        }
        others.push(s);
    }
    for (i, mut other) in others.into_iter().enumerate() {
        open_range(&mut other);
        let v = other.live_abstich().unwrap();
        assert!(
            v.unsupported || v.kind != crate::LiveKind::TrumpfRange,
            "{i}"
        );
        assert_eq!(
            other.execute(Command::SelectLiveTrumpfRange(v.boundary, r)),
            Err(AppError::StaleLiveAbstich),
            "{i}"
        );
        assert!(other.live_abstich_observations().is_empty());
    }
}

#[test]
fn live_trumpf_range_hidden_substitution_changes_nothing() {
    let (mut a, mut b) = (leading_defender(false), leading_defender(true));
    assert_eq!(a.game.view(Seat::Vorhand), b.game.view(Seat::Vorhand));
    assert_ne!(a.recording.deal, b.recording.deal);
    open_range(&mut a);
    open_range(&mut b);
    // Only the session lineage differs between the two sessions.
    let normalised = |s: &Session| {
        let mut v = s.live_abstich().unwrap();
        v.boundary.0 = 0;
        v.id.as_mut().unwrap().lineage = 0;
        v
    };
    for r in all_ranges() {
        select_range(&mut a, r);
        select_range(&mut b, r);
        assert_eq!(normalised(&a), normalised(&b));
        for s in [&mut a, &mut b] {
            let id = s.live_abstich().unwrap().id.unwrap();
            s.execute(Command::LiveAbstich(id, L::Answer(A::Count(1))))
                .unwrap();
        }
        assert_eq!(normalised(&a), normalised(&b));
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn live_trumpf_range_matches_enumeration_of_every_distribution() {
    let (mut checked, mut nonzero, mut grand, mut farbe) = (0, 0, 0, 0);
    for seed in 0..300u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        let human = Seat::from_index((seed % 3) as usize);
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId(((5 - human.index()) % 3) as u8);
        assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        let mut step = seed;
        while !s.game.legal_actions().is_empty() {
            let legal = s.game.legal_actions();
            let a = match s.game.phase() {
                Phase::Reizen if legal.contains(&Action::Bid(18)) && s.game.bid() == 0 => {
                    Action::Bid(18)
                }
                Phase::Reizen if legal.contains(&Action::Hold) => Action::Hold,
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme if seed % 2 == 0 => Action::TakeSkat,
                Phase::SkatAufnahme => Action::Hand,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                _ => {
                    let view = s.game.view(human);
                    if s.game.phase() == Phase::Spiel
                        && s.game.current_seat() == Some(human)
                        && view.declarer != Some(human)
                        && view.current_trick.is_empty()
                        && view.tricks.len() >= 4
                        && legal.len() > 1
                    {
                        open_range(&mut s);
                        for r in all_ranges() {
                            let Some(exact) = enumerated_range(&view, r.whose) else {
                                continue;
                            };
                            let id = select_range(&mut s, r);
                            let expected = asked_end(exact, r.bound);
                            assert_eq!(
                                answer(&mut s, id, A::Count(expected)),
                                R::Correct,
                                "seed {seed} {r:?}"
                            );
                            let e = s.live_abstich().unwrap().trumpf_range.unwrap();
                            assert_eq!((e.min, e.max), exact, "seed {seed} {r:?}");
                            nonzero += usize::from(expected > 0);
                            grand += usize::from(game_type == GameType::Grand);
                            farbe += usize::from(game_type != GameType::Grand);
                            checked += 1;
                        }
                        s.execute(Command::CloseLiveAbstich).unwrap();
                    }
                    step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    legal[(step >> 33) as usize % legal.len()]
                }
            };
            if s.game.current_seat() == Some(human) {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
    }
    assert!(
        checked > 100 && nonzero > 0 && grand > 0 && farbe > 0,
        "{checked} {nonzero} {grand} {farbe}"
    );
}

#[test]
fn live_trumpf_range_persists_with_its_own_denominators_and_migrates() {
    use RangeBound::{Largest, Smallest};
    use RangeSeat::{Declarer, Partner};
    let mut s = leading_defender(false);
    open_range(&mut s);
    let id = select_range(&mut s, range(Declarer, Largest));
    s.execute(Command::LiveAbstich(id, L::Answer(A::Count(3))))
        .unwrap();
    let id = select_range(&mut s, range(Partner, Smallest));
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_range(&mut s, range(Partner, Largest));
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_trumpf_range_summary(),
        h.live_trumpf_range_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct, c.skipped), (3, 1, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_augen_target_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_trumpf_range[0].presented, 3);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 20, 21, 22] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut abstich = leading_defender(false);
    let id = select(&mut abstich, "SA");
    abstich.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let mut older = LearningHistory::new();
    let a = older.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut older, a, &abstich);
    let mut v = serde_json::to_value(&older).unwrap();
    assert!(v["live_abstich"][0]["observation"]["id"]["range"].is_null());
    v["format"] = serde_json::json!(22);
    assert_eq!(load(&v).unwrap(), older);
    // Range, placeholder card and named seat must belong to the position.
    for (key, new) in [
        ("range", serde_json::Value::Null),
        ("card", serde_json::to_value(c("SA")).unwrap()),
        ("opponent", serde_json::json!("Hinterhand")),
        ("kind", serde_json::json!("Abstich")),
    ] {
        let mut bad = value.clone();
        bad["live_abstich"][0]["observation"]["id"][key] = new.clone();
        assert!(load(&bad).is_err(), "{key} {new}");
    }
}

// The Trumpf question (#577) at the declarer's lead. The unseen Trumpf are
// counted by hand: HJ DJ HK HQ H8 H7 are out, the Skat is unknown (a Hand
// game) and no void is proven, so after any Trumpf lead the defenders keep at
// least 2 (4 Trumpf over both defenders, 2 in the Skat) and at most 5 (all 6
// with one defender, who follows with one).
fn trumpf_declarer(skat_swapped: bool) -> Session {
    let (vorhand, skat) = if skat_swapped {
        ("HJ HK H8 C7 CK SK S7 DT D9 D8", "S9 D7")
    } else {
        ("HJ HK H8 C7 CK SK S9 DT D9 D8", "S7 D7")
    };
    at_position_bids(
        Seat::Hinterhand,
        deal(
            vorhand,
            "DJ HQ H7 C8 CQ C9 SQ S8 DK DQ",
            "CJ SJ HA HT H9 CA CT SA ST DA",
            skat,
        ),
        vec![Action::Bid(18), Action::Pass, Action::Bid(20), Action::Pass],
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Herz))),
        ],
        vec!["C7", "C8", "CA"],
    )
}

fn bounds(min: u8, max: u8) -> A {
    A::Bounds { min, max }
}

fn open_trumpf(s: &mut Session) {
    s.execute(Command::StartLiveTrumpf).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::TrumpfLeft);
}

#[test]
fn live_trumpf_declarer_chooses_and_answers_two_numbers() {
    let mut s = trumpf_declarer(false);
    let view = s.game.view(Seat::Hinterhand);
    assert!(s.live_abstich().is_none());
    // The plain entry keeps asking Abstich; the Trumpf question is opened apart.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_trumpf(&mut s);
    for (card, given, want) in [
        ("HA", bounds(2, 5), R::Correct),
        ("CJ", bounds(2, 4), R::Incorrect),
        ("H9", bounds(4, 5), R::Incorrect),
    ] {
        let id = select_open(&mut s, card);
        assert_eq!(
            (id.kind, id.opponent),
            (crate::LiveKind::TrumpfLeft, Some(Seat::Hinterhand))
        );
        let v = s.live_abstich().unwrap();
        assert!(v.trumpf_left.is_none() && v.response.is_none() && !v.unsupported);
        assert_eq!(answer(&mut s, id, given), want);
        let shown = s.live_abstich().unwrap().trumpf_left.unwrap();
        assert_eq!((shown.min, shown.max, shown.none_left), (2, 5, false));
    }
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::OpposingTrumpf)
    );
    // A card that is not a Trumpf is unsupported, and answers are refused.
    let id = select_open(&mut s, "CT");
    assert!(s.live_abstich().unwrap().unsupported && id.opponent.is_none());
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(bounds(0, 0)))),
        Err(AppError::StaleLiveAbstich)
    );
    // Only two ordered bounds are answers.
    let id = select_open(&mut s, "SJ");
    for bad in [
        A::Possible,
        A::Certain,
        A::Absent,
        A::Value(3),
        count(2),
        bounds(4, 2),
        bounds(0, 12),
    ] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(bad))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    // Help reveals the bounds and marks assistance; skip settles; nothing is played.
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.trumpf_left.is_some_and(|t| (t.min, t.max) == (2, 5)));
    let id = select_open(&mut s, "HT");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    assert_eq!(s.game.view(Seat::Hinterhand), view);
    // Return, then a stale boundary is refused.
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, c("HA"))),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::StartLiveTrumpf).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich((0, 0, 0), c("HA"))),
        Err(AppError::StaleLiveAbstich)
    );
    // The other kind refuses the pair.
    let mut s = trumpf_declarer(false);
    s.execute(Command::StartLiveAbstich).unwrap();
    let id = select_open(&mut s, "HA");
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(bounds(2, 5)))),
        Err(AppError::StaleLiveAbstich)
    );
}

#[test]
fn live_trumpf_is_unsupported_elsewhere() {
    // Defender seats, the declarer's last seat and Null never ask it.
    for mut s in [
        augen_defender(),
        augen_declarer(),
        null_first_seat(),
        null_second_seat(),
    ] {
        s.execute(Command::StartLiveTrumpf).unwrap();
        assert_ne!(s.live_abstich().unwrap().kind, crate::LiveKind::TrumpfLeft);
    }
}

#[test]
fn live_trumpf_hidden_deal_changes_nothing_with_the_same_view() {
    let (mut a, mut b) = (trumpf_declarer(false), trumpf_declarer(true));
    assert_eq!(a.game.view(Seat::Hinterhand), b.game.view(Seat::Hinterhand));
    open_trumpf(&mut a);
    open_trumpf(&mut b);
    for card in ["HA", "CJ", "CT"] {
        let (ia, ib) = (select_open(&mut a, card), select_open(&mut b, card));
        assert_eq!(
            (ia.card, ia.opponent, ia.kind),
            (ib.card, ib.opponent, ib.kind)
        );
        if ia.opponent.is_some() {
            assert_eq!(
                answer(&mut a, ia, bounds(2, 5)),
                answer(&mut b, ib, bounds(2, 5))
            );
            let (va, vb) = (a.live_abstich().unwrap(), b.live_abstich().unwrap());
            assert_eq!((va.trumpf_left, va.response), (vb.trumpf_left, vb.response));
        }
    }
}

#[test]
fn live_trumpf_persists_with_its_own_denominators_and_migrates() {
    let mut s = trumpf_declarer(false);
    open_trumpf(&mut s);
    let id = select_open(&mut s, "HA");
    assert_eq!(answer(&mut s, id, bounds(2, 5)), R::Correct);
    let id = select_open(&mut s, "CJ");
    assert_eq!(answer(&mut s, id, bounds(0, 4)), R::Incorrect);
    let id = select_open(&mut s, "SJ");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_open(&mut s, "HT");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_trumpf_left_summary(),
        h.live_trumpf_left_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!(
            (c.presented, c.scored, c.correct, c.incorrect, c.skipped),
            (4, 2, 1, 1, 1)
        );
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_augen_balance_summary(),
        reload(&h).live_next_lead_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_trumpf_left[0].presented, 4);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the kind; older files still load.
    for older in [8, 13, 14, 21, 22, 23] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(14);
    assert_eq!(
        load(&empty).unwrap().live_trumpf_left_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, and the kind to the decision.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::json!("Possible");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] =
        serde_json::json!({"Bounds": {"min": 5, "max": 4}});
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["kind"] = serde_json::json!("AugenBalance");
    assert!(load(&bad).is_err());
}

// --- Before a lead: can another seat still follow a side suit (#586) --------

fn open_follow(s: &mut Session) {
    s.execute(Command::StartLiveFollowSuit).unwrap();
}
fn select_follow(s: &mut Session, suit: Suit, seat: Seat) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveFollowSuit(boundary, suit, seat))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}
/// The side suits among the cards the viewer may lead.
fn led_side_suits(view: &PlayerView) -> Vec<Suit> {
    let game = view.contract.unwrap().game;
    Suit::ALL
        .into_iter()
        .filter(|&s| {
            view.legal_actions.iter().any(|a| {
                matches!(a, Action::Play(c) if game.cards_of(skat_core::Follow::Farbe(s)).contains(*c))
            })
        })
        .collect()
}

#[test]
fn live_follow_suit_is_chosen_beside_abstich_and_scores_the_exact_answer() {
    let mut s = fixture(0, false);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_follow(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::FollowSuit);
    assert!(!v.unsupported && v.id.is_none() && v.follow_suit.is_none());
    let view = s.game.view(Seat::Vorhand);
    let suits: Vec<Suit> = v.candidates.iter().map(|c| c.suit()).collect();
    assert_eq!(suits, led_side_suits(&view));
    // Kreuz is Trumpf.
    assert!(!suits.is_empty() && !suits.contains(&Suit::Kreuz));
    let suit = suits[0];
    let id = select_follow(&mut s, suit, Seat::Mittelhand);
    assert_eq!(
        (id.kind, id.opponent),
        (crate::LiveKind::FollowSuit, Some(Seat::Mittelhand))
    );
    let hidden = s.live_abstich().unwrap();
    assert!(hidden.follow_suit.is_none() && hidden.response.is_none());
    assert_eq!(hidden.practice_family(), None);
    let counted = counted(&view, suit, true);
    assert_eq!(answer(&mut s, id, reading_answer(counted[1])), R::Correct);
    let shown = s.live_abstich().unwrap();
    let e = shown.follow_suit.unwrap();
    assert_eq!(
        (e.suit, e.seat, e.answer()),
        (suit, Seat::Mittelhand, counted[1])
    );
    assert_eq!(
        e.seats,
        [
            (Seat::Mittelhand, counted[1]),
            (Seat::Hinterhand, counted[2])
        ]
    );
    assert_eq!(
        shown.practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::FollowSuit)
    );
    // The other seat is its own question; the first keeps its answer.
    let other = select_follow(&mut s, suit, Seat::Hinterhand);
    assert!(s.live_abstich().unwrap().response.is_none());
    assert_ne!(id, other);
    assert_eq!(select_follow(&mut s, suit, Seat::Mittelhand), id);
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
    assert_eq!(s.live_abstich_observations().len(), 2);
    // Nothing was played; the identity card is a marker, so even playing it
    // offers no comparison.
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(s.game.view(Seat::Vorhand), view);
    if s.game.legal_actions().contains(&Action::Play(id.card)) {
        s.execute(Command::Act(Action::Play(id.card))).unwrap();
        s.run_opponents();
        assert!(s.live_compare().is_none());
    }
}

#[test]
fn live_follow_suit_help_skip_return_stale_and_unsupported_modes() {
    let mut s = fixture(0, false);
    open_follow(&mut s);
    let boundary = s.live_abstich().unwrap().boundary;
    let suit = s.live_abstich().unwrap().candidates[0].suit();
    let id = select_follow(&mut s, suit, Seat::Hinterhand);
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(A::Count(1)))),
        Err(AppError::StaleLiveAbstich)
    );
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.follow_suit.is_some() && v.response.is_none());
    let id = select_follow(&mut s, suit, Seat::Mittelhand);
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let v = s.live_abstich().unwrap();
    assert_eq!(v.response, Some(R::Skipped));
    assert!(v.follow_suit.is_none());
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    open_follow(&mut s);
    // Stale boundary, the Trumpf suit, the own seat and a bare card are
    // refused.
    for command in [
        Command::SelectLiveFollowSuit(
            (boundary.0, boundary.1, boundary.2 + 1),
            suit,
            Seat::Mittelhand,
        ),
        Command::SelectLiveFollowSuit(boundary, Suit::Kreuz, Seat::Mittelhand),
        Command::SelectLiveFollowSuit(boundary, suit, Seat::Vorhand),
        Command::SelectLiveAbstich(boundary, c("S7")),
        Command::SelectLivePublicReading(boundary, suit, Seat::Mittelhand),
    ] {
        assert_eq!(
            s.execute(command),
            Err(AppError::StaleLiveAbstich),
            "{command:?}"
        );
    }
    // Another kind's entry does not accept a suit and seat.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveFollowSuit(
            boundary,
            suit,
            Seat::Mittelhand
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Null: the question is not offered; the default kind remains.
    let mut null = null_first_seat();
    open_follow(&mut null);
    assert_eq!(
        null.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
}

/// Random Farbspiel and Grand games with the human in every seat; at each own
/// lead, the first trick included, every side suit of the own leads and both
/// other seats are asked.
#[test]
fn live_follow_suit_matches_enumeration_of_every_distribution() {
    let (mut checked, mut seen, mut first, mut defender) = (0, [0usize; 3], 0, 0);
    for seed in 0..60u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId((seed % 3) as u8);
        let human = crate::PlayerId::HUMAN.seat(s.dealer);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        let mut step = seed;
        while !s.game.legal_actions().is_empty() {
            let legal = s.game.legal_actions();
            let a = match s.game.phase() {
                Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                    Action::Bid(23)
                }
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme => Action::Hand,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                _ => {
                    let view = s.game.view(human);
                    if s.game.current_seat() == Some(human)
                        && view.current_trick.is_empty()
                        && legal.len() > 1
                    {
                        open_follow(&mut s);
                        let v = s.live_abstich().unwrap();
                        // A lead of Trumpf only has no follow-suit question.
                        let offered = !led_side_suits(&view).is_empty();
                        assert_eq!(v.kind == crate::LiveKind::FollowSuit, offered);
                        let candidates = if offered { v.candidates } else { vec![] };
                        let suits: Vec<Suit> = candidates.iter().map(|c| c.suit()).collect();
                        assert_eq!(suits, led_side_suits(&view), "seed {seed}");
                        for suit in suits {
                            let counted = counted(&view, suit, true);
                            for seat in Seat::ALL.into_iter().filter(|&x| x != human) {
                                let id = select_follow(&mut s, suit, seat);
                                let expected = counted[seat.index()];
                                seen[expected as usize] += 1;
                                assert_eq!(
                                    answer(&mut s, id, reading_answer(expected)),
                                    R::Correct,
                                    "seed {seed} {suit:?} {seat:?}"
                                );
                                let e = s.live_abstich().unwrap().follow_suit.unwrap();
                                for (other, status) in e.seats {
                                    assert_eq!(status, counted[other.index()]);
                                }
                                checked += 1;
                                first += usize::from(view.tricks.is_empty());
                                defender += usize::from(view.declarer != Some(human));
                            }
                        }
                        s.execute(Command::CloseLiveAbstich).unwrap();
                    }
                    step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    legal[(step >> 33) as usize % legal.len()]
                }
            };
            if s.game.current_seat() == Some(human) {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
    }
    assert!(
        checked > 250 && seen.iter().all(|&n| n > 0) && first > 0 && defender > 0,
        "{checked} {seen:?} {first} {defender}"
    );
}

#[test]
fn live_follow_suit_hidden_substitution_changes_nothing() {
    let ask = |swapped| {
        let mut s = fixture(0, swapped);
        open_follow(&mut s);
        let suit = s.live_abstich().unwrap().candidates[0].suit();
        let id = select_follow(&mut s, suit, Seat::Mittelhand);
        let before = s.live_abstich().unwrap();
        s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
        (
            s.game.view(Seat::Vorhand),
            before,
            s.live_abstich().unwrap().follow_suit,
        )
    };
    let (a, b) = (ask(false), ask(true));
    assert_eq!(a.0, b.0, "the two deals share the permitted view");
    assert_eq!((a.1.candidates, a.2), (b.1.candidates, b.2));
}

#[test]
fn live_follow_suit_persists_with_its_own_denominators_and_migrates() {
    let mut s = fixture(0, false);
    open_follow(&mut s);
    let view = s.game.view(Seat::Vorhand);
    let suit = s.live_abstich().unwrap().candidates[0].suit();
    let id = select_follow(&mut s, suit, Seat::Mittelhand);
    answer(&mut s, id, reading_answer(counted(&view, suit, true)[1]));
    let id = select_follow(&mut s, suit, Seat::Hinterhand);
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_follow_suit_summary(),
        h.live_follow_suit_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (2, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_public_reading_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_follow_suit[0].presented, 2);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 22, 24] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(24);
    assert_eq!(
        load(&empty).unwrap().live_follow_suit_summary()[0]
            .1
            .presented,
        0
    );
    let mut previous = value.clone();
    previous["format"] = serde_json::json!(25);
    assert!(load(&previous).is_ok());
    // The named seat and the marker card are part of the validated identity.
    for (field, bad_value) in [
        ("opponent", serde_json::Value::Null),
        ("opponent", serde_json::to_value(Seat::Vorhand).unwrap()),
        ("card", serde_json::to_value(c("CA")).unwrap()),
    ] {
        let mut bad = value.clone();
        bad["live_abstich"][0]["observation"]["id"][field] = bad_value;
        assert!(load(&bad).is_err(), "{field}");
    }
}

fn open_standing(s: &mut Session) {
    s.execute(Command::StartLiveTrumpfStanding).unwrap();
}
fn select_standing(s: &mut Session, card: &str) -> LiveAbstichId {
    open_standing(s);
    select_open(s, card)
}

/// Fewest and most Trumpf above `card` in the two other hands, by enumeration
/// of every compatible distribution of the hidden cards. `None` where there
/// are too many distributions to enumerate.
fn enumerated_higher(view: &PlayerView, card: Card) -> Option<(u8, u8)> {
    use skat_analysis::sampling::HiddenCards;
    let worlds = HiddenCards::from_view(view)
        .ok()
        .and_then(|h| h.enumerate(100_000))?;
    let game = view.contract?.game;
    let counts = worlds.iter().map(|w| {
        Seat::ALL
            .into_iter()
            .filter(|&s| s != view.seat)
            .flat_map(|s| w.hands[s.index()])
            .filter(|&h| game.is_trump(h) && game.beats(h, card, card))
            .count() as u8
    });
    Some((counts.clone().min()?, counts.max()?))
}

#[test]
fn live_trumpf_standing_is_chosen_beside_abstich_and_scores_both_bounds() {
    // Herz Hand: of the Trumpf above Herz 9 only the Karo Bube is unseen, and
    // it may lie in the unknown Skat.
    let mut s = fixture(1, false);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_standing(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::TrumpfStanding);
    assert!(!v.unsupported && v.id.is_none() && v.trumpf_standing.is_none());
    // Only own legal Trumpf can be named; a side card is refused.
    let game = s.game.view(Seat::Vorhand).contract.unwrap().game;
    assert!(!v.candidates.is_empty() && v.candidates.iter().all(|&c| game.is_trump(c)));
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(v.boundary, c("SA"))),
        Err(AppError::StaleLiveAbstich)
    );
    let id = select_open(&mut s, "H9");
    assert_eq!(
        (id.kind, id.opponent),
        (crate::LiveKind::TrumpfStanding, Some(Seat::Vorhand))
    );
    let hidden = s.live_abstich().unwrap();
    assert!(hidden.trumpf_standing.is_none() && hidden.response.is_none());
    assert_eq!(answer(&mut s, id, bounds(1, 1)), R::Incorrect);
    let shown = s.live_abstich().unwrap().trumpf_standing.unwrap();
    assert_eq!((shown.min, shown.max, shown.unseen), (0, 1, cards("DJ")));
    // The Kreuz Bube was played, so nothing ranks above the Pik Bube.
    let id = select_open(&mut s, "SJ");
    assert_eq!(answer(&mut s, id, bounds(0, 0)), R::Correct);
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::TrumpfStanding)
    );
    // Nothing was played.
    assert_eq!(s.game.view(Seat::Vorhand).tricks.len(), 2);
    // With the own Skat known, both bounds meet.
    let mut s = fixture(2, false);
    let id = select_standing(&mut s, "CK");
    assert_eq!(answer(&mut s, id, bounds(2, 2)), R::Correct);
}

#[test]
fn live_trumpf_standing_help_skip_return_stale_and_unsupported_modes() {
    let mut s = fixture(1, false);
    let id = select_standing(&mut s, "H9");
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.trumpf_standing.is_some() && v.response.is_none());
    assert_eq!(answer(&mut s, id, bounds(0, 1)), R::Correct);
    let id = select_open(&mut s, "SJ");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    // Reversed, impossible and foreign answers are refused.
    open_standing(&mut s);
    let id = select_open(&mut s, "HQ");
    for wrong in [bounds(1, 0), bounds(0, 11), A::Count(1), A::Possible] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(wrong))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    // Another kind refuses the two numbers.
    s.execute(Command::StartLiveAbstich).unwrap();
    let id = select_open(&mut s, "SA");
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(bounds(0, 1)))),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(
            (boundary.0, boundary.1, boundary.2 + 1),
            c("H9")
        )),
        Err(AppError::StaleLiveAbstich)
    );
    // Null has no such question: the default kind of the decision remains.
    let mut null = null_first_seat();
    open_standing(&mut null);
    assert_eq!(
        null.live_abstich().unwrap().kind,
        crate::LiveKind::NullOvertake
    );
    // A defender at lead is not asked either.
    let mut defender = next_lead_fixture();
    open_standing(&mut defender);
    assert_ne!(
        defender.live_abstich().unwrap().kind,
        crate::LiveKind::TrumpfStanding
    );
}

#[test]
fn live_trumpf_standing_hidden_deal_changes_nothing_with_the_same_view() {
    let screens: Vec<_> = [false, true]
        .into_iter()
        .map(|swapped| {
            let mut s = fixture(0, swapped);
            let id = select_standing(&mut s, "CQ");
            s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
            let v = s.live_abstich().unwrap();
            (v.candidates, v.unsupported, v.trumpf_standing)
        })
        .collect();
    assert!(screens[0].2.is_some());
    assert_eq!(screens[0], screens[1]);
}

#[test]
fn live_trumpf_standing_matches_enumeration_of_every_distribution() {
    let (mut checked, mut open, mut zero, mut without) = (0, 0, 0, 0);
    for seed in 0..400u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        for cards_played in [0, 6, 12, 15, 18, 21, 24] {
            let mut s = Session::new(SessionConfig {
                kontra_re: false,
                ..SessionConfig::default()
            });
            s.dealer = crate::PlayerId(1);
            let human = Seat::Mittelhand;
            assert_eq!(crate::PlayerId::HUMAN.seat(s.dealer), human);
            s.game = Game::new(seed, RuleConfig { kontra_re: false });
            let (mut played, mut step, mut stop) = (0, seed, false);
            while !stop && !s.game.legal_actions().is_empty() {
                let legal = s.game.legal_actions();
                let a = match s.game.phase() {
                    Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                        Action::Bid(23)
                    }
                    Phase::Reizen => Action::Pass,
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                    _ => {
                        let view = s.game.view(human);
                        if played >= cards_played
                            && s.game.current_seat() == Some(human)
                            && view.current_trick.is_empty()
                            && legal.len() > 1
                        {
                            stop = true;
                            break;
                        }
                        step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        played += 1;
                        legal[(step >> 33) as usize % legal.len()]
                    }
                };
                if s.game.current_seat() == Some(human) {
                    s.execute(Command::Act(a)).unwrap();
                } else {
                    s.apply(a).unwrap();
                }
            }
            let view = s.game.view(human);
            if !stop || view.declarer != Some(human) {
                continue;
            }
            open_standing(&mut s);
            let screen = s.live_abstich().unwrap();
            if screen.candidates.is_empty() {
                assert!(screen.unsupported, "seed {seed}");
                without += 1;
                continue;
            }
            for card in screen.candidates {
                s.execute(Command::SelectLiveAbstich(screen.boundary, card))
                    .unwrap();
                let id = s.live_abstich().unwrap().id.unwrap();
                assert_eq!(id.kind, crate::LiveKind::TrumpfStanding);
                let Some((min, max)) = enumerated_higher(&view, card) else {
                    continue;
                };
                assert_eq!(
                    answer(&mut s, id, bounds(min, max)),
                    R::Correct,
                    "seed {seed} {card:?}"
                );
                checked += 1;
                open += usize::from(min < max);
                zero += usize::from(max == 0);
            }
        }
    }
    assert!(
        checked > 100 && open > 0 && zero > 0 && without > 0,
        "{checked} {open} {zero} {without}"
    );
}

#[test]
fn live_trumpf_standing_persists_with_its_own_denominators_and_migrates() {
    let mut s = fixture(1, false);
    let id = select_standing(&mut s, "H9");
    s.execute(Command::LiveAbstich(id, L::Answer(bounds(0, 1))))
        .unwrap();
    let id = select_open(&mut s, "HQ");
    s.execute(Command::LiveAbstich(id, L::Answer(bounds(1, 1))))
        .unwrap();
    let id = select_open(&mut s, "SJ");
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    select_open(&mut s, "HK");
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_trumpf_standing_summary(),
        h.live_trumpf_standing_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (4, 2, 1));
    }
    let summary = reload(&h).summary();
    assert_eq!(summary.live_trumpf_standing[0].presented, 4);
    assert_eq!(summary.live_trick_safety[0].presented, 0);
    assert_eq!(reload(&h).live_abstich_summary()[0].1.presented, 0);
    assert_eq!(summary.live_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 21, 22, 23, 24, 25] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(25);
    assert_eq!(
        load(&empty).unwrap().live_trumpf_standing_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, the kind to the position.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::json!({"Count": 1});
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] = serde_json::json!("Hinterhand");
    assert!(load(&bad).is_err());
}

// The partner-lead question (#657). Expected results are enumerated over every
// compatible distribution of the hidden cards, not taken from `partner_takes`.

/// Vorhand declares a hand Kreuz game and leads SK; Mittelhand discards D7 (void
/// in Spades), the human Hinterhand takes with ST and leads the second trick.
fn partner_lead_fixture() -> Session {
    at_position_as(
        Seat::Hinterhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C8 C7",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["SK", "D7", "ST"],
    )
}

fn open_partner_lead(s: &mut Session) {
    s.execute(Command::StartLivePartnerLead).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::PartnerLead);
}

/// Whether the partner can take the trick after `card`, by enumeration; `None`
/// where the hidden cards allow too many distributions.
fn enumerated_partner(
    s: &Session,
    card: Card,
) -> Option<skat_analysis::partner_takes::PartnerTakes> {
    use skat_analysis::partner_takes::PartnerTakes;
    use skat_analysis::sampling::HiddenCards;
    let me = human_seat(s);
    let view = s.game.view(me);
    let game = view.contract.unwrap().game;
    let declarer = view.declarer.unwrap();
    let worlds = HiddenCards::from_view(&view).unwrap().enumerate(100_000)?;
    let order = [
        Seat::from_index(me.index() + 1),
        Seat::from_index(me.index() + 2),
    ];
    let (mut takes, mut other) = (false, false);
    for w in &worlds {
        let legal = |seat: Seat| skat_core::legal_cards(game, w.hands[seat.index()], Some(card));
        for x in legal(order[0]).iter() {
            for y in legal(order[1]).iter() {
                let winner = skat_core::trick_winner(game, [card, x, y]);
                if winner > 0 && order[winner - 1] != declarer {
                    takes = true;
                } else {
                    other = true;
                }
            }
        }
    }
    Some(match (takes, other) {
        (false, _) => PartnerTakes::Absent,
        (true, true) => PartnerTakes::Possible,
        (true, false) => PartnerTakes::Certain,
    })
}

fn partner_answer(t: skat_analysis::partner_takes::PartnerTakes) -> A {
    use skat_analysis::partner_takes::PartnerTakes;
    match t {
        PartnerTakes::Absent => A::Absent,
        PartnerTakes::Possible => A::Possible,
        PartnerTakes::Certain => A::Certain,
    }
}

fn pick(s: &mut Session, card: Card) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveAbstich(boundary, card))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

fn lead_cards(s: &Session) -> Vec<Card> {
    s.game
        .view(human_seat(s))
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(card) => Some(*card),
            _ => None,
        })
        .collect()
}

#[test]
fn live_partner_lead_is_chosen_beside_abstich_and_matches_enumeration() {
    let mut s = late_partner_lead();
    assert!(s.live_abstich().is_none());
    // The plain entry keeps asking Abstich; the learner chooses the other.
    s.execute(Command::StartLiveAbstich).unwrap();
    assert_eq!(s.live_abstich().unwrap().kind, crate::LiveKind::Abstich);
    let cards = lead_cards(&s);
    let abstich = pick(&mut s, cards[0]);
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_partner_lead(&mut s);
    let mut seen = std::collections::HashSet::new();
    for card in s.live_abstich().unwrap().candidates {
        let id = pick(&mut s, card);
        // The Abstich selection of the same card stays a separate question.
        assert_ne!(id, abstich);
        let view = s.game.view(human_seat(&s));
        let partner = Seat::ALL
            .into_iter()
            .find(|&x| x != view.seat && Some(x) != view.declarer);
        assert_eq!(
            (id.kind, id.opponent),
            (crate::LiveKind::PartnerLead, partner)
        );
        let v = s.live_abstich().unwrap();
        assert!(v.partner_lead.is_none() && v.response.is_none() && !v.unsupported);
        let want = enumerated_partner(&s, card).expect("late enough to enumerate");
        seen.insert(want);
        assert_eq!(answer(&mut s, id, partner_answer(want)), R::Correct);
        assert_eq!(s.live_abstich().unwrap().partner_lead, Some(want));
        assert_eq!(pick(&mut s, card), id);
    }
    assert!(!seen.is_empty());
    assert_eq!(
        s.live_abstich().unwrap().practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::PartnerLead)
    );
    // A different class is a different answer, never Correct; counts and
    // lead answers are refused for this kind; nothing was played.
    let mut s = late_partner_lead();
    let view = s.game.view(human_seat(&s));
    open_partner_lead(&mut s);
    let id = pick(&mut s, cards[1]);
    let want = partner_answer(enumerated_partner(&s, cards[1]).unwrap());
    let wrong = [A::Possible, A::Certain, A::Absent]
        .into_iter()
        .find(|a| *a != want)
        .unwrap();
    assert_ne!(answer(&mut s, id, wrong), R::Correct);
    let id = pick(&mut s, cards[2]);
    for bad in [count(3), A::Value(3)] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(bad))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    assert_eq!(s.game.view(human_seat(&s)), view);
}

#[test]
fn live_partner_lead_help_skip_return_stale_and_unsupported_modes() {
    let mut s = late_partner_lead();
    open_partner_lead(&mut s);
    let cards = lead_cards(&s);
    let foreign = s.game.view(human_seat(&s)).tricks[0].cards[0];
    let id = pick(&mut s, cards[0]);
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let want = enumerated_partner(&s, cards[0]).unwrap();
    assert_eq!(s.live_abstich().unwrap().partner_lead, Some(want));
    assert!(s.live_abstich().unwrap().assisted);
    let id = pick(&mut s, cards[1]);
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    assert!(s.live_abstich().unwrap().partner_lead.is_none());
    // Return keeps the settled state; a stale boundary or foreign card is refused.
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, cards[2])),
        Err(AppError::StaleLiveAbstich)
    );
    open_partner_lead(&mut s);
    assert_eq!(
        s.execute(Command::SelectLiveAbstich((0, 0, 0), cards[2])),
        Err(AppError::StaleLiveAbstich)
    );
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, foreign)),
        Err(AppError::StaleLiveAbstich)
    );
    let id = pick(&mut s, cards[1]);
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Skipped));
    // Playing on invalidates the old identity.
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(cards[1]))).unwrap();
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Answer(A::Possible))),
        Err(AppError::StaleLiveAbstich)
    );
    // Other seats and modes never ask it: the choice falls back to Abstich.
    for mut other in [fixture(1, false), next_lead_fixture(), null_defender_lead()] {
        other.execute(Command::StartLivePartnerLead).unwrap();
        assert_ne!(
            other.live_abstich().unwrap().kind,
            crate::LiveKind::PartnerLead
        );
    }
}

#[test]
fn live_partner_lead_hidden_deal_changes_nothing_with_the_same_view() {
    let mut a = partner_lead_fixture();
    // Swap the two hidden Skat cards: the acting seat's view is unchanged.
    let mut b = at_position_as(
        Seat::Hinterhand,
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 HA HT HK HQ H9 DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "C7 C8",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec!["SK", "D7", "ST"],
    );
    open_partner_lead(&mut a);
    open_partner_lead(&mut b);
    for card in a.live_abstich().unwrap().candidates {
        let (ia, ib) = (pick(&mut a, card), pick(&mut b, card));
        assert_eq!((ia.opponent, ia.kind), (ib.opponent, ib.kind));
        let given = A::Possible;
        assert_eq!(answer(&mut a, ia, given), answer(&mut b, ib, given));
        let (va, vb) = (a.live_abstich().unwrap(), b.live_abstich().unwrap());
        assert_eq!(
            (va.partner_lead, va.response),
            (vb.partner_lead, vb.response)
        );
    }
}

/// A seeded Farbspiel or Grand game, played randomly (declarer Hand) until the
/// human defender leads a trick with a choice after `cards_played` cards.
fn partner_lead_position(seed: u64, cards_played: usize) -> Option<Session> {
    let mut s = Session::new(SessionConfig {
        kontra_re: false,
        ..SessionConfig::default()
    });
    s.dealer = crate::PlayerId(if seed.is_multiple_of(2) { 1 } else { 0 });
    let human = crate::PlayerId::HUMAN.seat(s.dealer);
    s.game = Game::new(seed, RuleConfig { kontra_re: false });
    let game_type = [GameType::Farbe(Suit::Herz), GameType::Grand][(seed % 2) as usize];
    let (mut played, mut step) = (0, seed);
    while !s.game.legal_actions().is_empty() {
        let legal = s.game.legal_actions();
        let a = match s.game.phase() {
            Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                Action::Bid(23)
            }
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
            _ => {
                let view = s.game.view(human);
                if played >= cards_played
                    && s.game.current_seat() == Some(human)
                    && view.current_trick.is_empty()
                    && view.declarer.is_some_and(|d| d != human)
                    && legal.len() > 1
                {
                    return Some(s);
                }
                step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                played += 1;
                legal[(step >> 33) as usize % legal.len()]
            }
        };
        if s.game.current_seat() == Some(human) {
            s.execute(Command::Act(a)).unwrap();
        } else {
            s.apply(a).unwrap();
        }
    }
    None
}

/// The first late position whose every lead can be enumerated.
fn late_partner_lead() -> Session {
    (0..)
        .filter_map(|seed| partner_lead_position(seed, 18))
        .find(|s| {
            let leads = lead_cards(s);
            leads.len() >= 3
                && leads
                    .iter()
                    .all(|&card| enumerated_partner(s, card).is_some())
        })
        .unwrap()
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn live_partner_lead_matches_enumeration_of_every_distribution() {
    let (mut checked, mut seen) = (0, [0usize; 3]);
    for seed in 0..1500u64 {
        for cards_played in [18, 21, 24] {
            let Some(mut s) = partner_lead_position(seed, cards_played) else {
                continue;
            };
            s.execute(Command::StartLivePartnerLead).unwrap();
            for card in s.live_abstich().unwrap().candidates {
                let id = pick(&mut s, card);
                assert_eq!(id.kind, crate::LiveKind::PartnerLead);
                let Some(outcome) = enumerated_partner(&s, card) else {
                    continue;
                };
                seen[outcome as usize] += 1;
                assert_eq!(
                    answer(&mut s, id, partner_answer(outcome)),
                    R::Correct,
                    "seed {seed} {card:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(
        checked > 100 && seen.iter().all(|&n| n > 0),
        "{checked} {seen:?}"
    );
}

#[test]
fn live_partner_lead_persists_with_its_own_denominators_and_migrates() {
    let mut s = with_step(late_partner_lead());
    open_partner_lead(&mut s);
    let cards = lead_cards(&s);
    let id = pick(&mut s, cards[0]);
    let right = partner_answer(enumerated_partner(&s, cards[0]).unwrap());
    s.execute(Command::LiveAbstich(id, L::Answer(right)))
        .unwrap();
    // The step (#692): the class stays hidden until it is settled.
    let v = s.live_abstich().unwrap();
    assert!(v.response.is_none() && v.partner_lead.is_none() && step_view(&s).pending);
    observe(&mut s, id, Observation::SeatOrder).unwrap();
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
    assert!(step_view(&s).matching);
    let id = pick(&mut s, cards[1]);
    s.execute(Command::LiveAbstich(id, L::Skip)).unwrap();
    pick(&mut s, cards[2]);
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_partner_lead_summary(),
        h.live_partner_lead_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct, c.skipped), (3, 1, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_overtake_summary(),
        reload(&h).live_next_lead_summary(),
        reload(&h).live_augen_balance_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    let summary = reload(&h).summary();
    assert_eq!(summary.live_partner_lead[0].presented, 3);
    assert_eq!(summary.live_next_lead[0].presented, 0);
    let steps = summary.partner_lead_observation_responses;
    assert_eq!((steps.responses, steps.chosen, steps.matching), (1, 1, 1));
    assert_eq!(summary.trick_safety_observation_responses.responses, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the kind; older files still load unchanged.
    for older in [8, 15, 20, 22, 23, 24, 25, 26] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(26);
    assert_eq!(
        load(&empty).unwrap().live_partner_lead_summary()[0]
            .1
            .presented,
        0
    );
    // The answer must belong to the kind, and the kind to the decision.
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["given"] = serde_json::json!({"Count": 3});
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["kind"] = serde_json::json!("NullStay");
    assert!(load(&bad).is_err());
    let mut bad = value.clone();
    bad["live_abstich"][0]["observation"]["id"]["opponent"] =
        serde_json::to_value(s.game.view(human_seat(&s)).declarer).unwrap();
    assert!(load(&bad).is_err());
}

#[test]
fn live_partner_lead_compares_with_the_played_trick() {
    for index in [0, 1] {
        let mut s = late_partner_lead();
        open_partner_lead(&mut s);
        let card = lead_cards(&s)[index];
        let id = pick(&mut s, card);
        let want = enumerated_partner(&s, card);
        answer(&mut s, id, partner_answer(want.unwrap()));
        s.execute(Command::CloseLiveAbstich).unwrap();
        s.execute(Command::Act(Action::Play(card))).unwrap();
        s.run_opponents();
        let v = s.live_compare().expect("a settled question offers it");
        assert_eq!(v.kind, crate::LiveKind::PartnerLead);
        assert_eq!(v.evidence.partner_lead, want);
        assert_eq!(v.occurred, Some(v.winner) == v.id.opponent);
    }
}

// --- History format gates per kind and fresh family (#675) -----------------

/// Loads `history` stamped with every readable format: unchanged from `first`
/// on, refused below it and, without `first`, in every format.
fn pin_formats(history: &LearningHistory, first: Option<u32>, what: &str) {
    let mut value = serde_json::to_value(history).unwrap();
    for format in crate::LEARNING_FORMATS_READ {
        value["format"] = format.into();
        let loaded = LearningHistory::read_local(value.to_string().as_bytes());
        if first.is_some_and(|first| format >= first) {
            assert_eq!(loaded.as_ref(), Ok(history), "{what} in format {format}");
        } else {
            assert_eq!(
                loaded,
                Err(crate::LearningFileError::Invalid(
                    crate::LearningError::InvalidProvenance
                )),
                "{what} in format {format}"
            );
        }
    }
}

/// One presented question of `kind` and the first format that may hold it.
/// Pinned independently of the production table.
fn pinned_live(kind: crate::LiveKind) -> (u32, Session) {
    use crate::LiveKind as K;
    use crate::practice_catalogue::TargetSide::Declarer;
    let opened = |mut s: Session, open: fn(&mut Session), card: &str| {
        open(&mut s);
        select_open(&mut s, card);
        s
    };
    let selected = |mut s: Session, card: &str| {
        select(&mut s, card);
        s
    };
    match kind {
        K::Abstich => (6, selected(fixture(1, false), "CA")),
        K::Overtake => (9, selected(overtake_fixture(), "D7")),
        K::NextLead => (11, selected(next_lead_fixture(), "ST")),
        K::NullOvertake => (12, selected(null_first_seat(), "CK")),
        K::NullStay => (13, selected(null_defender_lead(), "CQ")),
        K::AugenBalance => (14, opened(augen_defender(), open_augen, "ST")),
        K::NullExposure => {
            let mut s = null_first_seat();
            select_exposure(&mut s, c("H8"));
            (16, s)
        }
        K::TrickSafety => (18, opened(fixture(0, false), open_safety, "SA")),
        K::AugenTarget => {
            let mut s = fixture(0, false);
            open_target(&mut s);
            select_target(&mut s, target(Declarer, 31));
            (21, s)
        }
        K::PublicReading => {
            let mut s = fixture(0, false);
            open_reading(&mut s);
            select_reading(&mut s, Suit::Pik, Seat::Mittelhand);
            (22, s)
        }
        K::TrumpfRange => {
            let mut s = leading_defender(false);
            open_range(&mut s);
            select_range(&mut s, range(RangeSeat::Declarer, RangeBound::Largest));
            (23, s)
        }
        K::TrumpfLeft => (24, opened(trumpf_declarer(false), open_trumpf, "HA")),
        K::FollowSuit => {
            let mut s = fixture(0, false);
            open_follow(&mut s);
            let suit = s.live_abstich().unwrap().candidates[0].suit();
            select_follow(&mut s, suit, Seat::Mittelhand);
            (25, s)
        }
        K::TrumpfStanding => (26, opened(fixture(1, false), open_standing, "H9")),
        K::HandValue => {
            let mut s = gap();
            open_hand_value(&mut s, GameType::Grand);
            (29, s)
        }
        K::Discard => {
            let mut s = druecken(false);
            open_discard(&mut s, GameType::Grand, "CJ SJ");
            (31, s)
        }
        K::PartnerLead => {
            let mut s = late_partner_lead();
            open_partner_lead(&mut s);
            let card = lead_cards(&s)[0];
            pick(&mut s, card);
            (27, s)
        }
        K::TrickNews => {
            let mut s = fixture(0, false);
            open_news(&mut s);
            (28, s)
        }
    }
}

#[test]
fn every_live_kind_is_accepted_exactly_from_its_first_format() {
    use crate::LiveKind as K;
    for kind in [
        K::Abstich,
        K::Overtake,
        K::NextLead,
        K::NullOvertake,
        K::AugenBalance,
        K::NullStay,
        K::TrickSafety,
        K::NullExposure,
        K::PartnerLead,
        K::AugenTarget,
        K::PublicReading,
        K::TrumpfLeft,
        K::TrumpfRange,
        K::FollowSuit,
        K::TrumpfStanding,
        K::TrickNews,
        K::HandValue,
        K::Discard,
    ] {
        let (first, s) = pinned_live(kind);
        assert_eq!(s.live_abstich().unwrap().kind, kind);
        let mut h = LearningHistory::new();
        let a = h.begin_attempt(AttemptKind::Series).unwrap();
        persist(&mut h, a, &s);
        assert_eq!(h.live_abstich_entries().len(), 1, "{kind:?}");
        pin_formats(&h, Some(first), &format!("{kind:?}"));
    }
}

#[test]
fn every_fresh_family_is_accepted_exactly_from_its_first_format() {
    use crate::practice_catalogue::PracticeFamily as F;
    use crate::{FocusAction, FocusCommand, TrainingSession};
    // Every family with its first fresh format; `None` offers no fresh positions.
    let pinned = |family| match family {
        F::SideCardVulnerability => Some(15),
        F::OpposingTrumpf | F::TrumpfStanding | F::AugenTarget | F::TrumpfRange => Some(16),
        F::NullOvertaking | F::PartnerOvertaking | F::AugenBalance | F::NextLead | F::Druecken => {
            Some(17)
        }
        F::NullDefender | F::NullExposure | F::TrickNews | F::FollowSuit => Some(19),
        F::PublicReading | F::TrickSafety | F::PartnerLead => Some(20),
        F::RemainingTrumpf | F::ProvenVoid => Some(30),
        F::HandStructure | F::GameValue => Some(32),
    };
    for family in [
        F::RemainingTrumpf,
        F::ProvenVoid,
        F::SideCardVulnerability,
        F::PartnerOvertaking,
        F::HandStructure,
        F::GameValue,
        F::NextLead,
        F::NullOvertaking,
        F::Druecken,
        F::AugenBalance,
        F::OpposingTrumpf,
        F::NullDefender,
        F::TrumpfStanding,
        F::NullExposure,
        F::PublicReading,
        F::TrickNews,
        F::FollowSuit,
        F::PartnerLead,
        F::TrumpfRange,
        F::TrickSafety,
        F::AugenTarget,
    ] {
        let mut h = LearningHistory::new();
        let level = crate::AssistanceLevel::AnswerBeforeReveal;
        let mut catalogue = TrainingSession::catalogue(family, level, &mut h, true).unwrap();
        catalogue
            .execute_focus(FocusCommand::Skip, &mut h, true)
            .unwrap();
        let fresh = catalogue.fresh_position(&mut h);
        let first = pinned(family);
        assert_eq!(fresh.is_ok(), first.is_some(), "{family:?}");
        if first.is_some() {
            assert!(
                h.fresh_entries().iter().any(|e| e.source.family == family
                    && matches!(e.entry.action, FocusAction::Presented)),
                "{family:?}"
            );
            pin_formats(&h, first, &format!("{family:?}"));
        }
    }
}

// --- Before a lead: what did the last trick newly prove (#680) --------------

fn open_news(s: &mut Session) {
    s.execute(Command::StartLiveTrickNews).unwrap();
}
/// The answer counted from the shared evidence, written out independently of
/// the catalogue helper: a seat has news if the trick proved a new void for it
/// or moved its range beyond its own Trumpf play.
fn news_seats(news: &skat_analysis::trick_news::TrickNews) -> u8 {
    news.trumpf
        .iter()
        .filter(|t| {
            let own = u8::from(t.played_trumpf);
            news.new_voids[t.seat.index()].is_some()
                || t.after.min != t.before.min.saturating_sub(own)
                || t.after.max != t.before.max.saturating_sub(own)
        })
        .count() as u8
}

#[test]
fn live_trick_news_is_presented_on_entry_and_hidden_until_answered() {
    let mut s = fixture(0, false);
    let view = s.game.view(Seat::Vorhand);
    let news = skat_analysis::trick_news::trick_news(&view).unwrap();
    open_news(&mut s);
    let v = s.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::TrickNews);
    assert!(!v.unsupported && v.candidates.is_empty());
    assert!(v.trick_news.is_none() && v.response.is_none());
    assert_eq!(v.practice_family(), None);
    let id = v.id.unwrap();
    assert_eq!(
        (id.kind, id.opponent, id.target, id.range),
        (crate::LiveKind::TrickNews, view.declarer, None, None)
    );
    // Other answer shapes and impossible counts are refused.
    for given in [A::Possible, A::Count(3), A::Bounds { min: 0, max: 1 }] {
        assert_eq!(
            s.execute(Command::LiveAbstich(id, L::Answer(given))),
            Err(AppError::StaleLiveAbstich)
        );
    }
    assert_eq!(answer(&mut s, id, A::Count(news_seats(&news))), R::Correct);
    let shown = s.live_abstich().unwrap();
    assert_eq!(shown.trick_news, Some(news));
    assert_eq!(
        shown.practice_family(),
        Some(crate::practice_catalogue::PracticeFamily::TrickNews)
    );
    // Entering again returns to the same settled question; nothing was played
    // and the placeholder card offers no comparison.
    s.execute(Command::CloseLiveAbstich).unwrap();
    open_news(&mut s);
    assert_eq!(s.live_abstich().unwrap().id, Some(id));
    assert_eq!(s.live_abstich().unwrap().response, Some(R::Correct));
    assert_eq!(s.live_abstich_observations().len(), 1);
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(s.game.view(Seat::Vorhand), view);
    s.execute(Command::Act(Action::Play(id.card))).unwrap();
    s.run_opponents();
    assert!(s.live_compare().is_none());
}

#[test]
fn live_trick_news_help_skip_return_stale_and_unsupported_modes() {
    let mut s = fixture(0, false);
    open_news(&mut s);
    let id = s.live_abstich().unwrap().id.unwrap();
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let v = s.live_abstich().unwrap();
    assert!(v.assisted && v.trick_news.is_some() && v.response.is_none());
    let mut skipped = fixture(0, false);
    open_news(&mut skipped);
    let other = skipped.live_abstich().unwrap().id.unwrap();
    skipped
        .execute(Command::LiveAbstich(other, L::Skip))
        .unwrap();
    let v = skipped.live_abstich().unwrap();
    assert_eq!(v.response, Some(R::Skipped));
    assert!(v.trick_news.is_none());
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    // It names nothing: a card, a suit or a range is refused, and so is the
    // old identity under another entry.
    open_news(&mut s);
    let boundary = s.live_abstich().unwrap().boundary;
    assert_eq!(
        s.execute(Command::SelectLiveAbstich(boundary, id.card)),
        Err(AppError::StaleLiveAbstich)
    );
    // The next decision refuses the old identity.
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Play(id.card))).unwrap();
    s.run_opponents();
    assert_eq!(
        s.execute(Command::LiveAbstich(id, L::Help)),
        Err(AppError::StaleLiveAbstich)
    );
    // First trick, Null and a card already on the table: the question is not
    // offered; entry stays available with the decision's default kind.
    let first = at_position(
        deal(
            "CJ SJ HJ DJ CA CT CK CQ SA SK",
            "C9 C8 C7 HA HT HK DA DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
            "HQ H9",
        ),
        vec![
            Action::Hand,
            Action::Announce(Announcement::plain(GameType::Farbe(Suit::Kreuz))),
        ],
        vec![],
    );
    for mut s in [first, null_first_seat(), fixture(1, false)] {
        let view = s.game.view(human_seat(&s));
        if view.current_trick.is_empty() && !view.tricks.is_empty() {
            continue;
        }
        open_news(&mut s);
        let v = s.live_abstich().unwrap();
        assert_ne!(v.kind, crate::LiveKind::TrickNews);
        assert!(v.id.is_none() && s.live_abstich_observations().is_empty());
    }
}

/// Random Farbspiel and Grand games with the human in every seat; every own
/// lead after the first trick is asked. 0 is an answer like any other.
#[test]
fn live_trick_news_scores_the_shared_evidence_in_random_games() {
    let (mut seen, mut defender, mut empty) = ([0usize; 3], 0, 0);
    for seed in 0..60u64 {
        let game_type = match seed % 5 {
            0 => GameType::Grand,
            n => GameType::Farbe(Suit::ALL[n as usize - 1]),
        };
        let mut s = Session::new(SessionConfig {
            kontra_re: false,
            ..SessionConfig::default()
        });
        s.dealer = crate::PlayerId((seed % 3) as u8);
        let human = crate::PlayerId::HUMAN.seat(s.dealer);
        s.game = Game::new(seed, RuleConfig { kontra_re: false });
        let mut step = seed;
        while !s.game.legal_actions().is_empty() {
            let legal = s.game.legal_actions();
            let a = match s.game.phase() {
                Phase::Reizen if legal.contains(&Action::Bid(23)) && s.game.bid() == 0 => {
                    Action::Bid(23)
                }
                Phase::Reizen => Action::Pass,
                Phase::SkatAufnahme => Action::Hand,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                _ => {
                    let view = s.game.view(human);
                    if s.game.current_seat() == Some(human) && legal.len() > 1 {
                        open_news(&mut s);
                        let v = s.live_abstich().unwrap();
                        let lead = view.current_trick.is_empty() && !view.tricks.is_empty();
                        assert_eq!(v.kind == crate::LiveKind::TrickNews, lead);
                        if lead {
                            let news = skat_analysis::trick_news::trick_news(&view).unwrap();
                            let n = news_seats(&news);
                            // A void the trick proved only for the viewer is news
                            // about no other seat.
                            assert!(!news.is_empty() || n == 0);
                            empty += usize::from(news.is_empty());
                            seen[usize::from(n)] += 1;
                            defender += usize::from(view.declarer != Some(human));
                            let id = v.id.unwrap();
                            let wrong = (n + 1) % 3;
                            assert_eq!(
                                answer(&mut s, id, A::Count(wrong)),
                                R::Incorrect,
                                "seed {seed}"
                            );
                            assert_eq!(s.live_abstich().unwrap().trick_news, Some(news));
                        }
                        s.execute(Command::CloseLiveAbstich).unwrap();
                    }
                    step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    legal[(step >> 33) as usize % legal.len()]
                }
            };
            if s.game.current_seat() == Some(human) {
                s.execute(Command::Act(a)).unwrap();
            } else {
                s.apply(a).unwrap();
            }
        }
    }
    assert!(
        seen.iter().all(|&n| n > 0) && defender > 0 && empty > 0,
        "{seen:?} {defender} {empty}"
    );
}

#[test]
fn live_trick_news_hidden_substitution_changes_nothing() {
    let ask = |swapped| {
        let mut s = fixture(0, swapped);
        open_news(&mut s);
        let before = s.live_abstich().unwrap();
        s.execute(Command::LiveAbstich(before.id.unwrap(), L::Help))
            .unwrap();
        (
            s.game.view(Seat::Vorhand),
            before,
            s.live_abstich().unwrap().trick_news,
        )
    };
    let (a, b) = (ask(false), ask(true));
    assert_eq!(a.0, b.0, "the two deals share the permitted view");
    assert_eq!(
        (a.1.kind, a.1.trick_news, a.2),
        (b.1.kind, b.1.trick_news, b.2)
    );
}

#[test]
fn live_trick_news_persists_with_its_own_denominators_and_migrates() {
    let mut s = fixture(0, false);
    let news = skat_analysis::trick_news::trick_news(&s.game.view(Seat::Vorhand)).unwrap();
    open_news(&mut s);
    let id = s.live_abstich().unwrap().id.unwrap();
    answer(&mut s, id, A::Count(news_seats(&news)));
    let mut h = LearningHistory::new();
    let a = h.begin_attempt(AttemptKind::Series).unwrap();
    persist(&mut h, a, &s);
    persist(&mut h, a, &s);
    for rows in [
        reload(&h).live_trick_news_summary(),
        h.live_trick_news_summary(),
    ] {
        let c = rows[0].1;
        assert_eq!((c.presented, c.scored, c.correct), (1, 1, 1));
    }
    for other in [
        reload(&h).live_abstich_summary(),
        reload(&h).live_follow_suit_summary(),
    ] {
        assert_eq!(other[0].1.presented, 0);
    }
    assert_eq!(reload(&h).summary().live_trick_news[0].presented, 1);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the new kind; older files still load.
    for older in [8, 21, 27] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut empty = serde_json::to_value(LearningHistory::new()).unwrap();
    empty["format"] = serde_json::json!(27);
    assert_eq!(
        load(&empty).unwrap().live_trick_news_summary()[0]
            .1
            .presented,
        0
    );
    // The placeholder card, the declarer and the answer shape are validated.
    for (pointer, bad_value) in [
        (
            "/live_abstich/0/observation/id/opponent",
            serde_json::Value::Null,
        ),
        (
            "/live_abstich/0/observation/id/card",
            serde_json::to_value(c("D7")).unwrap(),
        ),
        (
            "/live_abstich/0/observation/given",
            serde_json::json!({"Count": 3}),
        ),
    ] {
        let mut bad = value.clone();
        assert_ne!(bad.pointer(pointer), Some(&bad_value), "{pointer}");
        *bad.pointer_mut(pointer).unwrap() = bad_value;
        assert!(load(&bad).is_err(), "{pointer}");
    }
}

// --- At the own Reizen decision: Spitzen and game value (#676) --------------

use crate::LiveHandValue;
use crate::practice_catalogue::{HandFact, PracticeCase, PracticeFeedback, PracticePosition};
use skat_core::Seat;

const HAND_GAMES: [GameType; 5] = [
    GameType::Farbe(Suit::Kreuz),
    GameType::Farbe(Suit::Pik),
    GameType::Farbe(Suit::Herz),
    GameType::Farbe(Suit::Karo),
    GameType::Grand,
];

/// The human asks first (Mittelhand) with `hand`; `rest` fills the others.
fn reizen(hand: &str, vorhand: &str, hinterhand: &str, skat: &str) -> Session {
    at_position_bids(
        Seat::Mittelhand,
        deal(vorhand, hand, hinterhand, skat),
        vec![],
        vec![],
        vec![],
    )
}

/// The hand and bidding of the catalogue case `hand-structure.boundary`:
/// Hinterhand after Mittelhand passed, Pik, Herz and Karo Bube without the
/// Kreuz Bube.
fn gap() -> Session {
    gap_deal(
        "CJ CK CQ C9 C8 C7 SQ S9 S8 S7",
        "ST HT HK HQ H9 H8 H7 DT DK DQ",
        "D8 D7",
    )
}

fn gap_deal(vorhand: &str, mittelhand: &str, skat: &str) -> Session {
    at_position_bids(
        Seat::Hinterhand,
        deal(vorhand, mittelhand, "SJ HJ DJ CA CT SA SK HA DA D9", skat),
        vec![Action::Pass],
        vec![],
        vec![],
    )
}

fn open_hand_value(s: &mut Session, game: GameType) -> LiveAbstichId {
    s.execute(Command::StartLiveHandValue).unwrap();
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveHandValue(boundary, game))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

fn given(mit: bool, spitzen: u8, value: u16) -> A {
    A::HandValue {
        mit,
        spitzen,
        value,
    }
}

#[test]
fn live_hand_value_scores_fixed_hands_like_the_hand_structure_evaluator() {
    // Hand-derived: (mit, Spitzen, value) per Kreuz, Pik, Herz, Karo, Grand.
    let gap_expected = [
        (false, 1, 24),
        (false, 1, 22),
        (false, 1, 20),
        (false, 1, 18),
        (false, 1, 48),
    ];
    // Kreuz and Pik Bube, no Herz Bube: the Karo Bube after the gap never
    // counts. With every Bube the run goes on into the suit.
    let run = || {
        reizen(
            "CJ SJ DJ CA SA HA DA D9 D8 D7",
            "HJ CK CQ C9 C8 C7 SK SQ S9 S8",
            "ST S7 HT HK HQ H9 H8 H7 DT DK",
            "DQ CT",
        )
    };
    let run_expected = [
        (true, 2, 36),
        (true, 2, 33),
        (true, 2, 30),
        (true, 2, 27),
        (true, 2, 72),
    ];
    let all = || {
        reizen(
            "CJ SJ HJ DJ CA CT SA ST HA DA",
            "CK CQ C9 C8 C7 SK SQ S9 S8 S7",
            "HT HK HQ H9 H8 H7 DT DK DQ D9",
            "D8 D7",
        )
    };
    let all_expected = [
        (true, 6, 84),
        (true, 6, 77),
        (true, 5, 60),
        (true, 5, 54),
        (true, 4, 120),
    ];
    for (build, expected) in [
        (&gap as &dyn Fn() -> Session, gap_expected),
        (&run, run_expected),
        (&all, all_expected),
    ] {
        for (game, (mit, n, value)) in HAND_GAMES.into_iter().zip(expected) {
            let mut s = build();
            let before = s.view();
            let view = s.game.view(s.game.current_seat().unwrap());
            let id = open_hand_value(&mut s, game);
            assert_eq!(
                (id.kind, id.asked),
                (crate::LiveKind::HandValue, Some(game))
            );
            let pending = s.live_abstich().unwrap();
            assert!(pending.hand_value.is_none() && pending.response.is_none());
            assert!(pending.candidates.is_empty() && !pending.unsupported);
            assert_eq!(answer(&mut s, id, given(mit, n, value)), R::Correct);
            let found = s.live_abstich().unwrap().hand_value.unwrap();
            assert_eq!(
                found,
                LiveHandValue {
                    game,
                    mit,
                    spitzen: n,
                    value
                }
            );
            // The same facts as the `hand-structure` catalogue evaluator.
            let PracticeFeedback::Structure {
                fact: HandFact::Spitzen,
                structure: Some(catalogue),
            } = PracticePosition::live_spitzen(view, game).feedback()
            else {
                panic!("a Reizen view has a hand structure")
            };
            assert_eq!((catalogue.spitzen.mit, catalogue.spitzen.count), (mit, n));
            // Nothing was bid.
            s.execute(Command::CloseLiveAbstich).unwrap();
            assert_eq!(s.view(), before);
        }
    }
    // The catalogue case itself: the same permitted view, the same evaluator
    // result for the case's own question.
    let case = PracticeCase::find("hand-structure.boundary", 1).unwrap();
    let position = case.position().unwrap();
    let mut s = gap();
    assert_eq!(&s.game.view(Seat::Hinterhand), position.view());
    let id = open_hand_value(&mut s, GameType::Grand);
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    let live = s.live_abstich().unwrap().hand_value.unwrap();
    let PracticeFeedback::Structure {
        structure: Some(catalogue),
        ..
    } = position.feedback()
    else {
        panic!("a hand-structure case")
    };
    assert_eq!(
        (live.game, live.mit, live.spitzen),
        (
            catalogue.game,
            catalogue.spitzen.mit,
            catalogue.spitzen.count
        )
    );
    assert_eq!((live.mit, live.spitzen, live.value), (false, 1, 48));
}

#[test]
fn live_hand_value_wrong_help_skip_return_stale_and_privacy() {
    let grand = GameType::Grand;
    for wrong in [given(true, 1, 48), given(false, 3, 48), given(false, 1, 96)] {
        let mut s = gap();
        let id = open_hand_value(&mut s, grand);
        assert_eq!(answer(&mut s, id, wrong), R::Incorrect);
    }
    let mut s = gap();
    let legal = s.view().legal_actions;
    let id = open_hand_value(&mut s, grand);
    assert_eq!(
        s.execute(Command::Act(legal[0])),
        Err(crate::AppError::QuestionPending)
    );
    for bad in [
        given(false, 0, 24),
        given(false, 12, 24),
        A::Count(1),
        A::Possible,
    ] {
        assert!(s.execute(Command::LiveAbstich(id, L::Answer(bad))).is_err());
    }
    // Return keeps the unanswered presentation; help is sticky.
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(open_hand_value(&mut s, grand), id);
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    assert!(s.live_abstich().unwrap().hand_value.is_some());
    assert_eq!(answer(&mut s, id, given(false, 1, 48)), R::Correct);
    assert!(s.live_abstich().unwrap().assisted);
    // Another game is its own opportunity; skip reveals nothing.
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveHandValue(boundary, HAND_GAMES[0]))
        .unwrap();
    let other = s.live_abstich().unwrap().id.unwrap();
    s.execute(Command::LiveAbstich(other, L::Skip)).unwrap();
    let skipped = s.live_abstich().unwrap();
    assert_eq!(skipped.response, Some(R::Skipped));
    assert!(skipped.hand_value.is_none());
    // Null has no Spitzen, a card names nothing, a wrong boundary is stale.
    for command in [
        Command::SelectLiveHandValue(boundary, GameType::Null),
        Command::SelectLiveHandValue((boundary.0, boundary.1, boundary.2 + 1), grand),
        Command::SelectLiveAbstich(boundary, c("SJ")),
    ] {
        assert_eq!(s.execute(command), Err(crate::AppError::StaleLiveAbstich));
    }
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(legal[0])).unwrap();
    assert!(
        s.execute(Command::LiveAbstich(id, L::Help)).is_err(),
        "an advanced decision invalidates old commands"
    );
    // Other hands and the Skat never change the question or its answer.
    let swapped = gap_deal(
        "ST CK CQ C9 C8 C7 SQ S9 S8 D7",
        "CJ HT HK HQ H9 H8 H7 DT DK S7",
        "D8 DQ",
    );
    let observe = |mut s: Session| {
        open_hand_value(&mut s, grand);
        s.live_abstich_observations()[0].clone()
    };
    let (a, b) = (observe(gap()), observe(swapped));
    assert_eq!(a.provenance, b.provenance);
    assert_eq!(a.evidence, b.evidence);
}

#[test]
fn live_hand_value_is_offered_only_at_an_own_reizen_decision() {
    // The default question at Reizen stays unsupported.
    let mut s = gap();
    s.execute(Command::StartLiveAbstich).unwrap();
    assert!(s.live_abstich().unwrap().unsupported);
    s.execute(Command::CloseLiveAbstich).unwrap();
    // In card play the Reizen entry opens the default question.
    let mut play = fixture(1, false);
    play.execute(Command::StartLiveHandValue).unwrap();
    let v = play.live_abstich().unwrap();
    assert_eq!(v.kind, crate::LiveKind::Abstich);
    assert!(
        play.execute(Command::SelectLiveHandValue(v.boundary, GameType::Grand))
            .is_err()
    );
    // An open display scores nothing.
    let mut open = gap();
    open.config.display = crate::TableDisplay::Open;
    open.execute(Command::StartLiveHandValue).unwrap();
    let v = open.live_abstich().unwrap();
    assert!(v.unsupported);
    assert!(
        open.execute(Command::SelectLiveHandValue(v.boundary, GameType::Grand))
            .is_err()
    );
}

#[test]
fn live_hand_value_history_has_its_own_counts_and_migrates_losslessly() {
    let mut h = LearningHistory::new();
    let attempt = h.begin_attempt(AttemptKind::Series).unwrap();
    let mut s = gap();
    let id = open_hand_value(&mut s, GameType::Grand);
    answer(&mut s, id, given(false, 1, 48));
    persist(&mut h, attempt, &s);
    let loaded = reload(&h);
    assert_eq!(loaded, h);
    assert_eq!(loaded.summary().live_hand_value[0].correct, 1);
    assert_eq!(loaded.live_abstich_summary()[0].1.presented, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // An older file cannot contain the kind; older files still load.
    for older in [6, 27, 28] {
        let mut old = value.clone();
        old["format"] = serde_json::json!(older);
        assert!(load(&old).is_err());
    }
    let mut earlier = LearningHistory::new();
    let attempt = earlier.begin_attempt(AttemptKind::Series).unwrap();
    let mut play = fixture(1, false);
    select(&mut play, "CA");
    persist(&mut earlier, attempt, &play);
    let mut old = serde_json::to_value(&earlier).unwrap();
    old["format"] = serde_json::json!(28);
    assert_eq!(load(&old).unwrap(), earlier);
    // Tampered identities are refused.
    for (key, bad) in [
        ("kind", serde_json::json!("Abstich")),
        ("asked", serde_json::json!("Null")),
        ("asked", serde_json::Value::Null),
    ] {
        let mut v = value.clone();
        v["live_abstich"][0]["observation"]["id"][key] = bad;
        assert!(load(&v).is_err(), "{key}");
    }
}

// --- At the own Drücken decision: a hypothetical discard (#677) -------------

use skat_analysis::preplay::discard_effect;

/// The declarer Vorhand after picking up the Skat C8 C7; `swapped` exchanges
/// two cards between the defenders.
fn druecken(swapped: bool) -> Session {
    let (middle, rear) = if swapped {
        (
            "ST DJ CQ C9 HK HQ H9 DK DQ D7",
            "HJ SQ S9 S8 S7 H8 H7 DT D9 D8",
        )
    } else {
        (
            "HJ DJ CQ C9 HK HQ H9 DK DQ D7",
            "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        )
    };
    at_position(
        deal("CJ SJ CA CT CK SA SK HA HT DA", middle, rear, "C8 C7"),
        vec![Action::TakeSkat],
        vec![],
    )
}

fn select_discard(s: &mut Session, game: GameType, discard: &str) -> LiveAbstichId {
    let boundary = s.live_abstich().unwrap().boundary;
    s.execute(Command::SelectLiveDiscard(boundary, game, cards(discard)))
        .unwrap();
    s.live_abstich().unwrap().id.unwrap()
}

fn open_discard(s: &mut Session, game: GameType, discard: &str) -> LiveAbstichId {
    s.execute(Command::StartLiveDiscard).unwrap();
    select_discard(s, game, discard)
}

fn discarded(augen: u8, open_suits: u8) -> A {
    A::Discard { augen, open_suits }
}

#[test]
fn live_discard_scores_the_shared_effect_for_every_game_and_discard() {
    // Hand-written (discard, game, Augen, side suits without a non-Bube card)
    // for the twelve cards CJ SJ CA CT CK C8 C7 SA SK HA HT DA.
    for (discard, game, augen, open) in [
        // A Bube-only discard fills or opens no side suit.
        ("CJ SJ", GameType::Grand, 4, 0),
        ("CJ SJ", GameType::Farbe(Suit::Herz), 4, 0),
        // Grand has four side suits, Kreuz is one of them.
        ("HA HT", GameType::Grand, 21, 1),
        // The Trumpf suit is no side suit.
        ("HA HT", GameType::Farbe(Suit::Herz), 21, 0),
        ("DA SJ", GameType::Farbe(Suit::Kreuz), 13, 1),
        ("SA SK", GameType::Farbe(Suit::Karo), 15, 1),
        ("C8 C7", GameType::Grand, 0, 0),
    ] {
        let mut s = druecken(false);
        let before = s.view();
        s.execute(Command::StartLiveDiscard).unwrap();
        let opened = s.live_abstich().unwrap();
        assert_eq!(opened.kind, crate::LiveKind::Discard);
        assert!(opened.id.is_none() && !opened.unsupported && opened.candidates.is_empty());
        let id = select_discard(&mut s, game, discard);
        assert_eq!((id.asked, id.discard), (Some(game), Some(cards(discard))));
        let pending = s.live_abstich().unwrap();
        assert!(pending.discard.is_none() && pending.response.is_none());
        assert_eq!(answer(&mut s, id, discarded(augen, open)), R::Correct);
        let found = s.live_abstich().unwrap().discard.unwrap();
        assert_eq!((found.augen, found.open_suits.len()), (augen, open.into()));
        // Nothing was discarded and no contract chosen.
        s.execute(Command::CloseLiveAbstich).unwrap();
        assert_eq!(s.view(), before);
    }
    // Every legal discard and game agrees with the shared function.
    let mut s = druecken(false);
    let view = s.game.view(Seat::Vorhand);
    assert_eq!(view.legal_actions.len(), 66);
    s.execute(Command::StartLiveDiscard).unwrap();
    for &action in &view.legal_actions {
        let Action::Discard(two) = action else {
            panic!("only discards at Drücken")
        };
        for game in HAND_GAMES {
            let boundary = s.live_abstich().unwrap().boundary;
            s.execute(Command::SelectLiveDiscard(boundary, game, two))
                .unwrap();
            let id = s.live_abstich().unwrap().id.unwrap();
            let effect = discard_effect(&view, game, two).unwrap();
            let open = effect.open_suits.len() as u8;
            assert_eq!(
                answer(&mut s, id, discarded(effect.augen, open)),
                R::Correct
            );
            assert_eq!(s.live_abstich().unwrap().discard, Some(effect));
        }
    }
    // Every one stayed legal: the real discard is still the learner's.
    s.execute(Command::CloseLiveAbstich).unwrap();
    assert_eq!(s.view().legal_actions, view.legal_actions);
}

#[test]
fn live_discard_wrong_help_skip_return_stale_and_privacy() {
    let grand = GameType::Grand;
    for wrong in [discarded(0, 1), discarded(21, 0), discarded(20, 2)] {
        let mut s = druecken(false);
        let id = open_discard(&mut s, grand, "HA HT");
        assert_eq!(answer(&mut s, id, wrong), R::Incorrect);
    }
    let mut s = druecken(false);
    let legal = s.view().legal_actions;
    let id = open_discard(&mut s, grand, "HA HT");
    assert_eq!(
        s.execute(Command::Act(legal[0])),
        Err(crate::AppError::QuestionPending)
    );
    for bad in [discarded(23, 0), discarded(0, 5), A::Count(1), A::Possible] {
        assert!(s.execute(Command::LiveAbstich(id, L::Answer(bad))).is_err());
    }
    // Return keeps the unanswered presentation; help is sticky.
    s.execute(Command::LiveAbstich(id, L::Close)).unwrap();
    assert!(s.live_abstich().is_none());
    assert_eq!(open_discard(&mut s, grand, "HA HT"), id);
    s.execute(Command::LiveAbstich(id, L::Help)).unwrap();
    assert!(s.live_abstich().unwrap().discard.is_some());
    assert_eq!(answer(&mut s, id, discarded(21, 1)), R::Correct);
    assert!(s.live_abstich().unwrap().assisted);
    // Another game or discard is its own opportunity; skip reveals nothing.
    let other = select_discard(&mut s, GameType::Farbe(Suit::Pik), "HA HT");
    assert_ne!(other, id);
    s.execute(Command::LiveAbstich(other, L::Skip)).unwrap();
    let skipped = s.live_abstich().unwrap();
    assert_eq!(skipped.response, Some(R::Skipped));
    assert!(skipped.discard.is_none());
    // Null, one or three cards, a foreign card, a wrong boundary and the
    // other entries' selections are stale.
    let boundary = skipped.boundary;
    for command in [
        Command::SelectLiveDiscard(boundary, GameType::Null, cards("HA HT")),
        Command::SelectLiveDiscard(boundary, grand, cards("HA")),
        Command::SelectLiveDiscard(boundary, grand, cards("HA HT DA")),
        Command::SelectLiveDiscard(boundary, grand, cards("HA HJ")),
        Command::SelectLiveDiscard(
            (boundary.0, boundary.1, boundary.2 + 1),
            grand,
            cards("HA HT"),
        ),
        Command::SelectLiveAbstich(boundary, c("HA")),
        Command::SelectLiveHandValue(boundary, grand),
    ] {
        assert_eq!(s.execute(command), Err(crate::AppError::StaleLiveAbstich));
    }
    s.execute(Command::CloseLiveAbstich).unwrap();
    s.execute(Command::Act(Action::Discard(cards("C8 C7"))))
        .unwrap();
    assert!(
        s.execute(Command::LiveAbstich(id, L::Help)).is_err(),
        "an advanced decision invalidates old commands"
    );
    assert!(s.live_compare().is_none());
    // The defenders' hands never change the question or its answer.
    let observe = |mut s: Session| {
        open_discard(&mut s, grand, "HA HT");
        s.live_abstich_observations()[0].clone()
    };
    let (a, b) = (observe(druecken(false)), observe(druecken(true)));
    assert_eq!(a.provenance, b.provenance);
    assert_eq!(a.evidence, b.evidence);
}

#[test]
fn live_discard_is_offered_only_at_an_own_druecken_decision() {
    // The default question at Drücken stays unsupported.
    let mut s = druecken(false);
    s.execute(Command::StartLiveAbstich).unwrap();
    assert!(s.live_abstich().unwrap().unsupported);
    s.execute(Command::CloseLiveAbstich).unwrap();
    // Reizen and card play open their default question instead.
    for mut other in [gap(), fixture(1, false)] {
        other.execute(Command::StartLiveDiscard).unwrap();
        let v = other.live_abstich().unwrap();
        assert_eq!(v.kind, crate::LiveKind::Abstich);
        assert!(
            other
                .execute(Command::SelectLiveDiscard(
                    v.boundary,
                    GameType::Grand,
                    cards("HA HT")
                ))
                .is_err()
        );
    }
    // An open display scores nothing.
    let mut open = druecken(false);
    open.config.display = crate::TableDisplay::Open;
    open.execute(Command::StartLiveDiscard).unwrap();
    let v = open.live_abstich().unwrap();
    assert!(v.unsupported);
    assert!(
        open.execute(Command::SelectLiveDiscard(
            v.boundary,
            GameType::Grand,
            cards("HA HT")
        ))
        .is_err()
    );
}

#[test]
fn live_discard_history_has_its_own_counts_and_migrates_losslessly() {
    let mut h = LearningHistory::new();
    let attempt = h.begin_attempt(AttemptKind::Series).unwrap();
    let mut s = druecken(false);
    let id = open_discard(&mut s, GameType::Grand, "HA HT");
    answer(&mut s, id, discarded(21, 1));
    persist(&mut h, attempt, &s);
    let loaded = reload(&h);
    assert_eq!(loaded, h);
    assert_eq!(loaded.summary().live_discard[0].correct, 1);
    assert_eq!(loaded.summary().live_hand_value[0].presented, 0);
    let value = serde_json::to_value(&h).unwrap();
    assert_eq!(value["format"], crate::LEARNING_FORMAT);
    let load = |v: &serde_json::Value| {
        LearningHistory::read_local(serde_json::to_vec(v).unwrap().as_slice())
    };
    // A format-30 file with a Reizen question migrates unchanged.
    let mut earlier = LearningHistory::new();
    let attempt = earlier.begin_attempt(AttemptKind::Series).unwrap();
    let mut bidding = gap();
    open_hand_value(&mut bidding, GameType::Grand);
    persist(&mut earlier, attempt, &bidding);
    let mut old = serde_json::to_value(&earlier).unwrap();
    old["format"] = serde_json::json!(30);
    assert_eq!(load(&old).unwrap(), earlier);
    // Tampered identities are refused.
    for (key, bad) in [
        ("kind", serde_json::json!("HandValue")),
        ("asked", serde_json::json!("Null")),
        ("asked", serde_json::Value::Null),
        ("discard", serde_json::Value::Null),
        ("discard", serde_json::to_value(cards("HA")).unwrap()),
        ("discard", serde_json::to_value(cards("HA HJ")).unwrap()),
    ] {
        let mut v = value.clone();
        v["live_abstich"][0]["observation"]["id"][key] = bad;
        assert!(load(&v).is_err(), "{key}");
    }
}
