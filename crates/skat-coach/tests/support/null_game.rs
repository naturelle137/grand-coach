// SPDX-License-Identifier: EUPL-1.2

//! Seeded Null and Null Ouvert games of hands the rules of thumb play as Null.

use skat_analysis::{hand::null_risks, policy};
use skat_core::{Action, Announcement, Game, GameType, Phase, RuleConfig, Seat};

/// A Null of a hand the rules of thumb would play: the first seat with at most
/// one unsafe suit declares; `None` if the deal has none.
pub fn null_game(seed: u64) -> Option<(Game, Seat, bool)> {
    let start = Game::new(seed, RuleConfig::default());
    let declarer = Seat::ALL
        .into_iter()
        .find(|&s| null_risks(start.view(s).hand) <= 1)?;
    let ouvert = seed % 2 == 1;
    let mut game = start;
    while game.view(declarer).phase != Phase::Spiel {
        let seat = game.current_seat()?;
        let view = game.view(seat);
        let action = match view.phase {
            Phase::Reizen if seat == declarer => *view
                .legal_actions
                .iter()
                .find(|a| **a != Action::Pass)
                .unwrap_or(&Action::Pass),
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => Action::Discard(policy::discard_for(GameType::Null, view.hand)),
            Phase::Ansage => Action::Announce(Announcement {
                ouvert,
                ..Announcement::plain(GameType::Null)
            }),
            _ => view.legal_actions[0],
        };
        game.apply(action).ok()?;
        if game.view(declarer).declarer.is_some_and(|d| d != declarer) {
            return None;
        }
    }
    Some((game, declarer, ouvert))
}
