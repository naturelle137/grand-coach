// SPDX-License-Identifier: EUPL-1.2

//! Exact Trumpf range of the partner for a leading defender (#595).
//!
//! [`partner_trumpf`] is the partner-side counterpart of
//! [`declarer_trumpf`](crate::mechanism::declarer_trumpf): over every
//! distribution of the unseen cards that fits the viewing defender's
//! permitted view, it gives the fewest and most Trumpf the other defender can
//! hold.
//!
//! # Contract
//!
//! - Evidence: the viewing seat's own hand and known discard, the played
//!   cards, proven voids (a seat that failed to follow suit holds none of it,
//!   including Trumpf), the hand sizes and the unknown two-card Skat. Hidden
//!   hands never enter; two deals that look alike to the seat give the same
//!   answer.
//! - The Skat is a separate hidden place: an unseen Trumpf may be with the
//!   partner, the declarer or in the Skat, so the range can be wide. The
//!   Trumpf the viewer holds do not count for the partner.
//! - `none` is set when the partner is proven to hold no Trumpf (`max == 0`),
//!   `some` when the partner is proven to hold at least one (`min >= 1`).
//! - The bounds never contradict
//!   [`declarer_trumpf`](crate::mechanism::declarer_trumpf) on the same view:
//!   a distribution that gives the partner `n` Trumpf also gives the declarer
//!   a count within that range.
//! - No claim about the best lead.
//!
//! Refusal (`None`): any seat but a defender who is to lead an empty trick in
//! the card-play phase, Null, Ouvert, and views that admit no distribution.

use skat_core::PlayerView;

use crate::mechanism::leading_defender;

/// Bounds on the Trumpf the partner currently holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PartnerTrumpf {
    /// Fewest Trumpf in any compatible distribution.
    pub min: u8,
    /// Most Trumpf in any compatible distribution.
    pub max: u8,
    /// The partner is proven to hold no Trumpf (`max == 0`).
    pub none: bool,
    /// The partner is proven to hold at least one Trumpf (`min >= 1`).
    pub some: bool,
}

/// Exact partner Trumpf range from a leading defender's permitted view; see
/// the module documentation for the contract and refusals.
pub fn partner_trumpf(view: &PlayerView) -> Option<PartnerTrumpf> {
    let (places, declarer, trumps) = leading_defender(view)?;
    let partner = skat_core::Seat::ALL
        .into_iter()
        .find(|&s| s != view.seat && s != declarer)?;
    let (min, max) = places.trumpf_range(partner, trumps)?;
    Some(PartnerTrumpf {
        min,
        max,
        none: max == 0,
        some: min >= 1,
    })
}
