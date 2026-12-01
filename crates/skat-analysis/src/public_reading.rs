// SPDX-License-Identifier: EUPL-1.2

//! What every seat can prove about a side suit from public cards alone
//! ([`public_following`]), and which of those answers the viewing seat's own
//! cards sharpen ([`sharpened_by_own_cards`]).
//!
//! Before a lead, an expert reads the table from a partner's or opponent's
//! seat. [`crate::following::can_follow`] answers from the leader's own view;
//! here the evidence is only what all three seats see: played cards, seat
//! order, proven voids, hand sizes and the public contract. No hand and no
//! discard is used, so the Skat is an unknown place for every seat and the
//! answer is identical from every seat's view of the same position.
//!
//! "Possible", "certain" and "absent" quantify over every distribution of the
//! unplayed cards that fits those public facts ([`crate::sampling`] rules,
//! decided exactly by the Hall check of [`crate::mechanism`]). They say
//! nothing about what a seat will play.

use skat_core::{CardSet, Follow, GameType, Phase, PlayerView, Seat, Suit};

pub use crate::following::Following;
use crate::mechanism::Places;

/// Per seat (indexed by [`Seat::index`]), whether it can still follow a side
/// suit according to public cards alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PublicReading {
    /// The side suit asked about.
    pub suit: Suit,
    /// The cards of the suit in the game class.
    pub class: CardSet,
    /// Cards of the suit not yet played.
    pub unplayed: CardSet,
    /// Status of each seat, by seat index.
    pub seats: [Following; 3],
}

/// The public answers next to the viewing seat's sharper ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Sharpening {
    /// What the viewing seat's information set settles, by seat index.
    pub private: [Following; 3],
    /// Seats whose answer differs from the public one, by seat index.
    pub sharpened: [bool; 3],
}

/// Whether a seat can still follow `suit`, from public information only.
///
/// `None` (refused): not card play before a lead (no seat to lead, or a card
/// on the table), Null, Ouvert, `suit` in the Trumpf class of a Farbspiel, or
/// a position no distribution fits.
pub fn public_following(view: &PlayerView, suit: Suit) -> Option<PublicReading> {
    let class = class_of(view, suit)?;
    let places = Places::public(view)?;
    Some(PublicReading {
        suit,
        class,
        // The unseen set of public places is exactly the unplayed cards.
        unplayed: class & places.unseen,
        seats: Seat::ALL.map(|seat| status(&places, seat, class)),
    })
}

/// Which public answers about `suit` the viewing seat's own cards (and, for a
/// declarer, own discard) change, from its view. Same refusals as
/// [`public_following`].
pub fn sharpened_by_own_cards(view: &PlayerView, suit: Suit) -> Option<Sharpening> {
    let public = public_following(view, suit)?;
    let places = Places::of(view)?;
    let private = Seat::ALL.map(|seat| status(&places, seat, public.class));
    Some(Sharpening {
        private,
        sharpened: [0, 1, 2].map(|i| private[i] != public.seats[i]),
    })
}

/// The suit's class if the position is a lead in a non-Ouvert Farbspiel or
/// Grand.
fn class_of(view: &PlayerView, suit: Suit) -> Option<CardSet> {
    let contract = view.contract?;
    if contract.ouvert
        || contract.game == GameType::Null
        || view.phase != Phase::Spiel
        || view.current_seat.is_none()
        || !view.current_trick.is_empty()
    {
        return None;
    }
    let class = contract.game.cards_of(Follow::Farbe(suit));
    (!class.is_empty()).then_some(class)
}

fn status(places: &Places, seat: Seat, class: CardSet) -> Following {
    if !places.feasible(seat, CardSet::EMPTY, Some(class)) {
        Following::Absent
    } else if places.feasible(seat, class, None) {
        Following::Possible
    } else {
        Following::Certain
    }
}
