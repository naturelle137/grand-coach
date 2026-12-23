// SPDX-License-Identifier: EUPL-1.2

//! Opponent model: heuristic, fallible evidence from the bidding.
//!
//! Sampling ([`crate::sampling`]) draws distributions uniformly within the
//! hard constraints. This module only weights each sample by how well the
//! other seats' bidding fits their hypothetical cards, assuming they bid
//! like the continuation policy ([`crate::policy`]):
//!
//! - a seat that bid or held a value its cards would not reach under the
//!   policy keeps weight [`BID_MISMATCH`],
//! - a seat that passed although the policy would have gone on keeps
//!   weight [`PASS_MISMATCH`] (passing with a good hand happens more often).
//!
//! Weights are never zero, so no distribution that satisfies the hard
//! constraints is excluded, and conflicting evidence only multiplies down.
//! The effective sample size reports how much the weights concentrate.

use skat_core::{BidRecord, Call, CardSet, PlayerView, Seat, reizwerte};

use crate::policy::choose_game;
use crate::sampling::World;

/// Weight factor when a seat's bid or hold exceeds its policy limit.
pub const BID_MISMATCH: f64 = 0.25;
/// Weight factor when a seat passed below its policy limit.
pub const PASS_MISMATCH: f64 = 0.5;

/// What the bidding showed about one seat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BidSignal {
    /// Highest value the seat bid or held; 0 if none.
    pub shown: u16,
    /// Lowest value the seat refused by passing; `None` if it did not pass.
    pub refused: Option<u16>,
}

/// Bidding signals of all seats, read from a public bidding history.
pub fn signals(history: &[BidRecord]) -> [BidSignal; 3] {
    let mut out = [BidSignal::default(); 3];
    let mut standing = 0u16;
    for record in history {
        let signal = &mut out[record.seat.index()];
        match record.call {
            Call::Bid(value) | Call::Hold(value) => {
                signal.shown = signal.shown.max(value);
                standing = standing.max(value);
            }
            Call::Pass => {
                let next = reizwerte()
                    .into_iter()
                    .find(|&v| v > standing)
                    .unwrap_or(18);
                signal.refused = Some(next);
            }
        }
    }
    out
}

/// The cards a seat held when bidding, as far as `world` and the public
/// play tell: its current hand plus the cards it played. For a declarer
/// after pickup this is its twelve cards (hand, played cards and the
/// discard), an approximation of the ten it bid with.
pub fn bidding_cards(view: &PlayerView, world: &World, seat: Seat) -> CardSet {
    let mut cards = world.hands[seat.index()];
    for trick in &view.tricks {
        for i in 0..3 {
            if trick.seat_of(i) == seat {
                cards.insert(trick.cards[i]);
            }
        }
    }
    if let Some(leader) = view.current_trick.leader {
        for (i, card) in view.current_trick.cards.iter().enumerate() {
            if let Some(card) = card
                && Seat::from_index(leader.index() + i) == seat
            {
                cards.insert(*card);
            }
        }
    }
    if view.declarer == Some(seat) && view.hand_game == Some(false) {
        cards |= world.skat;
    }
    cards
}

/// One bidding observation that can down-weight a distribution: a seat
/// that bid above its policy limit, or one that passed below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Factor {
    /// `seat` bid or held more than its cards would reach.
    Bid(Seat),
    /// `seat` passed although its cards would have gone on.
    Pass(Seat),
}

impl Factor {
    /// Number of distinct factors (two per seat).
    pub const COUNT: usize = 6;

    /// Position of this factor in [`applied`].
    pub fn index(self) -> usize {
        match self {
            Factor::Bid(seat) => seat.index() * 2,
            Factor::Pass(seat) => seat.index() * 2 + 1,
        }
    }

    /// The factor at `index`.
    pub fn from_index(index: usize) -> Factor {
        let seat = Seat::from_index(index / 2);
        if index.is_multiple_of(2) {
            Factor::Bid(seat)
        } else {
            Factor::Pass(seat)
        }
    }

    /// The weight factor it contributes when it applies.
    pub fn value(self) -> f64 {
        match self {
            Factor::Bid(_) => BID_MISMATCH,
            Factor::Pass(_) => PASS_MISMATCH,
        }
    }
}

/// Which factors down-weight `world` for the viewer of `view`.
pub fn applied(view: &PlayerView, world: &World) -> [bool; Factor::COUNT] {
    let signals = signals(&view.bidding);
    let mut out = [false; Factor::COUNT];
    for seat in Seat::ALL {
        if seat == view.seat {
            continue;
        }
        let (_, limit) = choose_game(bidding_cards(view, world, seat));
        let signal = signals[seat.index()];
        out[Factor::Bid(seat).index()] = signal.shown > limit;
        out[Factor::Pass(seat).index()] = signal.refused.is_some_and(|r| limit >= r);
    }
    out
}

/// Weight of a distribution whose applied factors are `applied`.
pub fn weight_of(applied: &[bool; Factor::COUNT]) -> f64 {
    (0..Factor::COUNT)
        .filter(|&i| applied[i])
        .map(|i| Factor::from_index(i).value())
        .product()
}

/// Weight of `world` for the viewer of `view`: the product of the factors
/// of every other seat whose bidding does not fit its cards.
pub fn weight(view: &PlayerView, world: &World) -> f64 {
    weight_of(&applied(view, world))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factor_indices_round_trip_and_weights_multiply() {
        for i in 0..Factor::COUNT {
            assert_eq!(Factor::from_index(i).index(), i);
        }
        let mut applied = [false; Factor::COUNT];
        assert_eq!(weight_of(&applied), 1.0);
        applied[Factor::Bid(Seat::Vorhand).index()] = true;
        applied[Factor::Pass(Seat::Hinterhand).index()] = true;
        assert_eq!(weight_of(&applied), BID_MISMATCH * PASS_MISMATCH);
    }

    #[test]
    fn signals_from_history() {
        let history = [
            BidRecord {
                seat: Seat::Mittelhand,
                call: Call::Bid(18),
            },
            BidRecord {
                seat: Seat::Vorhand,
                call: Call::Hold(18),
            },
            BidRecord {
                seat: Seat::Mittelhand,
                call: Call::Pass,
            },
            BidRecord {
                seat: Seat::Hinterhand,
                call: Call::Pass,
            },
        ];
        let s = signals(&history);
        assert_eq!(s[Seat::Vorhand.index()].shown, 18);
        assert_eq!(s[Seat::Mittelhand.index()].shown, 18);
        assert_eq!(s[Seat::Mittelhand.index()].refused, Some(20));
        assert_eq!(s[Seat::Hinterhand.index()].refused, Some(20));
        assert_eq!(s[Seat::Vorhand.index()].refused, None);
    }
}
