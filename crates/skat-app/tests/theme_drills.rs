// SPDX-License-Identifier: EUPL-1.2

//! Card-play theme drills (#776): five themes, 5-8 positions each, own
//! moments first, generated positions from the shipped table, feedback with
//! the better card, deciding cards and one reason, and the learning counts.

use skat_analysis::debrief::Reason;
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

fn cards(view: &PlayerView) -> Vec<Card> {
    view.legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect()
}

/// A stored own moment of `view` with `reason`: the first legal card was
/// played, the last one is better.
fn own(view: &PlayerView, reason: Reason) -> StoredMistake {
    let legal = cards(view);
    StoredMistake::new(view, legal[0], *legal.last().unwrap(), Some(reason)).unwrap()
}

#[test]
fn every_theme_has_at_least_five_generated_positions_without_own_moments() {
    for theme in CardTheme::ALL {
        for seed in [1, 2, 3] {
            let mut history = LearningHistory::new();
            let mut session = ThemeSession::start(&mut history, theme, seed)
                .unwrap_or_else(|e| panic!("{theme:?} seed {seed}: {e:?}"));
            let count = session.view().count;
            assert!(
                (5..=8).contains(&count),
                "{theme:?} seed {seed}: {count} positions"
            );
            let mut ids = std::collections::HashSet::new();
            for number in 1..=count {
                let view = session.view();
                assert_eq!(view.number, number);
                assert!(!view.own, "no own moment exists");
                assert!(view.legal.len() >= 2, "a real choice");
                assert_eq!(view.feedback, None, "no hint before the answer");
                assert!(ids.insert(serde_json::to_string(&view.position).unwrap()));
                session.answer(&mut history, view.legal[0]).unwrap();
                session.next(&mut history).unwrap();
            }
        }
    }
}

#[test]
fn every_table_entry_opens_and_carries_its_theme() {
    let table = theme_table();
    for theme in CardTheme::ALL {
        let of_theme: Vec<_> = table.iter().filter(|e| e.theme == theme).collect();
        assert!(of_theme.len() >= 5, "{theme:?}: {} entries", of_theme.len());
        for entry in of_theme {
            assert_eq!(CardTheme::of_reason(&entry.reason), Some(theme));
            let moment = entry.open().expect("entry replays to a legal position");
            assert_ne!(entry.weaker, entry.better);
            assert!(moment.legal_cards().contains(&entry.better));
            assert!(moment.legal_cards().contains(&entry.weaker));
            assert!(
                !entry.close.contains(&entry.weaker) && !entry.close.contains(&entry.better),
                "a close card is neither the better nor the weaker card"
            );
        }
    }
}

#[test]
fn own_moments_of_the_theme_come_first_and_other_themes_are_ignored() {
    let mut history = LearningHistory::new();
    let views = views();
    let mine = own(&views[0], Reason::FeedPartner);
    let other = own(&views[1], Reason::DrawTrump);
    history.record_mistake(&mine).unwrap();
    history.record_mistake(&other).unwrap();
    assert_eq!(
        ThemeSession::own_available(&history, CardTheme::Schmieren),
        1
    );
    let mut session = ThemeSession::start(&mut history, CardTheme::Schmieren, 1).unwrap();
    let first = session.view();
    assert!(first.own);
    assert_eq!(first.position, mine.view);
    assert!(first.count >= 5);
    // Answering the stored better card matches; the original card is shown.
    session.answer(&mut history, mine.better).unwrap();
    let feedback = session.view().feedback.unwrap();
    assert!(feedback.correct && !feedback.close);
    assert_eq!(feedback.better, mine.better);
    assert_eq!(feedback.played, Some(mine.chosen));
    assert_eq!(feedback.deciding[0], mine.better);
    assert_eq!(feedback.reason, Reason::FeedPartner);
    session.next(&mut history).unwrap();
    assert!(!session.view().own, "generated positions follow");
}

#[test]
fn feedback_names_better_card_reason_and_hides_nothing_before_the_answer() {
    let mut history = LearningHistory::new();
    let mut session = ThemeSession::start(&mut history, CardTheme::DrawTrumpf, 4).unwrap();
    let before = serde_json::to_value(session.view()).unwrap();
    assert!(before["feedback"].is_null());
    let view = session.view();
    // Any legal card is accepted; an illegal one is refused and nothing is stored.
    let illegal = Card::new(Suit::Karo, Rank::Sieben);
    if !view.legal.contains(&illegal) {
        assert_eq!(
            session.answer(&mut history, illegal),
            Err(ThemeError::IllegalCard)
        );
    }
    let wrong = view.legal[0];
    session.answer(&mut history, wrong).unwrap();
    let feedback = session.view().feedback.unwrap();
    assert_eq!(feedback.correct, feedback.better == wrong);
    assert_eq!(feedback.given, Some(wrong));
    assert!(view.legal.contains(&feedback.better));
    assert!(feedback.deciding.contains(&feedback.better));
    assert_eq!(
        CardTheme::of_reason(&feedback.reason),
        Some(CardTheme::DrawTrumpf)
    );
    assert_eq!(
        session.answer(&mut history, wrong),
        Err(ThemeError::Settled)
    );
    // A skip reveals the answer without a given card.
    session.next(&mut history).unwrap();
    session.skip(&mut history).unwrap();
    assert_eq!(session.view().feedback.unwrap().given, None);
}

#[test]
fn the_same_history_gives_the_same_drill_and_a_repeat_brings_other_positions() {
    let mut first = LearningHistory::new();
    let seed = ThemeSession::next_seed(&first, CardTheme::CountPoints);
    let a = ThemeSession::start(&mut first, CardTheme::CountPoints, seed).unwrap();
    let mut second = LearningHistory::new();
    let b = ThemeSession::start(&mut second, CardTheme::CountPoints, seed).unwrap();
    assert_eq!(a.view().position, b.view().position);
    assert!(ThemeSession::next_seed(&first, CardTheme::CountPoints) > seed);
}

#[test]
fn recent_answers_count_matches_per_theme_and_skips_are_not_answers() {
    let mut history = LearningHistory::new();
    let mut session = ThemeSession::start(&mut history, CardTheme::Schmieren, 1).unwrap();
    let recent = |h: &LearningHistory| {
        h.theme_recent()
            .into_iter()
            .find(|r| r.theme == CardTheme::Schmieren)
            .unwrap()
    };
    assert_eq!(
        (recent(&history).answered, recent(&history).matched),
        (0, 0)
    );
    let view = session.view();
    session.answer(&mut history, view.legal[0]).unwrap();
    let matched = u32::from(session.view().feedback.unwrap().correct);
    session.next(&mut history).unwrap();
    session.skip(&mut history).unwrap();
    let r = recent(&history);
    assert_eq!((r.answered, r.matched), (1, matched));
    // Other themes stay at zero.
    assert!(
        history
            .theme_recent()
            .iter()
            .filter(|r| r.theme != CardTheme::Schmieren)
            .all(|r| r.answered == 0)
    );
}

#[test]
fn recent_answers_are_listed_latest_first() {
    let mut history = LearningHistory::new();
    let mut session = ThemeSession::start(&mut history, CardTheme::Schmieren, 1).unwrap();
    let mut given = Vec::new();
    for _ in 0..3 {
        let view = session.view();
        session.answer(&mut history, view.legal[0]).unwrap();
        given.push(session.view().feedback.unwrap().correct);
        session.next(&mut history).unwrap();
    }
    given.reverse();
    let r = history
        .theme_recent()
        .into_iter()
        .find(|r| r.theme == CardTheme::Schmieren)
        .unwrap();
    assert_eq!(r.latest_first, given);
    assert_eq!(r.matched as usize, given.iter().filter(|c| **c).count());
}

#[test]
fn theme_answers_persist_and_reload() {
    let mut history = LearningHistory::new();
    let mut session = ThemeSession::start(&mut history, CardTheme::GuardTen, 1).unwrap();
    let view = session.view();
    session.answer(&mut history, view.legal[0]).unwrap();
    let dir = std::env::temp_dir().join(format!("gc-themes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("learning.json");
    history.save_local(&path).unwrap();
    let reloaded = LearningHistory::open_local(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(reloaded.theme_recent(), history.theme_recent());
    assert_eq!(
        reloaded.theme_recent()[CardTheme::ALL
            .iter()
            .position(|t| *t == CardTheme::GuardTen)
            .unwrap()]
        .answered,
        1
    );
}

/// The shipped table is the shared analysis' output: re-derive one entry per
/// theme from its deal.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn table_entries_are_rederived_by_the_shared_analysis() {
    for theme in CardTheme::ALL {
        let entry = theme_table().iter().find(|e| e.theme == theme).unwrap();
        let again = scan_deal(entry.deal, &[theme]);
        assert!(
            again.contains(entry),
            "{theme:?} deal {} no longer yields its entry",
            entry.deal
        );
    }
}
