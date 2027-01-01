// SPDX-License-Identifier: EUPL-1.2

//! Declaration advice (#741): every Ansage gets a game, announcements, the
//! game value against the bid and one reason tied to the own cards, from
//! sampled play on the declarer's permitted view.

use skat_analysis::Budget;
use skat_analysis::declaration_plan::declare;
use skat_analysis::hand_plan::{evaluate, standing_and_losers};
use skat_coach::bidding::advise as bidding_advise;
use skat_coach::declaration::{
    ContrastKind, DeclarationAdvice, DeclarationReason, advise, contrast,
};
use skat_core::{Action, Card, GameType, Rank};

#[path = "support/declaration.rs"]
mod support;

const BUDGET: Budget = Budget {
    samples: 4,
    nodes_per_task: 100_000_000,
};

fn advice_for(f: &support::Fixture, seed: u64) -> DeclarationAdvice {
    let plan = declare(&f.view, BUDGET, seed, None).expect("an Ansage view");
    advise(&plan, f.view.hand).expect("advice")
}

fn check(f: &support::Fixture, a: &DeclarationAdvice) {
    let legal = f
        .view
        .legal_actions
        .contains(&Action::Announce(a.announcement));
    assert!(legal, "{}: advised announcement is legal", f.label);
    assert_eq!(a.hand, f.view.hand_game == Some(true), "{}", f.label);
    assert_eq!(a.bid, f.view.bid);
    assert!(a.value_low <= a.value_high && a.samples > 0 && !a.partial);
    assert!(a.overbid_percent <= 100 && a.win_percent <= 100);
    // The value against the bid: an overbid share exists only if the lowest
    // value stays under the bid.
    assert_eq!(a.overbid_percent > 0, a.value_low < a.bid, "{}", f.label);
    assert!(a.losers.is_subset(f.view.hand) && a.standing.is_subset(f.view.hand));
    assert!((a.losers & a.standing).is_empty());
    // Same losers as the bidding advice computes on the same cards.
    let (standing, losers) = standing_and_losers(a.announcement.game, f.view.hand);
    assert_eq!((a.standing, a.losers), (standing, losers));
    match (a.announcement.game, a.reason) {
        (GameType::Grand, DeclarationReason::Grand { jacks, aces }) => {
            assert!(jacks <= 4 && aces <= 4);
        }
        (GameType::Farbe(_), DeclarationReason::Trumps { trumps, jacks }) => {
            assert!(jacks <= trumps && trumps == a.trumpf);
        }
        (GameType::Null, DeclarationReason::NullSafe) => assert!(a.losers.is_empty()),
        (GameType::Null, DeclarationReason::NullRisk { losers }) => {
            assert_eq!(usize::from(losers), a.losers.len());
        }
        other => panic!("{}: reason does not match the game: {other:?}", f.label),
    }
    // Schneider, Schwarz and Ouvert only where the rules allow them.
    let n = a.announcement;
    if n.schneider || n.schwarz || (n.ouvert && n.game != GameType::Null) {
        assert!(a.hand, "{}: announcements need Hand", f.label);
    }
    if let Some(o) = a.other {
        assert_ne!(o.announcement.game, n.game);
    }
}

#[test]
fn one_hand_gets_game_value_and_reason() {
    let f = support::at_ansage(
        skat_core::Game::new(1, skat_core::RuleConfig::default()),
        None,
        "seed 1",
    );
    check(&f, &advice_for(&f, 1));
}

#[test]
fn constructed_grand_and_null_hands_name_their_game() {
    for f in support::constructed_hands() {
        let a = advice_for(&f, 7);
        check(&f, &a);
        if f.label.starts_with("Grand") {
            // Four Buben and two standing Aces play Grand.
            assert_eq!(a.announcement.game, GameType::Grand, "{}", f.label);
            let DeclarationReason::Grand { jacks, aces } = a.reason else {
                panic!("{}", f.label)
            };
            assert_eq!(jacks, 4);
            assert!(aces >= 2);
        } else {
            assert_eq!(a.announcement.game, GameType::Null, "{}", f.label);
        }
    }
}

#[test]
fn overbid_is_reported() {
    // Bid far above what the cards can reach: the plan shows the overbid.
    let mut f = support::at_ansage(
        skat_core::Game::new(1, skat_core::RuleConfig::default()),
        Some(false),
        "seed 1",
    );
    f.view.bid = 200;
    let plan = declare(&f.view, BUDGET, 3, None).unwrap();
    // Null has a fixed value and is never overbid; every trump game is.
    for o in plan
        .options
        .iter()
        .filter(|o| o.announcement.game != GameType::Null)
    {
        assert!(o.overbid_chance > 0.99 && o.win_chance < 0.01, "{o:?}");
    }
}

#[test]
fn reproducible_and_cancellable() {
    let f = support::at_ansage(
        skat_core::Game::new(2, skat_core::RuleConfig::default()),
        None,
        "seed 2",
    );
    assert_eq!(advice_for(&f, 5), advice_for(&f, 5));
    let cancel = skat_analysis::Cancel::new();
    cancel.cancel();
    assert!(declare(&f.view, BUDGET, 5, Some(&cancel)).is_err());
}

#[test]
fn bidding_and_declaration_read_as_one_plan() {
    // Grand hand played Hand: the bidding advice on the ten cards and the
    // declaration name the same game and the same losers.
    let grand = support::grand_hand();
    let f = support::constructed_hands()
        .into_iter()
        .find(|f| f.label == "Grand hand Hand")
        .unwrap();
    assert_eq!(f.view.hand, grand);
    let game = support::bidding_game(grand);
    let view = game.view(f.view.seat);
    assert_eq!(view.hand, grand);
    let bidding = bidding_advise(&evaluate(&view, BUDGET, 11, None).unwrap()).unwrap();
    let declaration = advice_for(&f, 11);
    assert_eq!(bidding.game, declaration.announcement.game);
    assert_eq!(
        (bidding.standing, bidding.losers),
        (declaration.standing, declaration.losers)
    );
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn thirty_seeded_hands_each_get_game_value_and_reason() {
    for f in support::thirty_hands()
        .into_iter()
        .chain(support::constructed_hands())
    {
        check(&f, &advice_for(&f, 21));
    }
}

#[test]
fn the_comparison_counts_the_own_cards_and_names_a_measure_that_is_ahead() {
    let mut fixtures = support::constructed_hands();
    fixtures.push(support::at_ansage(
        skat_core::Game::new(5, skat_core::RuleConfig::default()),
        Some(false),
        "seed 5",
    ));
    for f in fixtures {
        let plan = declare(&f.view, BUDGET, 7, None).unwrap();
        let best = plan.best().unwrap().announcement;
        let hand = f.view.hand;
        assert_eq!(contrast(&plan, hand, best, best), None);
        for o in plan
            .options
            .iter()
            .filter(|o| o.announcement.game != best.game)
        {
            let c = contrast(&plan, hand, o.announcement, best).expect("another game");
            assert_eq!(c.chosen, o.announcement.game);
            for (game, cards, value) in [
                (c.chosen, c.own, o.value.low),
                (best.game, c.better, plan.best().unwrap().value.low),
            ] {
                let count = |keep: &dyn Fn(Card) -> bool| hand.iter().filter(|&x| keep(x)).count();
                assert_eq!(usize::from(cards.trumps), count(&|x| game.is_trump(x)));
                assert_eq!(usize::from(cards.jacks), count(&|x| x.rank() == Rank::Bube));
                assert_eq!(cards.losers, standing_and_losers(game, hand).1);
                // A lost game costs twice the value, or twice the bid's
                // multiple of the base value if overbid.
                let lost = match game.base_value() {
                    Some(base) if value < plan.bid => plan.bid.div_ceil(base) * base,
                    _ => value,
                };
                assert_eq!(cards.lost, 2 * lost, "{}: {game:?}", f.label);
            }
            let ahead = match c.kind {
                ContrastKind::Trumps => c.better.trumps > c.own.trumps,
                ContrastKind::Losers => c.better.losers.len() < c.own.losers.len(),
                ContrastKind::SuitOverGrand => c.better.trumps > c.own.jacks,
                ContrastKind::GrandCards => {
                    best.game == GameType::Grand && (c.better.jacks >= 2 || c.better.tops >= 2)
                }
                ContrastKind::GrandAsSafe => {
                    best.game == GameType::Grand
                        && c.better.jacks >= 2
                        && c.better.tops >= 2
                        && plan.best().unwrap().win_chance >= o.win_chance
                        && plan.best().unwrap().value.low > o.value.low
                }
                ContrastKind::NullSafe => c.better.losers.len() <= 2,
                ContrastKind::NullRisk => !c.own.losers.is_empty(),
                ContrastKind::LosesLess => c.better.lost + 10 <= c.own.lost,
                ContrastKind::WinsMore | ContrastKind::PointsMore => true,
            };
            assert!(ahead, "{}: {c:?}", f.label);
        }
    }
}

#[test]
fn a_weak_suit_against_the_grand_hand_names_the_buben() {
    let f = support::constructed_hands()
        .into_iter()
        .find(|f| f.label == "Grand hand Hand")
        .unwrap();
    let plan = declare(&f.view, BUDGET, 7, None).unwrap();
    let grand = plan.best().unwrap().announcement;
    assert_eq!(grand.game, GameType::Grand);
    let karo = plan
        .options
        .iter()
        .find(|o| o.announcement.game == GameType::Farbe(skat_core::Suit::Herz))
        .unwrap();
    let c = contrast(&plan, f.view.hand, karo.announcement, grand).unwrap();
    assert_eq!((c.better.jacks, c.chosen), (4, karo.announcement.game));
}
