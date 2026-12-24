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

// ---------------------------------------------------------------------------
// Pre-play themes (#797)
// ---------------------------------------------------------------------------

/// A different valid answer than the moment's better one.
fn other_answer(m: &PreMoment) -> PreAnswer {
    match m.better {
        PreAnswer::Limit(0) => PreAnswer::Limit(18),
        PreAnswer::Limit(_) => PreAnswer::Limit(0),
        PreAnswer::Hand(h) => PreAnswer::Hand(!h),
        PreAnswer::Kontra(k) => PreAnswer::Kontra(!k),
        // Null is one side of the choice, so the own game counts for "Null".
        PreAnswer::Game(g) => PreAnswer::Game(if g != GameType::Null {
            GameType::Null
        } else {
            GameType::Grand
        }),
        PreAnswer::Discard(best) => {
            let rest: Vec<Card> = m.view.hand.iter().collect();
            let pair = rest
                .iter()
                .flat_map(|a| rest.iter().map(move |b| (*a, *b)))
                .map(|(a, b)| CardSet::single(a) | CardSet::single(b))
                .find(|p| p.len() == 2 && *p != best && !m.close.contains(&PreAnswer::Discard(*p)))
                .unwrap();
            PreAnswer::Discard(pair)
        }
    }
}

fn first_entry(theme: PreTheme) -> PreMoment {
    pre_theme_table()
        .iter()
        .find(|e| e.theme == theme)
        .unwrap_or_else(|| panic!("{theme:?} has table entries"))
        .open()
        .expect("entry replays")
}

#[test]
fn every_pre_play_theme_has_five_to_eight_generated_positions() {
    for theme in PreTheme::ALL {
        for seed in [1, 2, 3] {
            let mut history = LearningHistory::new();
            let mut session = PreSession::start(&mut history, theme, seed)
                .unwrap_or_else(|e| panic!("{theme:?} seed {seed}: {e:?}"));
            let count = session.view().count;
            assert!(
                (5..=8).contains(&count),
                "{theme:?} seed {seed}: {count} positions"
            );
            let mut ids = std::collections::HashSet::new();
            for number in 1..=count {
                let view = session.view();
                assert_eq!((view.number, view.theme), (number, theme));
                assert!(!view.own);
                assert_eq!(view.feedback, None, "no hint before the answer");
                assert!(ids.insert(serde_json::to_string(&view.position).unwrap()));
                let answer = if theme == PreTheme::Discard {
                    let pair: Vec<Card> = view.position.hand.iter().take(2).collect();
                    PreAnswer::Discard(CardSet::single(pair[0]) | CardSet::single(pair[1]))
                } else {
                    assert!(view.options.len() >= 2, "a real choice");
                    view.options[0]
                };
                session.answer(&mut history, answer).unwrap();
                session.next(&mut history).unwrap();
            }
        }
    }
}

#[test]
fn every_pre_play_table_entry_opens_with_its_question() {
    for theme in PreTheme::ALL {
        let of_theme: Vec<_> = pre_theme_table()
            .iter()
            .filter(|e| e.theme == theme)
            .collect();
        assert!(of_theme.len() >= 8, "{theme:?}: {} entries", of_theme.len());
        for entry in of_theme {
            let moment = entry.open().expect("entry replays to a position");
            assert_eq!(moment.view.seat, entry.seat);
            assert!(
                moment
                    .deciding
                    .iter()
                    .all(|c| moment.view.hand.contains(*c))
            );
            assert!(!moment.close.contains(&moment.better));
            match (theme, moment.better) {
                (PreTheme::BidLimit, PreAnswer::Limit(l)) => assert!(bid_ladder().contains(&l)),
                (PreTheme::Kontra, PreAnswer::Kontra(_)) => {
                    assert!(moment.view.legal_actions.iter().any(|a| matches!(
                        a,
                        Action::Kontra | Action::Re | Action::KeinKontra | Action::KeinRe
                    )))
                }
                (PreTheme::Discard, PreAnswer::Discard(p)) => {
                    assert_eq!(moment.view.hand.len(), 12);
                    assert!(moment.view.legal_actions.contains(&Action::Discard(p)));
                }
                (PreTheme::HandOrSkat, PreAnswer::Hand(_)) => {
                    assert_eq!(moment.view.hand.len(), 10)
                }
                (PreTheme::Null, PreAnswer::Game(_)) => {}
                other => panic!("{other:?}"),
            }
        }
    }
}

#[test]
fn own_pre_play_moments_come_first_and_feedback_names_answer_cards_and_reason() {
    for theme in PreTheme::ALL {
        let generated = first_entry(theme);
        let chosen = other_answer(&generated);
        let mine = PreMoment::new(
            theme,
            &generated.view,
            Some(chosen),
            generated.better,
            generated.close.clone(),
            generated.deciding.clone(),
            generated.reason.clone(),
        )
        .unwrap();
        let mut history = LearningHistory::new();
        assert!(history.record_pre_moment(&mine).unwrap());
        assert!(!history.record_pre_moment(&mine).unwrap(), "idempotent");
        assert_eq!(PreSession::own_available(&history, Some(theme)), 1);
        assert_eq!(PreSession::own_available(&history, None), 1);
        let mut session = PreSession::start(&mut history, theme, 1).unwrap();
        let first = session.view();
        assert!(first.own);
        assert_eq!(first.position, mine.view);
        // The wrong answer first: feedback names the better answer, the
        // deciding cards, the reason and the learner's original answer.
        session.answer(&mut history, chosen).unwrap();
        let feedback = session.view().feedback.unwrap();
        assert!(!feedback.correct);
        assert_eq!(feedback.better, mine.better);
        assert_eq!(feedback.deciding, mine.deciding);
        assert_eq!(feedback.reason, mine.reason);
        assert_eq!(feedback.played, Some(chosen));
        assert_eq!(
            session.answer(&mut history, chosen),
            Err(PreThemeError::Settled)
        );
        session.next(&mut history).unwrap();
        assert!(!session.view().own, "generated positions follow");
    }
}

#[test]
fn a_neighbouring_bid_is_close_and_a_wrong_kind_of_answer_is_refused() {
    let m = first_entry(PreTheme::BidLimit);
    let PreAnswer::Limit(better) = m.better else {
        panic!()
    };
    let at = bid_ladder().iter().position(|&l| l == better).unwrap();
    let neighbour = bid_ladder()[if at + 1 < bid_ladder().len() {
        at + 1
    } else {
        at - 1
    }];
    let mut history = LearningHistory::new();
    history
        .record_pre_moment(
            &PreMoment::new(
                PreTheme::BidLimit,
                &m.view,
                None,
                m.better,
                vec![],
                m.deciding,
                m.reason,
            )
            .unwrap(),
        )
        .unwrap();
    let mut session = PreSession::start(&mut history, PreTheme::BidLimit, 1).unwrap();
    assert_eq!(
        session.answer(&mut history, PreAnswer::Hand(true)),
        Err(PreThemeError::IllegalAnswer)
    );
    assert_eq!(
        session.answer(&mut history, PreAnswer::Limit(17)),
        Err(PreThemeError::IllegalAnswer)
    );
    assert_eq!(session.next(&mut history), Err(PreThemeError::NotSettled));
    session
        .answer(&mut history, PreAnswer::Limit(neighbour))
        .unwrap();
    let f = session.view().feedback.unwrap();
    assert!(f.close && !f.correct);
    session.next(&mut history).unwrap();
    session.skip(&mut history).unwrap();
    assert_eq!(session.view().feedback.unwrap().given, None);
}

#[test]
fn a_discard_needs_two_cards_of_the_hand() {
    let m = first_entry(PreTheme::Discard);
    let mut history = LearningHistory::new();
    let mut session = PreSession::start(&mut history, PreTheme::Discard, 1).unwrap();
    let hand = session.view().position.hand;
    let one = CardSet::single(hand.iter().next().unwrap());
    assert_eq!(
        session.answer(&mut history, PreAnswer::Discard(one)),
        Err(PreThemeError::IllegalAnswer)
    );
    assert_eq!(
        session.answer(&mut history, PreAnswer::Discard(m.view.hand)),
        Err(PreThemeError::IllegalAnswer)
    );
}

#[test]
fn pre_play_answers_count_per_theme_persist_and_skips_are_not_answers() {
    let mut history = LearningHistory::new();
    let mut session = PreSession::start(&mut history, PreTheme::HandOrSkat, 1).unwrap();
    let recent = |h: &LearningHistory| {
        h.pre_recent()
            .into_iter()
            .find(|r| r.theme == PreTheme::HandOrSkat)
            .unwrap()
    };
    assert_eq!(
        (recent(&history).answered, recent(&history).matched),
        (0, 0)
    );
    let first = session.view();
    session.answer(&mut history, PreAnswer::Hand(true)).unwrap();
    let matched = u32::from(session.view().feedback.unwrap().correct);
    assert_eq!(
        first.options,
        vec![PreAnswer::Hand(true), PreAnswer::Hand(false)]
    );
    session.next(&mut history).unwrap();
    session.skip(&mut history).unwrap();
    let r = recent(&history);
    assert_eq!((r.answered, r.matched), (1, matched));
    assert_eq!(r.latest_first, vec![matched == 1]);
    assert!(
        history
            .pre_recent()
            .iter()
            .filter(|r| r.theme != PreTheme::HandOrSkat)
            .all(|r| r.answered == 0)
    );
    // The card-play counts are untouched by pre-play answers.
    assert!(history.theme_recent().iter().all(|r| r.answered == 0));
    let dir = std::env::temp_dir().join(format!("gc-pre-themes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("learning.json");
    let own = first_entry(PreTheme::Kontra);
    let mine = PreMoment::new(
        PreTheme::Kontra,
        &own.view,
        Some(other_answer(&own)),
        own.better,
        vec![],
        own.deciding,
        own.reason,
    )
    .unwrap();
    history.record_pre_moment(&mine).unwrap();
    history.save_local(&path).unwrap();
    let reloaded = LearningHistory::open_local(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(reloaded.pre_recent(), history.pre_recent());
    assert_eq!(reloaded.pre_moments(), history.pre_moments());
}

#[test]
fn the_own_mistake_drill_mixes_the_themes_and_a_repeat_brings_other_positions() {
    let mut history = LearningHistory::new();
    assert_eq!(
        PreSession::start_own(&mut history).err(),
        Some(PreThemeError::NoPositions)
    );
    for theme in [PreTheme::BidLimit, PreTheme::Kontra] {
        let g = first_entry(theme);
        let mine = PreMoment::new(
            theme,
            &g.view,
            Some(other_answer(&g)),
            g.better,
            vec![],
            g.deciding,
            g.reason,
        )
        .unwrap();
        history.record_pre_moment(&mine).unwrap();
    }
    let session = PreSession::start_own(&mut history).unwrap();
    let view = session.view();
    assert!(view.own);
    assert_eq!((view.theme, view.count), (PreTheme::Kontra, 2));
    let seed = PreSession::next_seed(&history, PreTheme::Discard);
    let a = PreSession::start(&mut LearningHistory::new(), PreTheme::Discard, seed).unwrap();
    let b = PreSession::start(&mut LearningHistory::new(), PreTheme::Discard, seed).unwrap();
    assert_eq!(a.view().position, b.view().position);
    let mut h = LearningHistory::new();
    let first = PreSession::start(&mut h, PreTheme::Discard, 1).unwrap();
    assert!(PreSession::next_seed(&h, PreTheme::Discard) > 1);
    drop(first);
}

#[test]
fn a_moment_that_does_not_fit_its_question_is_refused() {
    let g = first_entry(PreTheme::HandOrSkat);
    assert!(
        PreMoment::new(
            PreTheme::HandOrSkat,
            &g.view,
            None,
            PreAnswer::Limit(18),
            vec![],
            vec![],
            g.reason.clone()
        )
        .is_none()
    );
    // A bid-limit moment needs a bidding view.
    assert!(
        PreMoment::new(
            PreTheme::BidLimit,
            &g.view,
            None,
            PreAnswer::Limit(18),
            vec![],
            vec![],
            g.reason
        )
        .is_none()
    );
}

/// The shipped table is the shared analysis' output: re-derive one entry per
/// theme from its deal.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn pre_play_table_entries_are_rederived_by_the_shared_analysis() {
    for theme in PreTheme::ALL {
        let entry = pre_theme_table().iter().find(|e| e.theme == theme).unwrap();
        let again = scan_pre_deal(entry.deal, &[theme]);
        assert_eq!(rederive(entry).map(|m| m.better), Some(entry.better));
        assert!(
            again.contains(entry),
            "{theme:?} deal {} no longer yields its entry",
            entry.deal
        );
        assert_eq!(rederive(entry).map(|m| m.better), Some(entry.better));
    }
}

/// Every position of the drill of `theme` for `seed`, with the coach's answer.
fn drill(theme: PreTheme, seed: u64) -> Vec<(PreView, PreFeedback)> {
    let mut history = LearningHistory::new();
    let mut session = PreSession::start(&mut history, theme, seed).unwrap();
    (0..session.view().count)
        .map(|_| {
            let view = session.view();
            session.skip(&mut history).unwrap();
            let feedback = session.view().feedback.unwrap();
            session.next(&mut history).unwrap();
            (view, feedback)
        })
        .collect()
}

#[test]
fn bid_limits_above_sixty_are_offered_and_asked() {
    let limits: Vec<u16> = pre_theme_table()
        .iter()
        .filter_map(|e| match e.better {
            PreAnswer::Limit(l) => Some(l),
            _ => None,
        })
        .collect();
    assert!(limits.iter().any(|&l| l > 60), "{limits:?}");
    let options = first_entry(PreTheme::BidLimit).options();
    for value in skat_core::reizwerte() {
        assert!(options.contains(&PreAnswer::Limit(value)), "{value}");
    }
}

/// The drill's bid limit is the one the pre-play advice names.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_high_bid_limit_equals_the_pre_play_advice() {
    let entry = pre_theme_table()
        .iter()
        .find(|e| matches!(e.better, PreAnswer::Limit(l) if l > 60))
        .unwrap();
    let view = entry.view().unwrap();
    let budget = skat_analysis::Budget {
        samples: 32,
        nodes_per_task: 20_000_000,
    };
    let plan = skat_analysis::hand_plan::evaluate(&view, budget, entry.deal, None).unwrap();
    let advice = skat_coach::bidding::advise(&plan).unwrap();
    assert_eq!(entry.better, PreAnswer::Limit(advice.limit));
}

#[test]
fn in_every_kontra_drill_neither_role_nor_theme_tells_the_answer() {
    for seed in 1..=20 {
        let mut classes = std::collections::HashSet::new();
        for (view, feedback) in drill(PreTheme::Kontra, seed) {
            let declarer = view.position.declarer == Some(view.position.seat);
            let PreAnswer::Kontra(say) = feedback.better else {
                panic!("{feedback:?}")
            };
            classes.insert((declarer, say));
        }
        assert_eq!(classes.len(), 4, "seed {seed}: {classes:?}");
    }
}

#[test]
fn every_null_drill_position_is_a_choice_involving_null() {
    for seed in 1..=20 {
        let positions = drill(PreTheme::Null, seed);
        let mut nulls = 0;
        for (view, feedback) in &positions {
            let PreReason::Game { game, other, .. } = feedback.reason.clone() else {
                panic!("{feedback:?}")
            };
            let (other, percent) = other.expect("the other side of the choice");
            if game == GameType::Null {
                nulls += 1;
                assert_ne!(other, GameType::Null);
            } else {
                assert_eq!(other, GameType::Null, "seed {seed}");
                let low = view
                    .position
                    .hand
                    .iter()
                    .filter(|c| matches!(c.rank(), Rank::Sieben | Rank::Acht | Rank::Neun))
                    .count();
                assert!(
                    percent >= NULL_CANDIDATE_PERCENT || low >= NULL_LOOK_LOW_CARDS,
                    "seed {seed}: {percent} %, {low} low cards"
                );
            }
        }
        assert!(
            nulls >= 2 && positions.len() - nulls >= 2,
            "seed {seed}: {nulls} Null answers of {}",
            positions.len()
        );
    }
}

/// An own declaration gap without Null stays in "Meine Fehler" but is no
/// position of the Null drill.
#[test]
fn an_own_game_without_null_is_not_asked_in_the_null_drill() {
    let base = pre_theme_table()
        .iter()
        .filter(|e| e.theme == PreTheme::Null)
        .map(|e| e.open().unwrap())
        .find(|m| m.better != PreAnswer::Game(GameType::Null))
        .unwrap();
    let chosen = [GameType::Grand, GameType::Farbe(Suit::Karo)]
        .into_iter()
        .map(PreAnswer::Game)
        .find(|a| *a != base.better)
        .unwrap();
    let mine = PreMoment::new(
        PreTheme::Null,
        &base.view,
        Some(chosen),
        base.better,
        Vec::new(),
        base.deciding,
        base.reason,
    )
    .unwrap();
    let mut history = LearningHistory::new();
    history.record_pre_moment(&mine).unwrap();
    assert_eq!(PreSession::own_available(&history, Some(PreTheme::Null)), 0);
    assert_eq!(PreSession::own_available(&history, None), 1);
}
