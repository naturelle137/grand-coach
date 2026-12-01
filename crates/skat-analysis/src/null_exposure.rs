// SPDX-License-Identifier: EUPL-1.2

//! Exact exposure of a Null declarer suit to a low lead.
//!
//! For the Null declarer before a lead, [`null_low_lead_exposure`] says per
//! held suit whether a defender can hold an unseen card lower (Null rank
//! order) than every own card of that suit, so that the declarer cannot stay
//! under it. The answer comes from the permitted view only: hand sizes,
//! proven voids, the own discard and the unknown Skat of a Hand game decide.
//!
//! This describes only the single led card. It says nothing about the third
//! seat reply, later tricks or the loss of the game, and it recommends no
//! play.

use skat_core::{Card, CardSet, GameType, Phase, PlayerView, Suit};

use crate::standing::count_bounds;

/// How surely a defender can hold a card below every own card of a suit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Exposure {
    /// No defender can hold a lower card.
    Absent,
    /// Some compatible distributions give a defender a lower card, others not.
    Possible,
    /// Every compatible distribution gives the defenders a lower card.
    Certain,
}

/// Exposure of one own suit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SuitExposure {
    /// The suit.
    pub suit: Suit,
    /// The lowest own card of the suit.
    pub lowest: Card,
    /// Unseen cards of the suit below `lowest`, including an unknown Skat.
    pub lower: CardSet,
    /// Whether a defender can hold one of them.
    pub exposure: Exposure,
}

/// Exposure of every suit the viewing Null declarer holds, in suit order; a
/// suit without an own card is omitted.
///
/// The result only says whether a card lower than every own card of the suit
/// may be in a defender hand when that suit is led. It does not cover the
/// third seat reply or the outcome of the game.
///
/// Returns `None` unless the viewing seat is the declarer of a non-Ouvert Null
/// at the start of a trick (no card played to it yet), and for inconsistent
/// views.
pub fn null_low_lead_exposure(view: &PlayerView) -> Option<Vec<SuitExposure>> {
    let contract = view.contract?;
    if view.phase != Phase::Spiel
        || contract.ouvert
        || contract.game != GameType::Null
        || view.declarer != Some(view.seat)
        || !view.current_trick.is_empty()
    {
        return None;
    }
    let game = contract.game;
    let mut out = Vec::new();
    for suit in Suit::ALL {
        let Some(lowest) = view
            .hand
            .iter()
            .filter(|c| c.suit() == suit)
            .reduce(|a, b| if game.beats(a, b, b) { b } else { a })
        else {
            continue;
        };
        let standing = count_bounds(view, |unseen| {
            (unseen & game.cards_of(game.follow(lowest)))
                .iter()
                .filter(|&other| game.beats(lowest, other, other))
                .collect()
        })?;
        out.push(SuitExposure {
            suit,
            lowest,
            lower: standing.unseen,
            exposure: if standing.min > 0 {
                Exposure::Certain
            } else if standing.max > 0 {
                Exposure::Possible
            } else {
                Exposure::Absent
            },
        });
    }
    Some(out)
}
