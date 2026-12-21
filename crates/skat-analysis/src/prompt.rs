// SPDX-License-Identifier: EUPL-1.2

//! Exact, permitted-view contrasts between legal cards for live coaching.

use skat_core::{Action, Card, GameType, Phase, PlayerView};

/// A neutral contrast: neither variant ranks the cards strategically.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CardContrast {
    /// One card takes the lead now, the other leaves the current winner ahead.
    Trick {
        /// A legal card that currently takes the lead.
        winning: Card,
        /// A legal card that leaves the current card ahead.
        losing: Card,
        /// The card currently winning.
        current: Card,
        /// Whether no player follows the deciding seat.
        last: bool,
    },
    /// These legal cards add different numbers of Augen to this trick.
    Points {
        /// The legal card with more Augen.
        more: Card,
        /// The legal card with fewer Augen.
        less: Card,
        /// Their exact difference in Augen.
        difference: u8,
    },
}

/// Derive a contrast only from legal cards and the public trick. No hidden
/// ownership, future trick winner or strategic preference is inferred.
pub fn card_contrast(view: &PlayerView) -> Option<CardContrast> {
    if view.phase != Phase::Spiel || view.current_seat != Some(view.seat) {
        return None;
    }
    let game = view.contract?.game;
    let cards: Vec<_> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(card) => Some(*card),
            _ => None,
        })
        .collect();
    if cards.len() < 2 {
        return None;
    }
    if let Some(led) = view.current_trick.led() {
        let current = view
            .current_trick
            .cards
            .iter()
            .flatten()
            .copied()
            .fold(
                led,
                |best, c| if game.beats(c, best, led) { c } else { best },
            );
        let winning = cards.iter().copied().find(|&c| game.beats(c, current, led));
        let losing = cards
            .iter()
            .copied()
            .find(|&c| !game.beats(c, current, led));
        if let (Some(winning), Some(losing)) = (winning, losing) {
            return Some(CardContrast::Trick {
                winning,
                losing,
                current,
                last: view.current_trick.len() == 2,
            });
        }
    }
    // Augen do not determine the result of a Null game.
    if game == GameType::Null {
        return None;
    }
    let more = *cards.iter().max_by_key(|c| c.augen())?;
    let less = *cards.iter().min_by_key(|c| c.augen())?;
    let difference = more.augen() - less.augen();
    (difference > 0).then_some(CardContrast::Points {
        more,
        less,
        difference,
    })
}
