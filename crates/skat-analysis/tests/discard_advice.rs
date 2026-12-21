// SPDX-License-Identifier: EUPL-1.2

//! Discard facts and paired sampled outcome comparisons.

use skat_analysis::discard_advice::{DiscardReason, rank, reasons};
use skat_analysis::policy;
use skat_core::{Action, Card, CardSet, Game, GameType, Rank, RuleConfig, Suit};

fn set(cards: &[(Suit, Rank)]) -> CardSet {
    cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
}

#[test]
fn ranks_every_pair_and_game_reproducibly_from_the_declarer_view() {
    let mut game = Game::new(73, RuleConfig::default());
    for action in [
        Action::Bid(18),
        Action::Pass,
        Action::Pass,
        Action::TakeSkat,
    ] {
        game.apply(action).unwrap();
    }
    let view = game.view(game.current_seat().unwrap());
    let ranked = rank(&view, 1, 42, None).unwrap();
    assert_eq!(ranked.len(), 462);
    assert!(ranked.windows(2).all(|p| p[0].mean >= p[1].mean));
    for pair in &view.legal_actions {
        let Action::Discard(cards) = pair else {
            panic!("discard")
        };
        for game in Suit::ALL
            .map(GameType::Farbe)
            .into_iter()
            .chain([GameType::Grand, GameType::Null])
        {
            assert_eq!(
                ranked
                    .iter()
                    .filter(|c| c.cards == *cards && c.game == game && !c.ouvert)
                    .count(),
                1
            );
        }
    }
    assert_eq!(ranked, rank(&view, 1, 42, None).unwrap());
    assert!(rank(&view, 0, 42, None).is_none());
}

#[test]
fn null_announcements_respect_the_bid() {
    for (bid, plain, ouvert) in [(18, true, true), (24, false, true), (48, false, false)] {
        let mut game = Game::new(73, RuleConfig::default());
        for action in [
            Action::Bid(bid),
            Action::Pass,
            Action::Pass,
            Action::TakeSkat,
        ] {
            game.apply(action).unwrap();
        }
        let ranked = rank(&game.view(game.current_seat().unwrap()), 1, 42, None).unwrap();
        assert_eq!(
            ranked.iter().any(|c| c.game == GameType::Null && !c.ouvert),
            plain
        );
        assert_eq!(
            ranked.iter().any(|c| c.game == GameType::Null && c.ouvert),
            ouvert
        );
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn thirty_seeded_pickups_have_explained_or_close_candidates() {
    let mut disagreements = 0;
    for seed in 0..30 {
        let mut game = Game::new(seed, RuleConfig::default());
        for action in [
            Action::Bid(18),
            Action::Pass,
            Action::Pass,
            Action::TakeSkat,
        ] {
            game.apply(action).unwrap();
        }
        let view = game.view(game.current_seat().unwrap());
        let ranked = rank(&view, 2, seed + 100, None).unwrap();
        let top = &ranked[0];
        assert_eq!(top.cards.len(), 2);
        assert!(top.cards.is_subset(view.hand));
        assert!(
            !top.reasons.is_empty() || top.mean - ranked[1].mean <= 5.0,
            "seed {seed}: no detector and no close alternative: {top:?}"
        );
        disagreements += usize::from(top.cards != policy::discard(view.hand));
        for game in [GameType::Farbe(Suit::Herz), GameType::Grand, GameType::Null] {
            assert!(ranked.iter().any(|candidate| candidate.game == game));
        }
    }
    eprintln!("discard policy disagreements: {disagreements}/30");
}

#[test]
fn detectors_describe_only_effects_of_the_pair() {
    use Rank::{Ass, Bube, Koenig, Sieben, Zehn};
    use Suit::{Herz, Karo, Kreuz, Pik};
    let hand = set(&[
        (Herz, Zehn),
        (Herz, Koenig),
        (Kreuz, Ass),
        (Kreuz, Zehn),
        (Kreuz, Sieben),
        (Pik, Bube),
        (Karo, Sieben),
    ]);
    let pair = set(&[(Herz, Zehn), (Herz, Koenig)]);
    let facts = reasons(hand, pair, GameType::Grand).unwrap();
    assert!(facts.contains(&DiscardReason::Void { suit: Herz }));
    assert!(facts.contains(&DiscardReason::SecuredPoints { points: 14 }));
    assert!(facts.contains(&DiscardReason::LooseTen {
        ten: Card::new(Herz, Zehn)
    }));
    let guarded_hand = hand | set(&[(Herz, Ass)]);
    assert!(
        !reasons(guarded_hand, pair, GameType::Grand)
            .unwrap()
            .iter()
            .any(|r| matches!(r, DiscardReason::LooseTen { .. }))
    );
    assert!(facts.contains(&DiscardReason::GuardedTen {
        ten: Card::new(Kreuz, Zehn),
        guard: Card::new(Kreuz, Ass)
    }));
    assert!(facts.contains(&DiscardReason::KeptTrumps { count: 1 }));
    assert!(!facts.contains(&DiscardReason::Void { suit: Karo }));
    let other = set(&[(Kreuz, Ass), (Karo, Sieben)]);
    let facts = reasons(hand, other, GameType::Grand).unwrap();
    assert!(
        !facts
            .iter()
            .any(|r| matches!(r, DiscardReason::GuardedTen { .. }))
    );
    assert!(!facts.contains(&DiscardReason::Void { suit: Herz }));
    let jack = set(&[(Pik, Bube), (Karo, Sieben)]);
    assert!(
        !reasons(hand, jack, GameType::Grand)
            .unwrap()
            .iter()
            .any(|r| matches!(r, DiscardReason::KeptTrumps { .. }))
    );
    let null = reasons(hand, pair, GameType::Null).unwrap();
    assert!(!null.iter().any(|r| matches!(
        r,
        DiscardReason::SecuredPoints { .. }
            | DiscardReason::KeptTrumps { .. }
            | DiscardReason::GuardedTen { .. }
    )));
    assert!(!null.contains(&DiscardReason::NullHigher {
        card: Card::new(Herz, Zehn),
        lower: Card::new(Herz, Sieben),
    }));
    let null_hand = hand | set(&[(Herz, Sieben)]);
    assert!(reasons(null_hand, pair, GameType::Null).unwrap().contains(
        &DiscardReason::NullHigher {
            card: Card::new(Herz, Zehn),
            lower: Card::new(Herz, Sieben),
        }
    ));
    assert!(reasons(hand, CardSet::EMPTY, GameType::Grand).is_none());
    assert!(reasons(hand, set(&[(Pik, Ass), (Karo, Sieben)]), GameType::Grand).is_none());
}
