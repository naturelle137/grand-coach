// SPDX-License-Identifier: EUPL-1.2

//! Reachable Augen range to 31, 61 and 90 before a lead.
//!
//! [`augen_target`] answers, from the permitted view of the seat that is to
//! lead, which final Augen totals each side can still reach and which of the
//! thresholds 31, 61 and 90 are already settled. It is a **counting bound**,
//! not a play forecast: every remaining trick is treated as winnable by
//! either side, so the Augen still in the hands may fall to either party in
//! any split. It says nothing about which split is likely or which card to
//! play.
//!
//! Inputs are the Augen of completed tricks, the cards the seat can see and
//! the hidden Skat. The Skat always counts for the declarer. A known own
//! discard counts for the declarer as proven. Otherwise (a defender, or the
//! declarer in a Hand game) the Skat is two unseen cards and its Augen are
//! checked against every distribution compatible with the view (hand sizes,
//! proven voids, seen cards; Hall's condition as in [`crate::mechanism`]),
//! so a defender range includes the unknown Skat.
//!
//! With `won_d`/`won_f` the Augen of the declarer's and the defenders'
//! tricks, `s` the Skat Augen (smallest compatible value `s_min`):
//!
//! - declarer: smallest `won_d + s_min`, largest `120 - won_f`,
//! - defenders: smallest `won_f`, largest `120 - won_d - s_min`.
//!
//! A threshold is [`Settled::Reached`] when the smallest total attains it,
//! [`Settled::Missed`] when even the largest falls short, otherwise
//! [`Settled::Open`]. The proven totals equal those of
//! [`augen_balance`](crate::mechanism::augen_balance) at the same position.
//!
//! Returns `None` outside card play, in Null and Ouvert games, when the seat
//! is not to lead a fresh trick (also within a trick) and for inconsistent
//! views.

use skat_core::{CardSet, GameType, Phase, PlayerView};

use crate::mechanism::hall;
use crate::sampling::{Place, constraints};

/// The Augen thresholds per side: 31 (Schneider-free), 61 (won) and 90
/// (Schneider).
pub const THRESHOLDS: [u8; 3] = [31, 61, 90];

/// Whether a threshold is decided by the counting bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Settled {
    /// Every compatible outcome reaches it.
    Reached,
    /// No compatible outcome reaches it.
    Missed,
    /// Some outcomes reach it, some do not.
    Open,
}

/// Final Augen range of one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AugenRange {
    /// Proven Augen: won tricks, plus the known own discard for the declarer.
    pub proven: u8,
    /// Smallest possible final Augen.
    pub min: u8,
    /// Largest possible final Augen.
    pub max: u8,
    /// Status for 31, 61 and 90 ([`THRESHOLDS`]).
    pub settled: [Settled; 3],
}

impl AugenRange {
    fn new(proven: u8, min: u8, max: u8) -> Self {
        let settled = THRESHOLDS.map(|t| {
            if min >= t {
                Settled::Reached
            } else if max < t {
                Settled::Missed
            } else {
                Settled::Open
            }
        });
        AugenRange {
            proven,
            min,
            max,
            settled,
        }
    }
}

/// The counting bound for both sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AugenTarget {
    /// The declarer's side.
    pub declarer: AugenRange,
    /// The defenders.
    pub defenders: AugenRange,
}

/// Reachable final Augen of both sides before the viewing seat's lead; a
/// counting bound, not a forecast (see the module docs).
pub fn augen_target(view: &PlayerView) -> Option<AugenTarget> {
    let contract = view.contract?;
    let declarer = view.declarer?;
    if view.phase != Phase::Spiel
        || contract.ouvert
        || contract.game == GameType::Null
        || view.current_seat != Some(view.seat)
        || !view.current_trick.is_empty()
        || view.hand.is_empty()
    {
        return None;
    }
    let (mut won_d, mut won_f) = (0u8, 0u8);
    for trick in &view.tricks {
        if trick.winner == declarer {
            won_d += trick.augen();
        } else {
            won_f += trick.augen();
        }
    }
    let known_skat = (view.seat == declarer && !contract.hand)
        .then_some(view.own_skat)
        .flatten();
    let (_, unseen, mut slots) = constraints(view).ok()?;
    if !hall(&slots, unseen) {
        return None;
    }
    let (proven, skat_min) = if let Some(skat) = known_skat {
        (won_d + skat.augen(), skat.augen())
    } else {
        let slot = slots.iter().position(|s| s.place == Place::Skat)?;
        if slots[slot].size != 2 {
            return None;
        }
        slots[slot].size = 0;
        let cards: Vec<_> = unseen.iter().collect();
        let mut min = u8::MAX;
        for (i, &first) in cards.iter().enumerate() {
            for &second in &cards[i + 1..] {
                let pair = CardSet::single(first) | CardSet::single(second);
                if hall(&slots, unseen - pair) {
                    min = min.min(pair.augen());
                }
            }
        }
        if min == u8::MAX {
            return None;
        }
        (won_d, min)
    };
    let total = 120u8.checked_sub(won_d + won_f)?;
    let defenders_max = total.checked_sub(skat_min)?;
    Some(AugenTarget {
        declarer: AugenRange::new(proven, won_d + skat_min, 120 - won_f),
        defenders: AugenRange::new(won_f, won_f, won_f + defenders_max),
    })
}
