// SPDX-License-Identifier: EUPL-1.2

//! Card-play theme drills (#776): six themes, 5-8 positions each, own
//! moments first, generated positions from the shipped table, feedback with
//! the better card, deciding cards and one reason, and the learning counts.

use skat_analysis::debrief::Reason;
use skat_app::*;
use skat_core::{Card, CardSet, PlayerView, Rank, Seat};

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

#[test]
fn the_null_table_has_both_roles_ouvert_and_plain_and_clear_positions() {
    let rows: Vec<_> = theme_table()
        .iter()
        .filter(|e| e.theme == CardTheme::NullPlay)
        .map(|e| (e, e.open().unwrap().view))
        .collect();
    assert!(rows.len() >= 16, "{}", rows.len());
    for declarer in [true, false] {
        for ouvert in [true, false] {
            let n = rows
                .iter()
                .filter(|(_, v)| {
                    (v.declarer == Some(v.seat)) == declarer && v.contract.unwrap().ouvert == ouvert
                })
                .count();
            assert!(n >= 3, "declarer {declarer} ouvert {ouvert}: {n}");
        }
    }
    for (e, v) in &rows {
        assert_eq!(v.contract.unwrap().game, GameType::Null);
        assert!(e.close.len() <= 2, "a real answer: deal {}", e.deal);
    }
}

#[test]
fn a_null_drill_mixes_the_roles_and_ouvert_and_every_answer_has_its_sentence() {
    for seed in 1..=10 {
        let mut history = LearningHistory::new();
        let mut session = ThemeSession::start(&mut history, CardTheme::NullPlay, seed).unwrap();
        assert_eq!(session.view().count, DRILL_POSITIONS);
        let mut kinds = std::collections::BTreeMap::new();
        for _ in 0..DRILL_POSITIONS {
            let view = session.view();
            assert_eq!(view.feedback, None);
            let pos = view.position;
            assert!(view.legal.len() >= 2);
            session.skip(&mut history).unwrap();
            let f = session.view().feedback.unwrap();
            let declarer = pos.declarer == Some(pos.seat);
            *kinds
                .entry((declarer, pos.contract.unwrap().ouvert))
                .or_insert(0) += 1;
            let line = f.null.expect("a Null sentence");
            assert_eq!(
                matches!(
                    line,
                    NullLine::StayUnder { .. }
                        | NullLine::ShedHigh { .. }
                        | NullLine::KeepGuard { .. }
                        | NullLine::ThrowOff { .. }
                        | NullLine::Avoid { .. }
                ),
                declarer,
                "seed {seed}: {line:?}"
            );
            assert!(f.deciding.contains(&f.better));
            if matches!(line, NullLine::Lead { .. } | NullLine::KeepLow { .. }) {
                assert!(f.deciding.len() >= 2, "the reason names its cards: {f:?}");
            }
            session.next(&mut history).unwrap();
        }
        assert_eq!(kinds.len(), 4, "seed {seed}: {kinds:?}");
        assert_eq!(
            kinds
                .iter()
                .filter(|(k, _)| k.0)
                .map(|(_, n)| n)
                .sum::<i32>(),
            3,
            "seed {seed}: {kinds:?}"
        );
    }
}

/// The Null order, lowest first, written out apart from the rule engine.
fn null_rank(card: Card) -> usize {
    use Rank::*;
    [Sieben, Acht, Neun, Zehn, Bube, Dame, Koenig, Ass]
        .iter()
        .position(|&r| r == card.rank())
        .unwrap()
}

/// Every card under `lead` the declarer may still hold; asserts that they may
/// hold a higher one of its suit.
fn under_lead(v: &PlayerView, lead: Card, deal: u64) -> CardSet {
    let declarer = v.declarer.unwrap();
    assert!(
        (v.proven_voids()[declarer.index()] & lead.suit().cards()).is_empty(),
        "deal {deal}: the declarer has no {lead:?} suit"
    );
    let mut held = v.declarer_cards.unwrap_or_else(|| {
        let mut unseen = !v.hand;
        for t in &v.tricks {
            for c in t.cards {
                unseen -= CardSet::single(c);
            }
        }
        for c in v.current_trick.cards.iter().flatten() {
            unseen -= CardSet::single(*c);
        }
        unseen
    });
    held &= lead.suit().cards();
    assert!(
        held.iter().any(|c| null_rank(c) > null_rank(lead)),
        "deal {deal}: nothing can go over {lead:?}"
    );
    held.iter()
        .filter(|&c| null_rank(c) < null_rank(lead))
        .collect()
}

#[test]
fn every_null_defender_row_states_a_reason_that_holds_in_its_position() {
    for e in theme_table()
        .iter()
        .filter(|e| e.theme == CardTheme::NullPlay)
    {
        let v = e.open().unwrap().view;
        if v.declarer == Some(v.seat) {
            continue;
        }
        let deal = e.deal;
        let trick = &v.current_trick;
        let table: Vec<Card> = trick.cards.iter().flatten().copied().collect();
        // The winner so far and whether the declarer played it.
        let winner = trick.led().map(|led| {
            let (i, card) = trick
                .cards
                .iter()
                .enumerate()
                .filter_map(|(i, c)| c.map(|c| (i, c)))
                .filter(|(_, c)| c.suit() == led.suit())
                .max_by_key(|&(_, c)| null_rank(c))
                .unwrap();
            let seat = Seat::from_index(trick.leader.unwrap().index() + i);
            (card, Some(seat) == v.declarer)
        });
        let takes = |c: Card, w: Card| c.suit() == w.suit() && null_rank(c) > null_rank(w);
        match e.null_line().unwrap() {
            NullLine::Lead { card, below } => {
                assert!(table.is_empty() && card == e.better, "deal {deal}");
                assert_eq!(below, under_lead(&v, card, deal), "deal {deal}");
                assert!(below.len() <= 2, "deal {deal}");
                assert!(
                    v.declarer_cards.is_none() || below.is_empty(),
                    "deal {deal}"
                );
            }
            NullLine::KeepLow { card, keep, below } => {
                assert_eq!((card, keep), (e.better, e.weaker), "deal {deal}");
                assert!(takes(card, keep), "deal {deal}");
                assert_eq!(below, under_lead(&v, keep, deal), "deal {deal}");
                assert!(below.len() <= 2, "deal {deal}");
                assert!(
                    v.declarer_cards.is_none() || below.is_empty(),
                    "deal {deal}"
                );
            }
            NullLine::LeaveToPartner { .. } => {
                let (w, declarer) = winner.unwrap();
                assert!(!declarer, "deal {deal}");
                assert!(takes(e.weaker, w) && !takes(e.better, w), "deal {deal}");
            }
            NullLine::LeaveToDeclarer { .. } => {
                let (w, declarer) = winner.unwrap();
                assert!(declarer && table.len() == 2, "deal {deal}");
                assert!(takes(e.weaker, w) && !takes(e.better, w), "deal {deal}");
            }
            line => panic!("deal {deal}: no reason for this position: {line:?}"),
        }
    }
}

#[test]
fn own_null_mistakes_come_first_in_the_null_drill() {
    let entry = theme_table()
        .iter()
        .find(|e| e.theme == CardTheme::NullPlay)
        .unwrap();
    let mine = entry.open().unwrap();
    let mut history = LearningHistory::new();
    history.record_mistake(&mine).unwrap();
    assert_eq!(
        ThemeSession::own_available(&history, CardTheme::NullPlay),
        1
    );
    let mut session = ThemeSession::start(&mut history, CardTheme::NullPlay, 1).unwrap();
    assert!(session.view().own);
    assert_eq!(session.view().position, mine.view);
    session.answer(&mut history, mine.chosen).unwrap();
    let f = session.view().feedback.unwrap();
    assert_eq!(f.played, Some(mine.chosen));
    assert!(f.null.is_some() && !f.correct);
    let recent = history.theme_recent();
    let null = recent
        .iter()
        .find(|r| r.theme == CardTheme::NullPlay)
        .unwrap();
    assert_eq!((null.answered, null.matched), (1, 0));
}

/// The places of the stale rows, for a failure message.
fn stale<R: TableRow>(rows: &[R]) -> Vec<(&'static str, u64, u16)> {
    stale_rows(rows).iter().map(|&i| rows[i].place()).collect()
}

const REPAIR: &str = "stale rows; run `cargo run --release -p skat-app --example theme_tables`";

/// The shipped table is the shared analysis' output: re-derive every row.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn table_entries_are_rederived_by_the_shared_analysis() {
    assert_eq!(stale(theme_table()), [], "{REPAIR}");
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

/// The shipped table is the shared analysis' output: re-derive every row.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn pre_play_table_entries_are_rederived_by_the_shared_analysis() {
    assert_eq!(stale(pre_theme_table()), [], "{REPAIR}");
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

/// The coach's card for a Null defender (#864) and the drill speak alike: in
/// each defender position of the Null table it names the drill's better card or
/// one the drill counts as good.
#[test]
fn the_null_defence_card_agrees_with_the_null_drill() {
    let budget = skat_analysis::Budget {
        samples: 48,
        nodes_per_task: 1_000_000,
    };
    let (mut positions, mut disputed) = (0, Vec::new());
    for entry in theme_table()
        .iter()
        .filter(|e| e.theme == CardTheme::NullPlay)
    {
        let position = entry.open().unwrap();
        let view = &position.view;
        if view.declarer == Some(view.seat) {
            continue;
        }
        positions += 1;
        let advice = skat_analysis::null_defence::advise(view, budget, entry.deal, None).unwrap();
        if advice.card != entry.better && !entry.close.contains(&advice.card) {
            disputed.push((entry.deal, advice.card, entry.better, advice.why));
        }
    }
    assert!(positions >= 8, "{positions}");
    assert!(disputed.is_empty(), "{disputed:?}");
}

/// The coach's card for a Null declarer (#865) and the drill speak alike: in
/// each declarer position of the Null table the drill's better card is the
/// coach's card or judged as good.
#[test]
fn the_null_declarer_card_agrees_with_the_null_drill() {
    use skat_analysis::null_declarer::{Judged, advise};
    let (mut positions, mut disputed) = (0, Vec::new());
    for entry in theme_table()
        .iter()
        .filter(|e| e.theme == CardTheme::NullPlay)
    {
        let position = entry.open().unwrap();
        let view = &position.view;
        if view.declarer != Some(view.seat) {
            continue;
        }
        positions += 1;
        let ranking = advise(view, entry.deal, None).unwrap();
        let card = ranking.advice.card;
        let agrees = card == entry.better
            || entry.close.contains(&card)
            || ranking.judge(entry.better) == Some(Judged::Fine);
        if !agrees {
            disputed.push((entry.deal, card, entry.better, ranking.advice.why));
        }
    }
    assert!(positions >= 8, "{positions}");
    assert!(disputed.is_empty(), "{disputed:?}");
}

/// The finished trick after `card` (#870): the cards on the table stay, the
/// learner's card follows, the rest are unseen cards of the other seats that
/// follow the rules as far as the view can tell, marked as examples.
fn check_line(view: &PlayerView, card: Card, line: &TrickLine) {
    let lying: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    let at = lying.len();
    assert_eq!(&line.cards[..at], &lying[..]);
    assert_eq!(line.cards[at], card);
    let game = view.contract.unwrap().game;
    let voids = view.proven_voids();
    let played: CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
    for i in 0..3 {
        let seat = Seat::from_index(line.leader.index() + i);
        assert_eq!(
            line.example[i],
            i > at && !(view.declarer_cards.is_some() && view.declarer == Some(seat))
        );
        if i > at {
            assert_ne!(seat, view.seat);
            assert!(!view.hand.contains(line.cards[i]) && !played.contains(line.cards[i]));
            assert!(!voids[seat.index()].contains(line.cards[i]), "proven void");
        }
    }
    let winner = skat_core::trick_winner(game, line.cards);
    assert_eq!(line.winner, Seat::from_index(line.leader.index() + winner));
    assert_eq!(line.augen, line.cards.iter().map(|c| c.augen()).sum::<u8>());
}

#[test]
fn an_answered_drill_plays_the_trick_to_its_end() {
    let mut examples = 0;
    for theme in CardTheme::ALL {
        let mut history = LearningHistory::new();
        let mut session = ThemeSession::start(&mut history, theme, 1).unwrap();
        for _ in 0..session.view().count {
            let view = session.view();
            session.answer(&mut history, view.legal[0]).unwrap();
            let feedback = session.view().feedback.unwrap();
            let shown = feedback
                .continuation
                .expect("every position has an example");
            check_line(&view.position, feedback.better, &shown.better);
            assert_eq!(shown.own.is_some(), view.legal[0] != feedback.better);
            if let Some(line) = shown.own {
                check_line(&view.position, view.legal[0], &line);
            }
            assert_eq!(
                continuation(&view.position, feedback.better, feedback.given, 7),
                continuation(&view.position, feedback.better, feedback.given, 7)
            );
            examples += usize::from(shown.better.example.contains(&true));
            session.next(&mut history).unwrap();
        }
        let view = session.view();
        session.skip(&mut history).unwrap();
        let shown = session.view().feedback.unwrap().continuation.unwrap();
        assert!(
            shown.own.is_none(),
            "{theme:?}: nothing to compare after a skip"
        );
        assert_eq!(
            shown.better.cards[view.position.current_trick.len()],
            session.view().feedback.unwrap().better
        );
    }
    assert!(examples > 0, "some cards are unknown to the learner");
}

/// What the felt shows and the answer words speak about (#871): the own hand in
/// display order and, after the answer, facts read from the own cards.
#[test]
fn an_answer_carries_the_own_cards_behind_its_sentences() {
    for theme in PreTheme::ALL {
        let mut history = LearningHistory::new();
        let mut session = PreSession::start(&mut history, theme, 1).unwrap();
        for _ in 0..session.view().count {
            let asked = session.view();
            let hand = asked.position.hand;
            assert_eq!(asked.hand.len(), hand.len());
            assert!(asked.hand.iter().all(|c| hand.contains(*c)));
            session.skip(&mut history).unwrap();
            let feedback = session.view().feedback.unwrap();
            let cards = feedback.cards;
            let aces = hand.iter().filter(|c| c.rank() == skat_core::Rank::Ass);
            match &feedback.reason {
                PreReason::Hand { game, .. } | PreReason::Game { game, .. } => {
                    assert_eq!(usize::from(cards.facts.aces), aces.count());
                    let trumps = hand
                        .iter()
                        .filter(|c| game.trump_order().into_iter().any(|t| t == *c));
                    assert_eq!(usize::from(cards.facts.trumps), trumps.count());
                    assert!(cards.null_risk.iter().all(|c| hand.contains(c)));
                }
                PreReason::Kontra { .. } => {
                    let k = cards.kontra;
                    let named = [k.trumpf, k.heavy, k.null, k.strongest].concat();
                    assert!(!named.is_empty());
                    assert!(named.iter().all(|c| hand.contains(*c)));
                }
                PreReason::Limit { .. } | PreReason::Discard { .. } => {
                    assert_eq!(cards, Default::default());
                }
            }
            session.next(&mut history).unwrap();
        }
    }
}
