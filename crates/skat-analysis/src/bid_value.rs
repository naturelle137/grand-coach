// SPDX-License-Identifier: EUPL-1.2

//! What a hand is worth as declarer (#804): the double-dummy win chance of
//! [`crate::hand_plan`] and [`crate::declaration_plan`] corrected to what the
//! Classic card play actually achieves, plus the value a bid can rely on.
//!
//! Double-dummy play lets every seat see every card. It underrates trump games
//! (the defenders never err) and overrates the games that live on the unseen
//! (Null, Hand). The correction is a logistic fit on forced-declarer games of
//! tuning deals (`skat-ai` example `bid_calibrate`, protocol in `docs/ai.md`).

use skat_core::{CardSet, GameType, spitzen};

use crate::hand::{null_risks, strength, trump_count};

/// Which of the two evaluations the double-dummy win chance comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Ten cards, the Skat unseen ([`crate::hand_plan`]).
    Bidding,
    /// The declarer's ten cards after Hand or Drücken
    /// ([`crate::declaration_plan`]).
    Declaring,
}

/// Logistic weights of a trump game: constant, double-dummy win chance,
/// [`strength`]`/100`, trumps, Grand. Pickup and Hand are fitted apart: the
/// Skat makes a strong hand stronger than the same cards suggest.
type Trump = [f64; 5];
/// Logistic weights of a Null game: constant, double-dummy win chance,
/// [`null_risks`], Hand, Ouvert.
type Null = [f64; 5];

const PICKUP_BIDDING: Trump = [-3.775, 1.393, 2.795, 0.444, 1.77];
const HAND_BIDDING: Trump = [-2.984, 1.634, 0.798, 0.612, 0.835];
const PICKUP_DECLARING: Trump = [-5.25, 2.767, 2.895, 0.529, 2.477];
const HAND_DECLARING: Trump = [-2.869, 0.83, 0.967, 0.669, 0.998];
const NULL_BIDDING: Null = [-0.411, 3.808, -0.205, 0.128, -1.099];
const NULL_DECLARING: Null = [-0.045, 4.136, -0.31, 0.038, -1.311];

/// Estimated probability that the Classic declarer wins `game` with `cards`
/// (ten cards), given the double-dummy `dd_win` of the same `stage`.
pub fn win_estimate(
    stage: Stage,
    game: GameType,
    hand: bool,
    ouvert: bool,
    dd_win: f64,
    cards: CardSet,
) -> f64 {
    let flag = |b: bool| f64::from(u8::from(b));
    let z = if game == GameType::Null {
        let w = match stage {
            Stage::Bidding => NULL_BIDDING,
            Stage::Declaring => NULL_DECLARING,
        };
        w[0] + w[1] * dd_win
            + w[2] * null_risks(cards) as f64
            + w[3] * flag(hand)
            + w[4] * flag(ouvert)
    } else {
        let w = match (stage, hand) {
            (Stage::Bidding, false) => PICKUP_BIDDING,
            (Stage::Bidding, true) => HAND_BIDDING,
            (Stage::Declaring, false) => PICKUP_DECLARING,
            (Stage::Declaring, true) => HAND_DECLARING,
        };
        w[0] + w[1] * dd_win
            + w[2] * f64::from(strength(game, cards)) / 100.0
            + w[3] * trump_count(game, cards) as f64
            + w[4] * flag(game == GameType::Grand)
    };
    1.0 / (1.0 + (-z).exp())
}

/// Expected Seeger-Fabian points of the declarer of a game worth `value` that
/// is won with probability `win` (Kontra and Re apart).
pub fn expected_points(win: f64, value: u16) -> f64 {
    let v = f64::from(value);
    win * (v + 50.0) - (1.0 - win) * (2.0 * v + 50.0)
}

/// The value of a game with `cards` that holds whatever the two cards of the
/// Skat are: the lowest over every Skat of the unseen cards (Hand adds its
/// level). Null games have fixed values.
pub fn sure_value(game: GameType, hand: bool, ouvert: bool, cards: CardSet) -> u16 {
    let Some(base) = game.base_value() else {
        return match (hand, ouvert) {
            (false, false) => 23,
            (true, false) => 35,
            (false, true) => 46,
            (true, true) => 59,
        };
    };
    let unseen: Vec<_> = (CardSet::ALL - cards).iter().collect();
    let mut lowest = u16::MAX;
    for (i, &a) in unseen.iter().enumerate() {
        for &b in &unseen[i + 1..] {
            let mut all = cards;
            all.insert(a);
            all.insert(b);
            let count = spitzen(game, all).map_or(0, |s| u16::from(s.count));
            lowest = lowest.min(count);
        }
    }
    base * (lowest + 1 + u16::from(hand))
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_core::{Card, Rank, Suit};

    fn set(cards: &[(Suit, Rank)]) -> CardSet {
        cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
    }

    #[test]
    fn a_without_game_is_worth_what_the_skat_cannot_take_away() {
        use Rank::{Ass, Bube, Koenig};
        // Without three: the Skat may hold the Kreuz Bube (with one).
        let cards = set(&[(Suit::Karo, Bube), (Suit::Herz, Ass), (Suit::Herz, Koenig)]);
        let game = GameType::Farbe(Suit::Herz);
        assert_eq!(crate::hand::game_value(game, cards, false), Some(40));
        assert_eq!(sure_value(game, false, false, cards), 20);
        assert_eq!(sure_value(game, true, false, cards), 30);
        // With two: the Skat can only make the run longer.
        let with = set(&[(Suit::Kreuz, Bube), (Suit::Pik, Bube), (Suit::Herz, Ass)]);
        assert_eq!(sure_value(GameType::Grand, false, false, with), 72);
    }

    #[test]
    fn null_values_are_fixed() {
        let none = CardSet::EMPTY;
        let value = |hand, ouvert| sure_value(GameType::Null, hand, ouvert, none);
        assert_eq!(
            [
                value(false, false),
                value(true, false),
                value(false, true),
                value(true, true)
            ],
            [23, 35, 46, 59]
        );
    }

    #[test]
    fn a_better_double_dummy_chance_and_a_stronger_hand_raise_the_estimate() {
        let strong = set(&[
            (Suit::Kreuz, Rank::Bube),
            (Suit::Pik, Rank::Bube),
            (Suit::Herz, Rank::Bube),
            (Suit::Herz, Rank::Ass),
        ]);
        let weak = set(&[(Suit::Karo, Rank::Bube), (Suit::Herz, Rank::Koenig)]);
        for stage in [Stage::Bidding, Stage::Declaring] {
            for game in [GameType::Grand, GameType::Null] {
                let at = |dd, cards| win_estimate(stage, game, false, false, dd, cards);
                assert!(at(0.9, strong) > at(0.2, strong));
            }
            let at = |cards| win_estimate(stage, GameType::Grand, false, false, 0.5, cards);
            assert!(at(strong) > at(weak));
            let null = |ouvert| win_estimate(stage, GameType::Null, false, ouvert, 0.8, weak);
            assert!(null(true) < null(false));
        }
    }

    #[test]
    fn expected_points_follow_seeger_fabian() {
        assert_eq!(expected_points(1.0, 24), 74.0);
        assert_eq!(expected_points(0.0, 24), -98.0);
    }
}
