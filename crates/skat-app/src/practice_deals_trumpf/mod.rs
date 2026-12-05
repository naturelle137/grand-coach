// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for two families that otherwise end after four
//! catalogue cases (#635): the opposing Trumpf left after a lead and the
//! higher Trumpf still out. Each generator draws a legal deal from a seed,
//! plays it with the deterministic baseline opponent on every seat and
//! returns the permitted view of the declarer at a Trumpf lead, the family
//! question and the family, as a [`FreshPosition`]. Contract:
//! `docs/practice-catalogue.md`.
//!
//! * [`trumpf_left_position`]: the declarer of a Farbspiel or Grand leads to
//!   an empty trick and the question names one legal own Trumpf and a bound
//!   (fewest or most opposing Trumpf left after the trick)
//!   ([`PracticeFamily::OpposingTrumpf`]).
//! * [`trump_standing_position`]: the same moment; how many higher Trumpf
//!   than the named own Trumpf can still be in the other two hands
//!   ([`PracticeFamily::TrumpfStanding`]).
//!
//! The position is only returned when the shared analysis supports the
//! question (`trumpf_left`, `outstanding_higher_trump`: the functions that
//! also give the feedback). Each generator tries at most [`ATTEMPTS`] deals
//! (`seed`, `seed + 1`, ...) and returns `None` when none yields a position;
//! nothing is guessed. Among the Trumpf leads of a deal the seed picks the
//! moment, card and bound. The same seed always gives the same position.
//! Only the declarer's permitted view, the question and the family are
//! returned: no answer, seed or hidden card. No session, history or
//! catalogue format is touched.

use crate::practice_catalogue::{PracticeFamily, PracticePosition, TrumpfBound};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::mechanism::trumpf_left;
use skat_analysis::trump_standing::outstanding_higher_trump;
use skat_core::{Action, Card, Game, GameType, Phase, PlayerView, RuleConfig};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// The legal own Trumpf the non-Ouvert Farbspiel or Grand declarer can lead
/// to an empty trick in `view`.
fn trumpf_leads(view: &PlayerView) -> Vec<Card> {
    let suit_or_grand = view
        .contract
        .is_some_and(|c| c.game != GameType::Null && !c.ouvert);
    if !suit_or_grand
        || view.phase != Phase::Spiel
        || view.declarer != Some(view.seat)
        || view.current_seat != Some(view.seat)
        || !view.current_trick.is_empty()
    {
        return Vec::new();
    }
    let game = view.contract.map(|c| c.game);
    view.legal_actions
        .iter()
        .filter_map(|&a| match a {
            Action::Play(card) if game.is_some_and(|g| g.is_trump(card)) => Some(card),
            _ => None,
        })
        .collect()
}

/// The moves a deal offers, as `(view, candidate)` pairs chosen by `pick`;
/// the baseline opponent plays every seat.
fn candidates<T>(seed: u64, pick: impl Fn(&PlayerView) -> Vec<T>) -> Option<Vec<(PlayerView, T)>> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        for t in pick(&view) {
            found.push((view.clone(), t));
        }
        let action = BaselineOpponent.decide(&view)?;
        game.apply(action).ok()?;
    }
    Some(found)
}

/// The seed picks one candidate of the deal.
fn choose<T>(seed: u64, mut found: Vec<(PlayerView, T)>) -> Option<(PlayerView, T)> {
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    Some(found.swap_remove(usize::try_from(seed % n).ok()?))
}

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]) and
/// return a moment the declarer leads an own Trumpf, with that card and a
/// bound (fewest or most) as the question: how many opposing Trumpf can be
/// left in the defenders' hands after the trick. Family
/// [`PracticeFamily::OpposingTrumpf`]. `None` when no attempt yields one.
pub fn trumpf_left_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| left_from_deal(seed.wrapping_add(i)))
}

fn left_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        trumpf_leads(view)
            .into_iter()
            .filter(|&c| trumpf_left(view, c).is_some())
            .flat_map(|c| [(c, TrumpfBound::Fewest), (c, TrumpfBound::Most)])
            .collect()
    })?;
    let (view, (card, bound)) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_opposing(view, card, bound),
        PracticeFamily::OpposingTrumpf,
    ))
}

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]) and
/// return a moment the declarer leads, with one own Trumpf named as the
/// question: how many higher Trumpf can still be in the other two hands.
/// Family [`PracticeFamily::TrumpfStanding`]. `None` when no attempt yields
/// one.
pub fn trump_standing_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| standing_from_deal(seed.wrapping_add(i)))
}

fn standing_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        trumpf_leads(view)
            .into_iter()
            .filter(|&c| outstanding_higher_trump(view, c).is_some())
            .collect()
    })?;
    let (view, card) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_trumpf_standing(view, card),
        PracticeFamily::TrumpfStanding,
    ))
}
