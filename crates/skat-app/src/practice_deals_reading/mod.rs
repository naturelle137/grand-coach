// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for two reading families that otherwise end after a
//! few catalogue cases (#638). Each generator draws a legal deal from a seed,
//! lets the deterministic baseline opponent play every card and returns the
//! permitted view of a leading seat, the family question and the family, as a
//! [`FreshPosition`]. Contract: `docs/practice-catalogue.md`.
//!
//! * [`trick_news_position`]: a leader after at least one completed trick of
//!   a non-Ouvert Farbspiel or Grand is asked how many other seats the last
//!   trick newly proved something about ([`PracticeFamily::TrickNews`]); the
//!   answer is the exact [`trick_news`].
//! * [`follow_suit_position`]: a leader of a non-Ouvert Farbspiel or Grand is
//!   asked whether a named other seat can still follow a named side suit
//!   ([`PracticeFamily::FollowSuit`]); the answer is the exact
//!   [`can_follow`].
//!
//! A position is only returned when that shared analysis supports the
//! question (the function that gives the feedback). Each generator tries at
//! most [`ATTEMPTS`] deals (`seed`, `seed + 1`, ...) and returns `None` when
//! none yields a position; nothing is guessed. Among the supported moments of
//! a deal the seed picks one, so the same seed always gives the same
//! position. Only the acting seat's permitted view, the question and the
//! family are returned: no answer, seed or hidden card. No session, history or
//! catalogue format is touched.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::following::can_follow;
use skat_analysis::trick_news::trick_news;
use skat_core::{Game, Phase, PlayerView, RuleConfig, Seat, Suit};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// Every moment of the deal drawn from `seed` at which the seat to move leads
/// a trick, as `(view, candidate)` pairs chosen by `pick`; the baseline
/// opponent plays every card.
fn candidates<T>(seed: u64, pick: impl Fn(&PlayerView) -> Vec<T>) -> Option<Vec<(PlayerView, T)>> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.phase == Phase::Spiel && view.current_trick.is_empty() {
            for t in pick(&view) {
                found.push((view.clone(), t));
            }
        }
        game.apply(BaselineOpponent.decide(&view)?).ok()?;
    }
    Some(found)
}

/// The seed picks one candidate of the deal.
fn choose<T>(seed: u64, mut found: Vec<(PlayerView, T)>) -> Option<(PlayerView, T)> {
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    Some(found.swap_remove(usize::try_from(seed % n).ok()?))
}

/// Draw a deal from `seed` and return a moment a leader is asked what the
/// last completed trick newly proved; the seed picks the moment. Family
/// [`PracticeFamily::TrickNews`]. `None` when no attempt yields one.
pub fn trick_news_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| news_from_deal(seed.wrapping_add(i)))
}

fn news_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if trick_news(view).is_some() {
            vec![view.tricks.len()]
        } else {
            Vec::new()
        }
    })?;
    let (view, completed) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_trick_news(view, u8::try_from(completed).ok()?),
        PracticeFamily::TrickNews,
    ))
}

/// Draw a deal from `seed` and return a moment a leader is asked whether a
/// named other seat can still follow a named side suit; the seed picks the
/// moment, suit and seat. Family [`PracticeFamily::FollowSuit`]. `None` when
/// no attempt yields one.
pub fn follow_suit_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| follow_from_deal(seed.wrapping_add(i)))
}

fn follow_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if view.current_seat != Some(view.seat) {
            return Vec::new();
        }
        Suit::ALL
            .iter()
            .filter_map(|&suit| can_follow(view, suit))
            .flat_map(|f| f.seats.map(|(seat, _)| (f.suit, seat)))
            .collect::<Vec<(Suit, Seat)>>()
    })?;
    let (view, (suit, seat)) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_follow_suit(view, suit, seat),
        PracticeFamily::FollowSuit,
    ))
}
