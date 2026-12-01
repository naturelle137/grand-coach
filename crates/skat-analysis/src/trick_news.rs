// SPDX-License-Identifier: EUPL-1.2

//! What the last completed trick newly proved ([`trick_news`]).
//!
//! Before a lead, an expert asks which earlier trick matters and whether it
//! changed the plan. This answers for the most recent completed trick, from
//! one seat's [`PlayerView`] only:
//!
//! - the voids (the Trumpf class or one side suit) the trick newly proved per
//!   seat: a seat that did not follow the led class holds none of it, and the
//!   class counts as new only if the position before the trick did not
//!   already prove it,
//! - for each other seat the fewest and most Trumpf it can hold, before and
//!   after the trick, over every distribution of the hidden cards that fits
//!   the hard constraints of the view ([`crate::sampling`] rules, decided
//!   exactly by the Hall check of [`crate::mechanism`]).
//!
//! The earlier range is taken on the earlier position with that trick not yet
//! played. It is reconstructed from the same permitted view: the viewing seat
//! gets back the card it played in the trick, every hand size grows by one,
//! and only the earlier tricks count as played and as evidence. Own cards, a
//! declarer's own known discard and the unknown Skat decide; no other hidden
//! card is used, so the answer is the same for every deal that looks alike
//! from this seat.
//!
//! "News" is evidence, not mechanics: a seat that played a Trumpf holds one
//! fewer by that play alone, which is no news. [`TrickNews::is_empty`] is
//! true if the trick proved no new void and left every other seat's range
//! where that play alone puts it. An empty answer is `Some` and differs from
//! a refusal (`None`). Nothing here says what to lead or that a plan should
//! change.
//!
//! `None` (refused): Null, Ouvert, outside card play, a position that is not
//! a lead (a card on the table, no seat to move), no completed trick yet, or
//! a view no distribution fits, before or after the trick.

use skat_core::{CardSet, Follow, GameType, Phase, PlayerView, Seat, Trick};

use crate::mechanism::Places;

/// Fewest and most Trumpf one seat can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrumpfRange {
    /// Smallest number in any compatible distribution.
    pub min: u8,
    /// Largest number in any compatible distribution.
    pub max: u8,
}

/// The Trumpf range of one other seat around the last completed trick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrumpfShift {
    /// The seat.
    pub seat: Seat,
    /// On the position before the trick.
    pub before: TrumpfRange,
    /// On the current position.
    pub after: TrumpfRange,
    /// The seat played a Trumpf in the trick.
    pub played_trumpf: bool,
}

impl TrumpfShift {
    /// The range moved other than by the seat's own Trumpf play.
    pub fn changed(&self) -> bool {
        let played = u8::from(self.played_trumpf);
        self.after.min != self.before.min.saturating_sub(played)
            || self.after.max != self.before.max.saturating_sub(played)
    }
}

/// What the last completed trick newly proved ([`trick_news`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrickNews {
    /// Number of completed tricks, so the trick asked about is the last of
    /// them.
    pub completed: u8,
    /// Per seat (by [`Seat::index`]) the class it newly proved void; at most
    /// one per trick, and never the leader.
    pub new_voids: [Option<Follow>; 3],
    /// The two other seats in seat order after the viewer.
    pub trumpf: [TrumpfShift; 2],
}

impl TrickNews {
    /// The trick proved no new void and moved no range beyond the seat's own
    /// Trumpf play.
    pub fn is_empty(&self) -> bool {
        self.new_voids.iter().all(Option::is_none) && !self.trumpf.iter().any(TrumpfShift::changed)
    }
}

/// The news of the last completed trick before a lead; see the module
/// documentation for the contract and refusals.
pub fn trick_news(view: &PlayerView) -> Option<TrickNews> {
    let contract = view.contract?;
    let game = contract.game;
    if contract.ouvert
        || game == GameType::Null
        || view.phase != Phase::Spiel
        || view.current_seat.is_none()
        || !view.current_trick.is_empty()
    {
        return None;
    }
    let last = *view.tricks.last()?;
    let mut before = view.clone();
    before.tricks.pop();
    before.current_trick = Trick {
        leader: Some(last.leader),
        cards: [None; 3],
    };
    for size in &mut before.hand_sizes {
        *size += 1;
    }
    let own = (0..3).find(|&i| last.seat_of(i) == view.seat)?;
    before.hand.insert(last.cards[own]);

    let (voids, voids_before) = (view.proven_voids(), before.proven_voids());
    let new_voids = Seat::ALL.map(|seat| {
        let new = voids[seat.index()] - voids_before[seat.index()];
        let card = new.iter().next()?;
        Some(game.follow(card))
    });

    let (after_places, before_places) = (Places::of(view)?, Places::of(&before)?);
    let trumps: CardSet = game.trumps();
    let shift = |i: usize| {
        let seat = Seat::from_index(view.seat.index() + i);
        let range = |places: &Places| {
            let (min, max) = places.trumpf_range(seat, trumps)?;
            Some(TrumpfRange { min, max })
        };
        let played = (0..3).any(|p| last.seat_of(p) == seat && trumps.contains(last.cards[p]));
        Some(TrumpfShift {
            seat,
            before: range(&before_places)?,
            after: range(&after_places)?,
            played_trumpf: played,
        })
    };
    Some(TrickNews {
        completed: view.tricks.len() as u8,
        new_voids,
        trumpf: [shift(1)?, shift(2)?],
    })
}
