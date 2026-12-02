// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for two families that otherwise end after a few
//! catalogue cases (#639). Each generator draws a legal deal from a seed,
//! plays every card with the deterministic baseline opponent and returns the
//! permitted view of the seat that decides, the family question and the
//! family, as a [`FreshPosition`]. Contract: `docs/practice-catalogue.md`.
//!
//! * [`trick_safety_position`]: in a non-Ouvert Farbspiel or Grand the
//!   declarer leads or plays second and names a legal own card and a way of
//!   beating it; can a later defender still beat it
//!   ([`PracticeFamily::TrickSafety`]); answers *absent*, *possible*,
//!   *certain* from the exact [`trick_safety`].
//! * [`partner_lead_position`]: a defender of a non-Ouvert Farbspiel or Grand
//!   leads a fresh trick and names a legal card; can the partner take the
//!   trick ([`PracticeFamily::PartnerLead`]); from the exact
//!   [`partner_takes`].
//!
//! A position is only returned when that shared analysis supports the
//! question (the function that gives the feedback). Each generator tries at
//! most [`ATTEMPTS`] deals (`seed`, `seed + 1`, ...) and returns `None` when
//! none yields a position; nothing is guessed. The same seed always gives the
//! same position. Only the acting seat's permitted view, the question and the
//! family are returned: no answer, seed or hidden card. No session, history or
//! catalogue format is touched.

use crate::practice_catalogue::{PracticeFamily, PracticePosition, SafetyAspect};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::partner_takes::partner_takes;
use skat_analysis::trick_safety::trick_safety;
use skat_core::{Action, Card, Game, GameType, Phase, PlayerView, RuleConfig};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// The moves of a deal played by the baseline opponent on every seat, as
/// `(view, candidate)` pairs offered by `pick`.
fn candidates<T>(seed: u64, pick: impl Fn(&PlayerView) -> Vec<T>) -> Option<Vec<(PlayerView, T)>> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.phase == Phase::Spiel && view.current_seat == Some(seat) {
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

/// A non-Ouvert Farbspiel or Grand contract.
fn suit_or_grand(view: &PlayerView) -> bool {
    view.contract
        .is_some_and(|c| !c.ouvert && c.game != GameType::Null)
}

/// Draw a deal from `seed` and return a moment the declarer of a Farbspiel or
/// Grand leads or plays second and names a legal card and a way of beating
/// it whose question has an answer; the seed picks the moment, card and way.
/// Family [`PracticeFamily::TrickSafety`]. `None` when no attempt yields one.
pub fn trick_safety_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| safety_from_deal(seed.wrapping_add(i)))
}

fn safety_from_deal(seed: u64) -> Option<FreshPosition> {
    const ASPECTS: [SafetyAspect; 3] = [
        SafetyAspect::Any,
        SafetyAspect::Higher,
        SafetyAspect::Trumping,
    ];
    let found = candidates(seed, |view| {
        if !suit_or_grand(view)
            || view.declarer != Some(view.seat)
            || view.current_trick.len() > 1
            || view.declarer_cards.is_some()
        {
            return Vec::new();
        }
        let cards: Vec<Card> = view
            .legal_actions
            .iter()
            .filter_map(|&a| match a {
                Action::Play(card) => trick_safety(view, card).map(|_| card),
                _ => None,
            })
            .collect();
        cards
            .into_iter()
            .flat_map(|card| ASPECTS.map(|aspect| (card, aspect)))
            .collect()
    })?;
    let (view, (card, aspect)) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_trick_safety(view, card, aspect),
        PracticeFamily::TrickSafety,
    ))
}

/// Draw a deal from `seed` and return a moment a defender of a Farbspiel or
/// Grand leads a fresh trick and names a legal card whose partner-lead
/// question has an answer; the seed picks the moment and card. Family
/// [`PracticeFamily::PartnerLead`]. `None` when no attempt yields one.
pub fn partner_lead_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| lead_from_deal(seed.wrapping_add(i)))
}

fn lead_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if !suit_or_grand(view)
            || view.declarer.is_none_or(|d| d == view.seat)
            || !view.current_trick.is_empty()
            || view.declarer_cards.is_some()
        {
            return Vec::new();
        }
        view.legal_actions
            .iter()
            .filter_map(|&a| match a {
                Action::Play(card) => partner_takes(view, card).map(|_| card),
                _ => None,
            })
            .collect()
    })?;
    let (view, card) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_partner_lead(view, card),
        PracticeFamily::PartnerLead,
    ))
}
