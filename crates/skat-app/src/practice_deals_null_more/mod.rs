// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for two Null families that otherwise end after a
//! few catalogue cases (#636). Each generator draws a legal deal from a seed,
//! lets the first bidder play a Null Hand (the Skat stays unknown), plays
//! every card with the deterministic baseline opponent and returns the
//! permitted view of the seat that decides, the family question and the
//! family, as a [`FreshPosition`]. Contract: `docs/practice-catalogue.md`.
//!
//! * [`null_stay_under_position`]: a defender of a non-Ouvert Null plays
//!   before the declarer and names a legal card; can the declarer still stay
//!   under ([`PracticeFamily::NullDefender`]); answers *absent*, *possible*,
//!   *certain* from the exact [`null_stay_under`].
//! * [`null_exposure_position`]: the non-Ouvert Null declarer is about to
//!   lead and names a held suit; can a defender hold an unseen card lower
//!   than every own card of it ([`PracticeFamily::NullExposure`]); from the
//!   exact [`null_low_lead_exposure`].
//!
//! A position is only returned when that shared analysis supports the
//! question (the function that gives the feedback). Each generator tries at
//! most [`ATTEMPTS`] deals (`seed`, `seed + 1`, ...) and returns `None` when
//! none yields a position; nothing is guessed. The same seed always gives the
//! same position. Only the acting seat's permitted view, the question and the
//! family are returned: no answer, seed or hidden card. No session, history or
//! catalogue format is touched.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use crate::practice_deals::FreshPosition;
use crate::practice_deals_null::bid;
use skat_ai::BaselineOpponent;
use skat_analysis::mechanism::null_stay_under;
use skat_analysis::null_exposure::null_low_lead_exposure;
use skat_core::{Action, Announcement, Game, GameType, Phase, PlayerView, RuleConfig, Seat};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// The moves a Null Hand deal offers, as `(view, candidate)` pairs chosen by
/// `pick`; the seed names the declarer's seat and the baseline opponent plays
/// every card.
fn candidates<T>(seed: u64, pick: impl Fn(&PlayerView) -> Vec<T>) -> Option<Vec<(PlayerView, T)>> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let target = Seat::from_index(usize::try_from(seed % 3).ok()?);
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let action = match view.phase {
            Phase::Reizen if seat == target => bid(&view.legal_actions)?,
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(Announcement::plain(GameType::Null)),
            _ => {
                let non_ouvert = view
                    .contract
                    .is_some_and(|c| c.game == GameType::Null && !c.ouvert);
                if non_ouvert && view.phase == Phase::Spiel && view.current_seat == Some(seat) {
                    for t in pick(&view) {
                        found.push((view.clone(), t));
                    }
                }
                BaselineOpponent.decide(&view)?
            }
        };
        game.apply(action).ok()?;
    }
    Some(found)
}

/// The seed picks one candidate of the deal.
fn choose<T>(seed: u64, mut found: Vec<(PlayerView, T)>) -> Option<(PlayerView, T)> {
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    Some(found.swap_remove(usize::try_from((seed / 3) % n).ok()?))
}

/// Draw a deal from `seed` and return a moment a defender of a Null Hand,
/// playing before the declarer, names a legal card whose stay-under question
/// has an answer; the seed picks the moment and card. Family
/// [`PracticeFamily::NullDefender`]. `None` when no attempt yields one.
pub fn null_stay_under_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| stay_from_deal(seed.wrapping_add(i)))
}

fn stay_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if view.declarer == Some(view.seat) || view.declarer_cards.is_some() {
            return Vec::new();
        }
        view.legal_actions
            .iter()
            .filter_map(|&a| match a {
                Action::Play(card) => null_stay_under(view, card).map(|_| card),
                _ => None,
            })
            .collect()
    })?;
    let (view, card) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_null_stay(view, card),
        PracticeFamily::NullDefender,
    ))
}

/// Draw a deal from `seed` and return a moment the declarer of a Null Hand
/// is about to lead a trick and names a held suit whose exposure question has
/// an answer; the seed picks the moment and suit. Family
/// [`PracticeFamily::NullExposure`]. `None` when no attempt yields one.
pub fn null_exposure_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| exposure_from_deal(seed.wrapping_add(i)))
}

fn exposure_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if view.declarer != Some(view.seat) || !view.current_trick.is_empty() {
            return Vec::new();
        }
        null_low_lead_exposure(view)
            .map(|v| v.into_iter().map(|e| e.suit).collect())
            .unwrap_or_default()
    })?;
    let (view, suit) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_null_exposure(view, suit),
        PracticeFamily::NullExposure,
    ))
}
