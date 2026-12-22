// SPDX-License-Identifier: EUPL-1.2

//! The bidding-phase evaluation of the own ten cards (#731, D-80).

use skat_analysis::hand_plan::{PlanError, PlanStatus, evaluate, standing_and_losers};
use skat_analysis::{Budget, Cancel};
use skat_core::{Action, Card, CardSet, Deal, Game, GameType, Phase, Rank, RuleConfig, Suit};

const SMALL: Budget = Budget {
    samples: 3,
    nodes_per_task: 100_000_000,
};

fn cards(list: &[(Suit, Rank)]) -> CardSet {
    list.iter().map(|&(s, r)| Card::new(s, r)).collect()
}

fn deal(seed: u64) -> Game {
    Game::new(seed, RuleConfig::default())
}

#[test]
fn standing_cards_and_losers_are_named() {
    let hand = cards(&[
        (Suit::Kreuz, Rank::Bube),
        (Suit::Pik, Rank::Bube),
        (Suit::Kreuz, Rank::Ass),
        (Suit::Kreuz, Rank::Zehn),
        (Suit::Herz, Rank::Ass),
        (Suit::Herz, Rank::Sieben),
        (Suit::Herz, Rank::Acht),
        (Suit::Karo, Rank::Ass),
        (Suit::Karo, Rank::Zehn),
        (Suit::Pik, Rank::Neun),
    ]);
    let (standing, losers) = standing_and_losers(GameType::Farbe(Suit::Kreuz), hand);
    assert_eq!(
        standing,
        cards(&[
            (Suit::Kreuz, Rank::Bube),
            (Suit::Pik, Rank::Bube),
            (Suit::Herz, Rank::Ass),
            (Suit::Karo, Rank::Ass),
            (Suit::Karo, Rank::Zehn),
        ])
    );
    assert_eq!(
        losers,
        cards(&[
            (Suit::Herz, Rank::Sieben),
            (Suit::Herz, Rank::Acht),
            (Suit::Pik, Rank::Neun),
        ])
    );
    // Grand: only the Buben are Trumpf, so Kreuz Ass and Zehn are side cards
    // and the Kreuz Ass stands with the Zehn behind it.
    let (standing, losers) = standing_and_losers(GameType::Grand, hand);
    assert!(standing.contains(Card::new(Suit::Kreuz, Rank::Ass)));
    assert!(standing.contains(Card::new(Suit::Kreuz, Rank::Zehn)));
    assert!(losers.contains(Card::new(Suit::Pik, Rank::Neun)));
    assert!((standing & losers).is_empty());
}

#[test]
fn null_losers_are_the_cards_forced_to_win() {
    let hand = cards(&[
        (Suit::Herz, Rank::Sieben),
        (Suit::Herz, Rank::Koenig),
        (Suit::Karo, Rank::Ass),
    ]);
    let (standing, losers) = standing_and_losers(GameType::Null, hand);
    assert!(standing.is_empty());
    assert!(losers.contains(Card::new(Suit::Karo, Rank::Ass)));
    assert!(losers.contains(Card::new(Suit::Herz, Rank::Koenig)));
    assert!(!losers.contains(Card::new(Suit::Herz, Rank::Sieben)));
}

#[test]
fn plan_covers_every_candidate_and_is_deterministic() {
    let g = deal(7);
    let view = g.view(g.current_seat().unwrap());
    let a = evaluate(&view, SMALL, 5, None).unwrap();
    let b = evaluate(&view, SMALL, 5, None).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.status, PlanStatus::Complete);
    assert_eq!(a.candidates.len(), 6);
    for c in &a.candidates {
        assert!(c.pickup.is_some() && c.hand.is_some());
        assert!(c.losers.is_subset(view.hand));
        assert!(c.standing.is_subset(view.hand));
        assert!((c.standing & c.losers).is_empty());
    }
    // A pickup game with a Skat is never worth less than the lowest bid.
    let rec = a.recommendation().unwrap();
    assert!(rec.limit >= 18 || rec.game == GameType::Null);
}

#[test]
fn plan_depends_on_the_permitted_view_only() {
    // The same ten cards for the seat, but one opponent card swapped with a
    // Skat card: the seat cannot tell the deals apart, and the plan agrees.
    let g = deal(11);
    let all = g.omniscient_view();
    let seat = g.current_seat().unwrap();
    let other = (seat.index() + 1) % 3;
    let mut hands = all.hands;
    let mut skat = all.skat;
    let from_hand = hands[other].iter().next().unwrap();
    let from_skat = skat.iter().next().unwrap();
    hands[other].remove(from_hand);
    hands[other].insert(from_skat);
    skat.remove(from_skat);
    skat.insert(from_hand);
    let swapped = Game::from_deal(Deal::new(hands, skat).unwrap(), RuleConfig::default());
    let (a, b) = (g.view(seat), swapped.view(seat));
    assert_eq!(a.hand, b.hand);
    assert_eq!(
        evaluate(&a, SMALL, 3, None).unwrap(),
        evaluate(&b, SMALL, 3, None).unwrap()
    );
}

#[test]
fn only_bidding_views_are_evaluated() {
    let mut g = deal(3);
    while g.phase() == Phase::Reizen {
        let seat = g.current_seat().unwrap();
        let pass = g.view(seat).legal_actions[0];
        g.apply(pass).unwrap();
    }
    if let Some(seat) = g.current_seat() {
        // The declarer's Hand-or-pickup decision rests on the same ten cards
        // (#760); no later phase is evaluated.
        let view = g.view(seat);
        assert_eq!(view.phase, Phase::SkatAufnahme);
        assert!(evaluate(&view, SMALL, 1, None).is_ok());
        g.apply(Action::TakeSkat).unwrap();
        let view = g.view(seat);
        assert_eq!(evaluate(&view, SMALL, 1, None), Err(PlanError::NotBidding));
    }
}

#[test]
fn the_best_game_of_each_mode_is_named() {
    let g = deal(5);
    let view = g.view(g.current_seat().unwrap());
    let plan = evaluate(&view, SMALL, 1, None).unwrap();
    for hand in [false, true] {
        let (game, best) = plan.best_in_mode(hand).unwrap();
        assert!(best.hand == hand && plan.candidate(game).is_some());
        assert!(
            plan.ranked()
                .iter()
                .filter(|(_, m)| m.hand == hand)
                .all(|(_, m)| m.expected_score <= best.expected_score)
        );
    }
}

#[test]
fn a_cancelled_evaluation_is_not_a_plan() {
    let g = deal(5);
    let view = g.view(g.current_seat().unwrap());
    let cancel = Cancel::new();
    cancel.cancel();
    assert_eq!(
        evaluate(&view, SMALL, 1, Some(&cancel)),
        Err(PlanError::Cancelled)
    );
}
