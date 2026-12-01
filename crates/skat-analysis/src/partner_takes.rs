// SPDX-License-Identifier: EUPL-1.2

//! Exact question before a defender lead: can the partner win the trick?
//!
//! From the leading defender's [`PlayerView`] only. For a legal lead, the
//! trick continues with one card from each other seat, in seat order (the
//! declarer plays second or last). A continuation is *admissible* if some
//! distribution of the hidden cards that satisfies every hard constraint of
//! the view (hand sizes, seen cards, proven voids, the unknown Skat;
//! [`crate::sampling`]) gives each of the two seats its card and both obey the
//! forced-following rule: a seat without a card of the led class may play any
//! card, a seat with one must follow. The partner wins in some admissible
//! continuation ([`PartnerTakes::Possible`] or [`PartnerTakes::Certain`]),
//! in every one ([`PartnerTakes::Certain`]) or in none
//! ([`PartnerTakes::Absent`]).
//!
//! This states ability, not choice: it does not say what a seat will play,
//! whether the partner should take the trick, or which lead is best. Hall
//! feasibility over the places (two hands and the unknown Skat) decides each
//! card pair exactly, without enumerating distributions.

use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Seat, trick_winner};

use crate::mechanism::hall;
use crate::sampling::{Place, constraints};

/// Whether the partner can win the trick for a given lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PartnerTakes {
    /// No admissible continuation lets the partner win.
    Absent,
    /// Some admissible continuations do, not all.
    Possible,
    /// Every admissible continuation does.
    Certain,
}

/// Whether the partner wins the trick after the leading defender plays `lead`.
///
/// `None` (refused): the viewing seat is not a defender to lead (another
/// role, a card already on the table, not its turn, outside card play), Null,
/// Ouvert, `lead` not a legal play, or an inconsistent view.
pub fn partner_takes(view: &PlayerView, lead: Card) -> Option<PartnerTakes> {
    let contract = view.contract?;
    let game = contract.game;
    let declarer = view.declarer?;
    if view.phase != Phase::Spiel
        || contract.ouvert
        || game == GameType::Null
        || declarer == view.seat
        || view.current_seat != Some(view.seat)
        || !view.current_trick.is_empty()
        || !view.hand.contains(lead)
        || !view.legal_actions.contains(&Action::Play(lead))
    {
        return None;
    }
    let partner = Seat::ALL
        .into_iter()
        .find(|&s| s != view.seat && s != declarer)?;
    let (_, unseen, slots) = constraints(view).ok()?;
    if !hall(&slots, unseen) {
        return None;
    }
    let slot_of = |seat: Seat| slots.iter().position(|s| s.place == Place::Seat(seat));
    let (p, d) = (slot_of(partner)?, slot_of(declarer)?);
    let class = game.cards_of(game.follow(lead));
    let declarer_second = Seat::from_index(view.seat.index() + 1) == declarer;
    let (mut takes, mut other) = (false, false);
    for first in unseen.iter() {
        for second in unseen.iter().filter(|&c| c != first) {
            // `first` is played by the partner, `second` by the declarer.
            let (pc, dc) = (first, second);
            if !admissible(&slots, unseen, [(p, pc), (d, dc)], class) {
                continue;
            }
            let cards = if declarer_second {
                [lead, dc, pc]
            } else {
                [lead, pc, dc]
            };
            let winner = trick_winner(game, cards);
            // Index 2 is the partner when the declarer plays second, else 1.
            if winner == if declarer_second { 2 } else { 1 } {
                takes = true;
            } else {
                other = true;
            }
            if takes && other {
                return Some(PartnerTakes::Possible);
            }
        }
    }
    match (takes, other) {
        (true, false) => Some(PartnerTakes::Certain),
        (false, true) => Some(PartnerTakes::Absent),
        _ => None,
    }
}

/// Whether some distribution gives each `(slot, card)` pair that card and
/// lets it be played under the following rule against `class`.
fn admissible(
    slots: &[crate::sampling::Slot],
    unseen: CardSet,
    plays: [(usize, Card); 2],
    class: CardSet,
) -> bool {
    let mut slots = slots.to_vec();
    let mut rest = unseen;
    for (i, card) in plays {
        if !slots[i].allowed.contains(card) || slots[i].size == 0 {
            return false;
        }
        slots[i].size -= 1;
        rest.remove(card);
    }
    for (i, card) in plays {
        if !class.contains(card) {
            slots[i].allowed -= class;
        }
    }
    hall(&slots, rest)
}
