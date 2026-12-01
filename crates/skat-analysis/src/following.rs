// SPDX-License-Identifier: EUPL-1.2

//! Exact question before a lead: can each other seat still follow a side
//! suit ([`can_follow`])?
//!
//! From the leading seat's [`PlayerView`] only. "Possible" means at least one
//! distribution of the hidden cards that satisfies every hard constraint of
//! the view (hand sizes, seen cards, proven voids, the unknown Skat;
//! [`crate::sampling`]) gives the seat a card of the suit, "certain" means
//! every one does, "absent" that none does. Neither says what a seat will
//! play, which card to lead, or anything about later tricks.
//!
//! Feasibility is decided exactly, without enumerating distributions, by the
//! Hall check shared with [`crate::mechanism`].

use skat_core::{Action, CardSet, Follow, Phase, PlayerView, Seat, Suit};

use crate::mechanism::Places;

/// Whether a seat can still hold a card of the suit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Following {
    /// No consistent distribution gives the seat a card of the suit.
    Absent,
    /// Some consistent distributions do, not all.
    Possible,
    /// Every consistent distribution does.
    Certain,
}

/// Per other seat, whether it can follow the side suit ([`can_follow`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SuitFollowing {
    /// The side suit asked about.
    pub suit: Suit,
    /// The cards of the suit in the game class (a Bube follows its game
    /// class, so it is no card of a side suit in Farbspiel and Grand).
    pub class: CardSet,
    /// Cards of the suit the viewing seat has not seen.
    pub unseen: CardSet,
    /// The two other seats in seat order after the viewer, and their status.
    pub seats: [(Seat, Following); 2],
}

/// Before the viewing seat leads, whether each other seat can still follow
/// `suit` in every, some or no hidden distribution consistent with the view.
///
/// Own hand, played cards, proven voids, hand sizes and the unknown Skat
/// decide; the declarer's hidden Skat is a place that may hold the suit.
///
/// `None` (refused): the seat is not to lead (a card already in the trick, not
/// its turn, outside card play), Ouvert, `suit` in the Trumpf class of a
/// Farbspiel (its cards are Trumpf; Grand and Null have no such suit), or an
/// inconsistent view.
pub fn can_follow(view: &PlayerView, suit: Suit) -> Option<SuitFollowing> {
    let game = view.contract?.game;
    let class = game.cards_of(Follow::Farbe(suit));
    if view.contract?.ouvert
        || view.phase != Phase::Spiel
        || view.current_seat != Some(view.seat)
        || !view.current_trick.is_empty()
        || !view
            .legal_actions
            .iter()
            .any(|a| matches!(a, Action::Play(_)))
        || class.is_empty()
    {
        return None;
    }
    let places = Places::of(view)?;
    let status = |seat: Seat| {
        if !places.feasible(seat, EMPTY, Some(class)) {
            Following::Absent
        } else if places.feasible(seat, class, None) {
            Following::Possible
        } else {
            Following::Certain
        }
    };
    let next = |i: usize| {
        let seat = Seat::from_index(view.seat.index() + i);
        (seat, status(seat))
    };
    Some(SuitFollowing {
        suit,
        class,
        unseen: class & places.unseen,
        seats: [next(1), next(2)],
    })
}

const EMPTY: CardSet = CardSet::EMPTY;
