// SPDX-License-Identifier: EUPL-1.2

//! Discard facts and paired sampled outcome comparisons.

use skat_analysis::declaration_plan::coach_plan;
use skat_analysis::discard_advice::{
    DiscardCandidate, DiscardReason, equally_good, precious, rank, reasons,
};
use skat_analysis::{Budget, policy};
use skat_core::{Action, Card, CardSet, Game, GameType, Rank, RuleConfig, Suit};

/// The declarer at the discard of deal `seed` after a bid of 18.
fn pickup(seed: u64) -> Game {
    let mut game = Game::new(seed, RuleConfig::default());
    for action in [
        Action::Bid(18),
        Action::Pass,
        Action::Pass,
        Action::TakeSkat,
    ] {
        game.apply(action).unwrap();
    }
    game
}

fn choice(c: &DiscardCandidate) -> (CardSet, GameType, bool) {
    (c.cards, c.game, c.ouvert)
}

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
    // The named choice first, the rest by their estimate.
    assert!(ranked[1..].windows(2).all(|p| p[0].mean >= p[1].mean));
    assert!(!ranked[0].equal);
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
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_precious_discard_is_named_only_with_its_proof() {
    let mut given = 0;
    for seed in 0..40 {
        let game = pickup(seed);
        let ranked = rank(&game.view(game.current_seat().unwrap()), 24, seed, None).unwrap();
        let named = &ranked[0];
        let proven = matches!(
            named.reasons.first(),
            Some(DiscardReason::ClearlyBetter { .. })
        );
        assert_eq!(
            proven,
            !precious(named.cards, named.game).is_empty(),
            "seed {seed}: {named:?}"
        );
        given += usize::from(proven);
        if !proven {
            // Nothing that gives such a card away is offered as equally good.
            assert!(
                ranked
                    .iter()
                    .filter(|c| c.equal)
                    .all(|c| precious(c.cards, c.game).is_empty()),
                "seed {seed}"
            );
        }
    }
    assert!(given < 8, "{given} of 40 give a trump, Bube or Ass away");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn another_seed_names_the_same_choice_or_one_shown_as_equal() {
    let shown = |ranked: &[DiscardCandidate]| {
        std::iter::once(&ranked[0])
            .chain(ranked.iter().filter(|c| c.equal).take(3))
            .map(choice)
            .collect::<Vec<_>>()
    };
    let mut agree = 0;
    for seed in 0..20 {
        let game = pickup(seed);
        let view = game.view(game.current_seat().unwrap());
        let a = shown(&rank(&view, 24, 1_000 + seed, None).unwrap());
        let b = shown(&rank(&view, 24, 2_000 + seed, None).unwrap());
        agree += usize::from(a.contains(&b[0]) && b.contains(&a[0]));
    }
    // 90 % on the 100 measured hands (docs/coach.md); 24 samples at random
    // gave 44 %.
    assert!(agree >= 16, "{agree} of 20");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_ansage_names_the_game_of_the_discard_advice_or_calls_it_close() {
    for seed in 0..20 {
        let mut game = pickup(seed);
        let seat = game.current_seat().unwrap();
        let named = rank(&game.view(seat), 24, seed, None).unwrap().remove(0);
        game.apply(Action::Discard(named.cards)).unwrap();
        let plan = coach_plan(&game.view(seat), Budget::INTERACTIVE, seed + 77, None).unwrap();
        let best = &plan.options[0];
        if best.announcement.game != named.game {
            let other = plan
                .options
                .iter()
                .find(|o| o.announcement.game == named.game)
                .unwrap();
            assert!(equally_good(best, other, seat), "seed {seed}: {named:?}");
        }
    }
}

/// A logged mistake names only what the learner's pair lacks: a pair that
/// also voids a suit or puts away as many Augen is not accused of that.
#[test]
fn only_what_the_chosen_pair_lacks_is_missed() {
    use Rank::{Ass, Bube, Dame, Sieben, Zehn};
    use Suit::{Herz, Karo, Kreuz, Pik};
    let hand = set(&[
        (Kreuz, Dame),
        (Karo, Zehn),
        (Pik, Ass),
        (Herz, Zehn),
        (Herz, Ass),
        (Pik, Sieben),
        (Karo, Bube),
    ]);
    let recommended = set(&[(Kreuz, Dame), (Karo, Zehn)]);
    let facts = reasons(hand, recommended, GameType::Grand).unwrap();
    let missed = |chosen: CardSet| -> Vec<&str> {
        facts
            .iter()
            .filter(|f| f.missed_by(hand, chosen, GameType::Grand))
            .map(DiscardReason::detector_id)
            .collect()
    };
    // Also voids a suit and puts away more Augen.
    let void = missed(set(&[(Pik, Ass), (Karo, Zehn)]));
    assert!(!void.contains(&"discard-void"), "{void:?}");
    assert!(!void.contains(&"discard-secured-points"), "{void:?}");
    // No suit void, fewer Augen.
    let neither = missed(set(&[(Pik, Sieben), (Herz, Ass)]));
    assert!(neither.contains(&"discard-void"), "{neither:?}");
    assert!(neither.contains(&"discard-secured-points"), "{neither:?}");
    assert!(neither.contains(&"discard-guarded-ten"), "{neither:?}");
    assert!(missed(set(&[(Pik, Sieben), (Kreuz, Dame)])).contains(&"discard-secured-points"));
    // Both of ten and Ass away is no split; a discarded Bube is a lost trump.
    let both = missed(set(&[(Herz, Zehn), (Herz, Ass)]));
    assert!(!both.contains(&"discard-guarded-ten"), "{both:?}");
    assert!(!both.contains(&"discard-kept-trumps"));
    assert!(missed(set(&[(Karo, Bube), (Pik, Sieben)])).contains(&"discard-kept-trumps"));
    assert!(missed(recommended).is_empty());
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
