// SPDX-License-Identifier: EUPL-1.2

//! Facts behind a Farbspiel declarer's opening lead (#720): which plan a card
//! can be named for, from handwritten deals with a known Hand declarer.

use skat_analysis::play::{PlayPlan, facts, is_opening_lead};
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Game, GameType, Phase, Rank, RuleConfig, Seat, Suit,
};

use Rank::{Acht, Ass, Bube, Dame, Koenig, Neun, Sieben, Zehn};
use Suit::{Herz, Karo, Kreuz, Pik};

fn set(cards: &[(Suit, Rank)]) -> CardSet {
    cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
}

/// Vorhand plays Herz as Hand with `hand`; the rest goes to the defenders and
/// the Skat in deck order, which the declarer never sees.
fn game(hand: CardSet) -> Game {
    let rest: Vec<Card> = (CardSet::ALL - hand).iter().collect();
    let hands = [
        hand,
        rest[..10].iter().copied().collect(),
        rest[10..20].iter().copied().collect(),
    ];
    let deal = Deal::new(hands, rest[20..].iter().copied().collect()).unwrap();
    let mut game = Game::from_deal(deal, RuleConfig { kontra_re: false });
    while game.phase() != Phase::Spiel {
        let action = match game.phase() {
            Phase::Reizen if game.current_seat() == Some(Seat::Vorhand) => game
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::Bid(18) | Action::Hold))
                .unwrap(),
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(Announcement::plain(GameType::Farbe(Herz))),
            _ => panic!("unexpected phase"),
        };
        game.apply(action).unwrap();
    }
    game
}

fn plan(game: &Game, suit: Suit, rank: Rank) -> Option<PlayPlan> {
    let view = game.view(Seat::Vorhand);
    assert!(is_opening_lead(&view));
    facts(&view, Card::new(suit, rank))
        .expect("legal card")
        .plan
}

#[test]
fn trumpf_and_side_masters_have_a_plan_other_cards_name_a_retained_card() {
    let hand = set(&[
        (Kreuz, Bube),
        (Herz, Ass),
        (Herz, Sieben),
        (Karo, Ass),
        (Karo, Zehn),
        (Pik, Ass),
        (Pik, Neun),
        (Kreuz, Sieben),
        (Kreuz, Zehn),
        (Karo, Acht),
    ]);
    let g = game(hand);
    assert_eq!(plan(&g, Kreuz, Bube), Some(PlayPlan::DrawTrumpf));
    assert_eq!(plan(&g, Herz, Sieben), Some(PlayPlan::DrawTrumpf));
    assert_eq!(plan(&g, Karo, Ass), Some(PlayPlan::CashMaster));
    // The Zehn is a master only because the own Ass cannot be beaten.
    assert_eq!(plan(&g, Karo, Zehn), Some(PlayPlan::CashMaster));
    assert_eq!(plan(&g, Pik, Ass), Some(PlayPlan::CashMaster));
    assert_eq!(plan(&g, Pik, Neun), Some(PlayPlan::KeepCard));
    assert_eq!(
        plan(&g, Kreuz, Zehn),
        Some(PlayPlan::KeepCard),
        "the Kreuz Ass is outside"
    );
    assert_eq!(plan(&g, Karo, Acht), Some(PlayPlan::KeepCard));
    let view = g.view(Seat::Vorhand);
    let fallback = facts(&view, Card::new(Pik, Neun)).unwrap();
    let kept = fallback.kept_card.unwrap();
    assert_ne!(kept, Card::new(Pik, Neun));
    assert!(view.legal_actions.contains(&Action::Play(kept)));
    assert_eq!(kept.augen(), 11);
    let f = facts(&view, Card::new(Karo, Ass)).unwrap();
    assert_eq!(
        f.suit_outside,
        set(&[(Karo, Sieben), (Karo, Neun), (Karo, Dame), (Karo, Koenig)])
    );
    let t = facts(&view, Card::new(Kreuz, Bube)).unwrap();
    assert_eq!(
        t.trumpf.own,
        set(&[(Kreuz, Bube), (Herz, Ass), (Herz, Sieben)])
    );
    assert_eq!(t.trumpf.unseen.len(), 8);
    assert!(t.trumpf.skat_unknown);
    assert!(t.suit_outside.is_empty());
}

#[test]
fn a_zehn_without_the_own_ass_is_no_master() {
    let hand = set(&[
        (Kreuz, Bube),
        (Herz, Ass),
        (Karo, Zehn),
        (Karo, Koenig),
        (Pik, Zehn),
        (Pik, Koenig),
        (Kreuz, Sieben),
        (Kreuz, Acht),
        (Karo, Acht),
        (Karo, Dame),
    ]);
    let g = game(hand);
    assert_eq!(plan(&g, Karo, Zehn), Some(PlayPlan::KeepCard));
    assert_eq!(plan(&g, Pik, Zehn), Some(PlayPlan::KeepCard));
}

#[test]
fn facts_need_a_legal_card_at_the_declarers_choice() {
    let hand = set(&[
        (Kreuz, Bube),
        (Herz, Ass),
        (Karo, Zehn),
        (Karo, Koenig),
        (Pik, Zehn),
        (Pik, Koenig),
        (Kreuz, Sieben),
        (Kreuz, Acht),
        (Karo, Acht),
        (Karo, Dame),
    ]);
    let g = game(hand);
    let view = g.view(Seat::Vorhand);
    assert!(
        facts(&view, Card::new(Pik, Ass)).is_none(),
        "not in the hand"
    );
    // A defender's view is never an opening lead.
    assert!(!is_opening_lead(&g.view(Seat::Mittelhand)));
}
