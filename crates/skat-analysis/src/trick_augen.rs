// SPDX-License-Identifier: EUPL-1.2

//! Exact question for the second seat: which Augen can the trick still bring
//! ([`trick_augen`])?
//!
//! From the second seat's [`PlayerView`] only, for a legal hypothetical card.
//! The last seat must follow the led class if it can (ISkO), so its legal
//! replies depend on the hidden distribution. A card is a possible reply if
//! at least one distribution of the hidden cards that satisfies every hard
//! constraint of the view (hand sizes, seen cards, proven voids, the unknown
//! Skat, the own known discard; [`crate::sampling`]) gives the last seat the
//! card and makes it legal there. The bounds are the extremes over those
//! replies. No reply is predicted and no card is recommended.
//!
//! Feasibility is decided exactly, without enumerating distributions, by the
//! Hall check shared with [`crate::mechanism`].

use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Seat};

use crate::mechanism::Places;

/// Smallest and largest Augen of the completed trick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AugenRange {
    /// The fewest Augen.
    pub min: u8,
    /// The most Augen.
    pub max: u8,
}

/// The Augen the trick can bring after the second seat's card
/// ([`trick_augen`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrickAugen {
    /// The hypothetical card of the viewing seat.
    pub card: Card,
    /// The last seat.
    pub last: Seat,
    /// Augen of the completed trick over every possible legal reply.
    pub trick: AugenRange,
    /// The same over the replies after which the declarer's side wins the
    /// trick; `None` if no possible reply lets it win.
    pub declarer: Option<AugenRange>,
    /// The same for the defenders' side.
    pub defenders: Option<AugenRange>,
}

/// For the second seat in a non-Ouvert Farbspiel or Grand, the smallest and
/// largest Augen of the completed trick after `card`, and separately for each
/// side that can win it, over every legal reply of the last seat in some
/// hidden distribution consistent with the view.
///
/// `None` (refused): other seats, Null, Ouvert, outside card play, a card
/// that is not a legal play, or an inconsistent view.
pub fn trick_augen(view: &PlayerView, card: Card) -> Option<TrickAugen> {
    let contract = view.contract?;
    let game = contract.game;
    let declarer = view.declarer?;
    let leader = view.current_trick.leader?;
    let led = view.current_trick.led()?;
    let first = view.current_trick.cards[0]?;
    if contract.ouvert
        || game == GameType::Null
        || view.phase != Phase::Spiel
        || view.current_seat != Some(view.seat)
        || view.current_trick.cards[1].is_some()
        || Seat::from_index(leader.index() + 1) != view.seat
        || !view.hand.contains(card)
        || !view.legal_actions.contains(&Action::Play(card))
    {
        return None;
    }
    let last = Seat::from_index(leader.index() + 2);
    let places = Places::of(view)?;
    let class = game.cards_of(game.follow(led));
    let (best, best_seat) = if game.beats(card, first, led) {
        (card, view.seat)
    } else {
        (first, leader)
    };
    let base = first.augen() + card.augen();
    let mut out = TrickAugen {
        card,
        last,
        trick: AugenRange {
            min: u8::MAX,
            max: 0,
        },
        declarer: None,
        defenders: None,
    };
    let widen = |r: &mut Option<AugenRange>, v: u8| {
        let r = r.get_or_insert(AugenRange { min: v, max: v });
        r.min = r.min.min(v);
        r.max = r.max.max(v);
    };
    for reply in places.unseen.iter() {
        let possible = if class.contains(reply) {
            places.feasible(last, CardSet::EMPTY, Some(CardSet::single(reply)))
        } else {
            places.feasible(last, class, Some(CardSet::single(reply)))
        };
        if !possible {
            continue;
        }
        let winner = if game.beats(reply, best, led) {
            last
        } else {
            best_seat
        };
        let augen = base + reply.augen();
        out.trick.min = out.trick.min.min(augen);
        out.trick.max = out.trick.max.max(augen);
        let side = if winner == declarer {
            &mut out.declarer
        } else {
            &mut out.defenders
        };
        widen(side, augen);
    }
    (out.trick.min <= out.trick.max).then_some(out)
}
