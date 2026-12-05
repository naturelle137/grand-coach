// SPDX-License-Identifier: EUPL-1.2

//! Exact bounds for unseen higher side-suit cards in the other hands.

use skat_core::{Card, CardSet, GameType, Phase, PlayerView};

use crate::mechanism::hall;
use crate::sampling::{Place, constraints};

/// Unseen higher cards and their exact combined count in the other hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Standing {
    /// Higher cards unseen by the viewing seat, including an unknown Skat.
    pub unseen: CardSet,
    /// Smallest possible number in the other two hands.
    pub min: u8,
    /// Largest possible number in the other two hands.
    pub max: u8,
    /// No higher card can be held by either other seat.
    pub none_above: bool,
}

/// Bounds from the permitted view only; this does not recommend a play.
/// Returns `None` outside card play, for unsupported cards or inconsistent views.
pub fn outstanding_higher(view: &PlayerView, card: Card) -> Option<Standing> {
    let contract = view.contract?;
    let game = contract.game;
    if view.phase != Phase::Spiel
        || contract.ouvert
        || game == GameType::Null
        || game.is_trump(card)
        || !view.hand.contains(card)
    {
        return None;
    }
    bounds(view, card)
}

/// Shared bounds for the unseen cards that beat `card` when it is led; the
/// callers have already checked the position and the card.
pub(crate) fn bounds(view: &PlayerView, card: Card) -> Option<Standing> {
    let game = view.contract?.game;
    count_bounds(view, |unseen| {
        (unseen & game.cards_of(game.follow(card)))
            .iter()
            .filter(|&other| game.beats(other, card, card))
            .collect()
    })
}

/// Bounds for the subset `pick` selects from the unseen cards, counted in the
/// two other hands (the unknown Skat is enumerated).
pub(crate) fn count_bounds(
    view: &PlayerView,
    pick: impl FnOnce(CardSet) -> CardSet,
) -> Option<Standing> {
    let (_, unseen, mut slots) = constraints(view).ok()?;
    if !hall(&slots, unseen) {
        return None;
    }
    let higher = pick(unseen);
    let total = higher.len() as u8;
    let Some(skat) = slots.iter().position(|slot| slot.place == Place::Skat) else {
        return Some(Standing {
            unseen: higher,
            min: total,
            max: total,
            none_above: total == 0,
        });
    };
    if slots[skat].size != 2 {
        return None;
    }
    slots[skat].size = 0;
    let cards: Vec<_> = unseen.iter().collect();
    let mut min = total;
    let mut max = 0;
    for (i, &first) in cards.iter().enumerate() {
        for &second in &cards[i + 1..] {
            let pair = CardSet::single(first) | CardSet::single(second);
            if hall(&slots, unseen - pair) {
                let in_hands = total - (higher & pair).len() as u8;
                min = min.min(in_hands);
                max = max.max(in_hands);
            }
        }
    }
    Some(Standing {
        unseen: higher,
        min,
        max,
        none_above: max == 0,
    })
}
