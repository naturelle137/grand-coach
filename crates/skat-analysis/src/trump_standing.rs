// SPDX-License-Identifier: EUPL-1.2

//! Exact bounds for unseen higher Trumpf above an own Trumpf before a lead.

use skat_core::{Action, Card, GameType, Phase, PlayerView};

use crate::standing::{Standing, bounds};

/// Unseen Trumpf above the own legal Trumpf `card` in the Bube and suit order
/// and their exact count in the other two hands, from the permitted view only.
/// Hand sizes, proven voids, the own discard and the known or unknown Skat
/// decide. This does not recommend a play.
///
/// Returns `None` unless the viewing seat is to lead a trick in non-Ouvert
/// Farbspiel or Grand and `card` is a legal own Trumpf, and for inconsistent
/// views.
pub fn outstanding_higher_trump(view: &PlayerView, card: Card) -> Option<Standing> {
    let contract = view.contract?;
    let game = contract.game;
    if view.phase != Phase::Spiel
        || contract.ouvert
        || game == GameType::Null
        || !game.is_trump(card)
        || view.current_seat != Some(view.seat)
        || !view.current_trick.is_empty()
        || !view.hand.contains(card)
        || !view.legal_actions.contains(&Action::Play(card))
    {
        return None;
    }
    bounds(view, card)
}
