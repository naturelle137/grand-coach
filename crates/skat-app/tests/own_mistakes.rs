// SPDX-License-Identifier: EUPL-1.2

//! "Meine Fehler" (#743): stored weak card moments, the drill over them, its
//! stored responses, persistence and bounds.

use skat_app::*;

fn views() -> Vec<PlayerView> {
    [
        TrainingFixture::TrumpfDeclarerFarbspiel,
        TrainingFixture::TrumpfDefenderGrand,
        TrainingFixture::VoidsDeclarerGrand,
    ]
    .into_iter()
    .map(|f| f.view().unwrap())
    .collect()
}

/// A weak moment of `view`: the first legal card was played, the last one is
/// the better card.
fn moment(view: &PlayerView) -> StoredMistake {
    let cards: Vec<Card> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect();
    assert!(cards.len() > 1, "fixture needs a choice");
    StoredMistake::new(
        view,
        cards[0],
        *cards.last().unwrap(),
        Some(skat_analysis_reason()),
    )
    .expect("consistent moment")
}

fn skat_analysis_reason() -> skat_analysis::debrief::Reason {
    skat_analysis::debrief::Reason::SaveTrump
}

fn reload(h: &LearningHistory) -> LearningHistory {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("gc-mistakes-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("learning.json");
    h.save_local(&path).unwrap();
    let r = LearningHistory::open_local(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    r
}

fn three() -> (LearningHistory, Vec<StoredMistake>) {
    let mut h = LearningHistory::new();
    let moments: Vec<_> = views().iter().map(moment).collect();
    for m in &moments {
        assert_eq!(h.record_mistake(m), Ok(true));
    }
    (h, moments)
}

#[test]
fn three_stored_moments_give_three_positions_reproducing_the_views() {
    let (mut h, moments) = three();
    assert_eq!(MistakeSession::available(&h), 3);
    let mut session = MistakeSession::start(&mut h).unwrap();
    for (i, m) in moments.iter().enumerate() {
        let v = session.view();
        assert_eq!((v.number, v.count), (i + 1, 3));
        assert_eq!(v.position, m.view, "exact permitted view of the moment");
        assert_eq!(v.legal, m.legal_cards());
        assert_eq!(v.feedback, None, "no hint before the answer");
        session.answer(&mut h, m.better).unwrap();
        session.next(&mut h).unwrap();
    }
    // Cycles back to the first position.
    assert_eq!(session.view().number, 1);
}

#[test]
fn an_empty_history_has_no_drill() {
    let mut h = LearningHistory::new();
    assert_eq!(MistakeSession::available(&h), 0);
    assert!(matches!(
        MistakeSession::start(&mut h),
        Err(LearningError::NoOwnMistakes)
    ));
    assert!(h.is_empty(), "nothing recorded for a refused start");
    assert!(h.attempts().is_empty());
}

#[test]
fn answer_is_compared_explained_and_stored() {
    let (mut h, moments) = three();
    let m = &moments[0];
    let mut s = MistakeSession::start(&mut h).unwrap();
    // A card outside the position is refused and changes nothing.
    let outside = Card::new(Suit::Kreuz, Rank::Sieben);
    if !m.legal_cards().contains(&outside) {
        assert_eq!(s.answer(&mut h, outside), Err(MistakeError::IllegalCard));
    }
    assert_eq!(s.next(&mut h), Err(MistakeError::NotSettled));
    s.answer(&mut h, m.chosen).unwrap();
    let f = s.view().feedback.expect("settled");
    assert_eq!(
        (f.chosen, f.better, f.reason),
        (m.chosen, m.better, m.reason)
    );
    assert_eq!((f.given, f.correct), (Some(m.chosen), false));
    assert_eq!(s.answer(&mut h, m.better), Err(MistakeError::Settled));
    s.next(&mut h).unwrap();
    s.answer(&mut h, moments[1].better).unwrap();
    assert!(s.view().feedback.unwrap().correct);
    s.next(&mut h).unwrap();
    s.skip(&mut h).unwrap();
    assert_eq!(s.view().feedback.unwrap().given, None);

    let actions: Vec<_> = h.mistake_entries().iter().map(|e| e.action).collect();
    assert_eq!(actions.len(), 6);
    assert_eq!(actions[0], MistakeAction::Presented);
    assert_eq!(
        actions[1],
        MistakeAction::Answer {
            given: m.chosen,
            better: m.better,
            correct: false
        }
    );
    assert_eq!(actions[5], MistakeAction::Skipped);
    // One training attempt per presentation, and the file reloads unchanged.
    assert!(
        h.attempts()
            .iter()
            .all(|a| matches!(a.kind, AttemptKind::Training { .. }))
    );
    assert_eq!(h.attempts().len(), 3);
    assert_eq!(reload(&h), h);
}

#[test]
fn recording_a_moment_again_changes_nothing_and_bounds_hold() {
    let (mut h, moments) = three();
    assert_eq!(h.record_mistake(&moments[1]), Ok(false));
    assert_eq!(h.mistakes().len(), 3);
    // A moment whose cards are not both legal is refused.
    let mut bad = moments[0].clone();
    bad.better = bad.chosen;
    assert_eq!(
        h.record_mistake(&bad),
        Err(LearningError::InvalidProvenance)
    );
    // Tampered views never load.
    let mut forged = moments[0].clone();
    forged.view.hand = CardSet::EMPTY;
    assert_eq!(
        h.record_mistake(&forged),
        Err(LearningError::InvalidProvenance)
    );
    // Reset forgets stored moments with everything else.
    h.reset();
    assert!(h.mistakes().is_empty() && h.mistake_entries().is_empty());
}

#[test]
fn older_formats_read_unchanged_and_hold_no_moments() {
    let h = LearningHistory::new();
    let mut json: serde_json::Value = serde_json::to_value(&h).unwrap();
    assert_eq!(json["format"], LEARNING_FORMAT);
    assert!(
        json.get("mistakes").is_none(),
        "empty lists are not written"
    );
    json["format"] = 32.into();
    let ok: LearningHistory = serde_json::from_value(json.clone()).unwrap();
    assert!(ok.mistakes().is_empty());
    // A format-32 file holding moments is invalid provenance.
    let (full, _) = three();
    let mut stored = serde_json::to_value(&full).unwrap();
    stored["format"] = 32.into();
    let dir = std::env::temp_dir().join(format!("gc-mistakes-old-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("learning.json");
    std::fs::write(&path, stored.to_string()).unwrap();
    assert!(LearningHistory::open_local(&path).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The history file the Godot interaction test loads (`GC_WRITE_FIXTURE=1`
/// rewrites it); keeping it equal to the generated one stops it drifting.
#[test]
fn godot_fixture_history_matches_the_generated_one() {
    let (h, _) = three();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../godot/tests/fixtures/own-mistakes-history.json");
    if std::env::var_os("GC_WRITE_FIXTURE").is_some() {
        h.save_local(&path).unwrap();
    }
    let loaded = LearningHistory::open_local(&path).expect("fixture loads");
    assert_eq!(loaded, h);
    assert_eq!(MistakeSession::available(&loaded), 3);
}

#[test]
fn the_drill_narrows_to_a_series_pattern_and_falls_back_to_all_moments() {
    let (mut h, moments) = three();
    let role_of = |m: &StoredMistake| {
        if m.view.declarer == Some(m.view.seat) {
            MomentRole::Declarer
        } else {
            MomentRole::Defender
        }
    };
    let declarer = moments
        .iter()
        .find(|m| role_of(m) == MomentRole::Declarer)
        .expect("a declarer moment");
    let filter = MistakeFilter {
        detector: "save-trump".to_owned(),
        role: Some(role_of(declarer)),
    };
    let expected = moments.iter().filter(|m| filter.matches(m)).count();
    assert!(expected >= 1 && expected < moments.len());
    assert_eq!(MistakeSession::available_for(&h, &filter), expected);
    let session = MistakeSession::start_for(&mut h, Some(&filter)).unwrap();
    assert_eq!(session.view().count, expected);
    // Another detector matches no stored moment: all own moments are drilled.
    let none = MistakeFilter {
        detector: "bidding-gap".to_owned(),
        role: None,
    };
    assert_eq!(MistakeSession::available_for(&h, &none), 0);
    let all = MistakeSession::start_for(&mut h, Some(&none)).unwrap();
    assert_eq!(all.view().count, moments.len());
}
