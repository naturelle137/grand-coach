// SPDX-License-Identifier: EUPL-1.2

//! Ansage fixtures: seeded deals and three constructed hands, each reached
//! through the real rules (bid, pickup or Hand, discard).

use skat_analysis::policy;
use skat_core::{
    Action, Card, CardSet, Deal, Game, GameType, Phase, PlayerView, Rank, RuleConfig, Suit,
};

/// One Ansage decision of the declarer and the hand played.
pub struct Fixture {
    pub label: String,
    pub view: PlayerView,
}

fn set(cards: &[(Suit, Rank)]) -> CardSet {
    cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
}

/// Bid 18 with the first seat to act, then Hand or pickup and discard by the
/// counting policy, up to the Ansage.
pub fn at_ansage(mut game: Game, hand: Option<bool>, label: &str) -> Fixture {
    for action in [Action::Bid(18), Action::Pass, Action::Pass] {
        game.apply(action).unwrap();
    }
    let seat = game.current_seat().unwrap();
    let ten = game.view(seat).hand;
    let (choice, _) = policy::choose_game(ten);
    let hand = hand.unwrap_or(policy::hand_or_pickup(ten) == Action::Hand);
    if hand {
        game.apply(Action::Hand).unwrap();
    } else {
        game.apply(Action::TakeSkat).unwrap();
        let twelve = game.view(seat).hand;
        game.apply(Action::Discard(policy::discard_for(choice, twelve)))
            .unwrap();
    }
    let view = game.view(seat);
    assert_eq!(view.phase, Phase::Ansage);
    Fixture {
        label: format!("{label} {}", if hand { "Hand" } else { "pickup" }),
        view,
    }
}

#[allow(dead_code)]
pub fn bidding_game(own: CardSet) -> Game {
    constructed(own)
}

fn constructed(own: CardSet) -> Game {
    let probe = Game::from_deal(
        Deal::new(
            [
                CardSet::ALL.iter().take(10).collect(),
                CardSet::ALL.iter().skip(10).take(10).collect(),
                CardSet::ALL.iter().skip(20).take(10).collect(),
            ],
            CardSet::ALL.iter().skip(30).collect(),
        )
        .unwrap(),
        RuleConfig::default(),
    );
    let first = probe.current_seat().unwrap().index();
    let rest: Vec<Card> = (CardSet::ALL - own).iter().collect();
    let mut hands = [CardSet::EMPTY; 3];
    let mut next = 0;
    for (i, hand) in hands.iter_mut().enumerate() {
        if i == first {
            *hand = own;
        } else {
            *hand = rest[next..next + 10].iter().copied().collect();
            next += 10;
        }
    }
    let skat = rest[20..].iter().copied().collect();
    Game::from_deal(Deal::new(hands, skat).unwrap(), RuleConfig::default())
}

/// Four Buben and two standing Aces: a Grand hand.
pub fn grand_hand() -> CardSet {
    set(&[
        (Suit::Kreuz, Rank::Bube),
        (Suit::Pik, Rank::Bube),
        (Suit::Herz, Rank::Bube),
        (Suit::Karo, Rank::Bube),
        (Suit::Kreuz, Rank::Ass),
        (Suit::Kreuz, Rank::Zehn),
        (Suit::Pik, Rank::Ass),
        (Suit::Pik, Rank::Zehn),
        (Suit::Herz, Rank::Ass),
        (Suit::Karo, Rank::Sieben),
    ])
}

/// Low cards in every suit: a Null hand.
pub fn null_hand() -> CardSet {
    set(&[
        (Suit::Kreuz, Rank::Sieben),
        (Suit::Kreuz, Rank::Acht),
        (Suit::Kreuz, Rank::Neun),
        (Suit::Pik, Rank::Sieben),
        (Suit::Pik, Rank::Acht),
        (Suit::Pik, Rank::Zehn),
        (Suit::Herz, Rank::Sieben),
        (Suit::Herz, Rank::Neun),
        (Suit::Karo, Rank::Sieben),
        (Suit::Karo, Rank::Acht),
    ])
}

/// Thirty seeded Ansage decisions (every third in Hand) and constructed
/// Grand and Null hands, each in Hand and with pickup.
pub fn thirty_hands() -> Vec<Fixture> {
    (0..30)
        .map(|seed| {
            at_ansage(
                Game::new(seed, RuleConfig::default()),
                (seed % 3 == 0).then_some(true),
                &format!("seed {seed}"),
            )
        })
        .collect()
}

/// The constructed Grand and Null hands, Hand and pickup.
pub fn constructed_hands() -> Vec<Fixture> {
    let mut out = Vec::new();
    for hand in [true, false] {
        out.push(at_ansage_game(
            constructed(grand_hand()),
            hand,
            GameType::Grand,
            "Grand hand",
        ));
        out.push(at_ansage_game(
            constructed(null_hand()),
            hand,
            GameType::Null,
            "Null hand",
        ));
    }
    out
}

fn at_ansage_game(mut game: Game, hand: bool, choice: GameType, label: &str) -> Fixture {
    for action in [Action::Bid(18), Action::Pass, Action::Pass] {
        game.apply(action).unwrap();
    }
    let seat = game.current_seat().unwrap();
    if hand {
        game.apply(Action::Hand).unwrap();
    } else {
        game.apply(Action::TakeSkat).unwrap();
        let twelve = game.view(seat).hand;
        game.apply(Action::Discard(policy::discard_for(choice, twelve)))
            .unwrap();
    }
    Fixture {
        label: format!("{label} {}", if hand { "Hand" } else { "pickup" }),
        view: game.view(seat),
    }
}
