// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for the public-reading family, which otherwise ends
//! after four catalogue cases (#637). Each generator draws a legal deal from a
//! seed, plays it with the deterministic baseline opponent on every seat and
//! returns the permitted view of a seat before a lead, the family question and
//! the family, as a [`FreshPosition`]. Contract: `docs/practice-catalogue.md`.
//!
//! * [`public_following_position`]: a named side suit and seat; can that seat
//!   still follow, from public cards alone (absent, possible, certain from
//!   the exact [`public_following`]).
//! * [`sharpened_position`]: the same question, but only where the viewer's
//!   own cards change at least one seat's answer
//!   ([`sharpened_by_own_cards`]); the asked seat is one of those seats.
//!
//! Both return [`PracticeFamily::PublicReading`]. A position is only returned
//! when the shared analysis supports the question (the functions that give
//! the feedback). Each generator tries at most [`ATTEMPTS`] deals (`seed`,
//! `seed + 1`, ...) and returns `None` when none yields a position; nothing is
//! guessed. The same seed always gives the same position. Only the acting
//! seat's permitted view, the question and the family are returned: no answer,
//! seed or hidden card. No session, history or catalogue format is touched.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::public_reading::{public_following, sharpened_by_own_cards};
use skat_core::{Game, PlayerView, RuleConfig, Seat, Suit};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// Every `(view, suit, seat)` of the deal at a lead that `pick` accepts; the
/// baseline opponent plays every seat.
fn candidates(
    seed: u64,
    pick: impl Fn(&PlayerView, Suit) -> Vec<Seat>,
) -> Option<Vec<(PlayerView, Suit, Seat)>> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.current_seat == Some(seat) && view.current_trick.is_empty() {
            for suit in Suit::ALL {
                for asked in pick(&view, suit) {
                    found.push((view.clone(), suit, asked));
                }
            }
        }
        let action = BaselineOpponent.decide(&view)?;
        game.apply(action).ok()?;
    }
    Some(found)
}

/// The seed picks one candidate of the deal.
fn choose(seed: u64, mut found: Vec<(PlayerView, Suit, Seat)>) -> Option<FreshPosition> {
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    let (view, suit, seat) = found.swap_remove(usize::try_from(seed % n).ok()?);
    Some(FreshPosition::new(
        PracticePosition::live_public_reading(view, suit, seat),
        PracticeFamily::PublicReading,
    ))
}

/// Draw a deal from `seed` and return a moment before a lead in a non-Ouvert
/// Farbspiel or Grand with a side suit and a seat whose public following
/// status has an answer; the seed picks the moment, suit and seat. Family
/// [`PracticeFamily::PublicReading`]. `None` when no attempt yields one.
pub fn public_following_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| {
        let seed = seed.wrapping_add(i);
        choose(
            seed,
            candidates(seed, |view, suit| {
                if public_following(view, suit).is_some() {
                    Seat::ALL.to_vec()
                } else {
                    Vec::new()
                }
            })?,
        )
    })
}

/// Like [`public_following_position`], but only a moment where the viewer's
/// own cards change the answer of the asked seat. Family
/// [`PracticeFamily::PublicReading`]. `None` when no attempt yields one.
pub fn sharpened_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| {
        let seed = seed.wrapping_add(i);
        choose(
            seed,
            candidates(seed, |view, suit| {
                public_following(view, suit)
                    .and_then(|_| sharpened_by_own_cards(view, suit))
                    .map(|s| {
                        Seat::ALL
                            .into_iter()
                            .filter(|seat| s.sharpened[seat.index()])
                            .collect()
                    })
                    .unwrap_or_default()
            })?,
        )
    })
}
