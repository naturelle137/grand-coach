// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for two families that otherwise end after a few
//! catalogue cases (#640): reachable Augen targets (#612) and the defender's
//! Trumpf ranges (#610). Each generator draws a legal deal from a seed,
//! plays it with the deterministic baseline opponent on every seat and
//! returns the permitted view of the acting seat at a lead, the family
//! question and the family, as a [`FreshPosition`]. Contract:
//! `docs/practice-catalogue.md`.
//!
//! * [`augen_target_position`]: any seat leads a fresh trick of a non-Ouvert
//!   Farbspiel or Grand; the question names a side and a threshold (31, 61
//!   or 90) ([`PracticeFamily::AugenTarget`]).
//! * [`trumpf_range_position`]: a defender leads an empty trick of a
//!   non-Ouvert Farbspiel or Grand; the question names the declarer or the
//!   other defender and the smallest or largest Trumpf count
//!   ([`PracticeFamily::TrumpfRange`]).
//!
//! A position is only returned when the shared analysis supports the
//! question (the feedback evidence exists; it is the same derivation that
//! gives the answer). Each generator tries at most [`ATTEMPTS`] deals
//! (`seed`, `seed + 1`, ...) and returns `None` when none yields a position;
//! nothing is guessed. Among the supported moments and questions of a deal
//! the seed picks one. The same seed always gives the same position. Only
//! the acting seat's permitted view, the question and the family are
//! returned: no answer, seed or hidden card. No session, history or
//! catalogue format is touched.

use crate::practice_catalogue::{
    PracticeFamily, PracticeFeedback, PracticePosition, RangeBound, RangeSeat, TargetSide,
};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::augen_target::THRESHOLDS;
use skat_core::{Game, GameType, Phase, PlayerView, RuleConfig, Seat};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// Every supported position the deal offers, as built by `make` for each
/// view; the baseline opponent plays every seat.
fn candidates(
    seed: u64,
    make: impl Fn(&PlayerView) -> Vec<PracticePosition>,
    supported: impl Fn(&PracticePosition) -> bool,
) -> Option<PracticePosition> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let fresh_lead = view.phase == Phase::Spiel
            && view.current_seat == Some(view.seat)
            && view.current_trick.is_empty()
            && view
                .contract
                .is_some_and(|c| c.game != GameType::Null && !c.ouvert);
        if fresh_lead {
            found.extend(make(&view).into_iter().filter(|p| supported(p)));
        }
        let action = BaselineOpponent.decide(&view)?;
        game.apply(action).ok()?;
    }
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    Some(found.swap_remove(usize::try_from(seed % n).ok()?))
}

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]) and
/// return a moment a seat leads a fresh trick, with a side and a threshold
/// as the question: is it already reached, still open or out of reach.
/// Family [`PracticeFamily::AugenTarget`]. `None` when no attempt yields one.
pub fn augen_target_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| augen_from_deal(seed.wrapping_add(i)))
}

fn augen_from_deal(seed: u64) -> Option<FreshPosition> {
    let p = candidates(
        seed,
        |view| {
            [TargetSide::Declarer, TargetSide::Defenders]
                .into_iter()
                .flat_map(|side| THRESHOLDS.map(|t| (side, t)))
                .map(|(side, t)| PracticePosition::live_augen_target(view.clone(), side, t))
                .collect()
        },
        |p| {
            matches!(
                p.feedback(),
                PracticeFeedback::AugenTarget { range: Some(_), .. }
            )
        },
    )?;
    Some(FreshPosition::new(p, PracticeFamily::AugenTarget))
}

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]) and
/// return a moment a defender leads an empty trick, with the declarer or the
/// other defender and a bound as the question: the fewest or most Trumpf
/// that seat can hold. Family [`PracticeFamily::TrumpfRange`]. `None` when
/// no attempt yields one.
pub fn trumpf_range_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| range_from_deal(seed.wrapping_add(i)))
}

fn range_from_deal(seed: u64) -> Option<FreshPosition> {
    let p = candidates(
        seed,
        |view| {
            let Some(declarer) = view.declarer.filter(|&d| d != view.seat) else {
                return Vec::new();
            };
            let partner = Seat::ALL
                .into_iter()
                .find(|&s| s != declarer && s != view.seat);
            let seats = [
                Some((RangeSeat::Declarer, declarer)),
                partner.map(|s| (RangeSeat::Partner, s)),
            ];
            seats
                .into_iter()
                .flatten()
                .flat_map(|w| [RangeBound::Smallest, RangeBound::Largest].map(|b| (w, b)))
                .map(|((whose, seat), b)| {
                    PracticePosition::live_trumpf_range(view.clone(), whose, seat, b)
                })
                .collect()
        },
        |p| {
            matches!(
                p.feedback(),
                PracticeFeedback::TrumpfRange {
                    evidence: Some(_),
                    ..
                }
            )
        },
    )?;
    Some(FreshPosition::new(p, PracticeFamily::TrumpfRange))
}
