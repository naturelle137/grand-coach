// SPDX-License-Identifier: EUPL-1.2

//! What the series-aware bidding and declaration advice (#778) tells the
//! learner beyond the single game: the standing, the games left, why the
//! advice differs from the single game and how good the chance of finishing
//! first is. Plain data; the frontend words it.

pub use skat_analysis::series_odds::{Chance, Gap, Standing};

/// Why the series standing changes the single-game advice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SeriesReason {
    /// The advised option wins less often but is the better bet for first
    /// place: the deficit cannot be made up with the safer line.
    Risk,
    /// The advised option wins more often: with the lead the safer line is
    /// enough and the riskier one only puts first place at stake.
    Safety,
}

/// The series standing behind advice that differs from the single game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SeriesAdvice {
    /// Gap to first place (behind) or to the runner-up (ahead).
    pub gap: Gap,
    /// Games left, the game in progress included.
    pub games_left: u32,
    /// The chance of finishing first with the advised option.
    pub chance: Chance,
    /// Why the advice differs.
    pub reason: SeriesReason,
    /// Sampled win chance in percent of the option the single game would
    /// have advised.
    pub single_win_percent: u8,
}

/// Why the advised option differs from the single-game choice, from the
/// standing's gap and the two options' win chances in percent.
pub fn reason(gap: Gap, win_percent: u8, single_win_percent: u8) -> SeriesReason {
    match win_percent.cmp(&single_win_percent) {
        std::cmp::Ordering::Less => SeriesReason::Risk,
        std::cmp::Ordering::Greater => SeriesReason::Safety,
        std::cmp::Ordering::Equal => match gap {
            Gap::Behind(_) => SeriesReason::Risk,
            _ => SeriesReason::Safety,
        },
    }
}
