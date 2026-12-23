// SPDX-License-Identifier: EUPL-1.2

//! Bidding advice on the learner's own ten cards (#731, D-80): the bid limit,
//! the game, Hand or pickup, the named losers and one reason tied to the
//! cards. Everything is read off one [`HandPlan`] of `skat-analysis`; this
//! module only picks and labels. It returns no texts.
//!
//! The plan rests on the learner's permitted view: the Skat and the other
//! hands are sampled, never known, so the advice names no hidden card.

use skat_analysis::hand_plan::{HandPlan, PlanStatus};
use skat_analysis::series_odds::{self, Chance};
use skat_core::{CardSet, GameType, Seat, Spitzen, Suit};

use crate::series::{SeriesAdvice, Standing, reason as series_reason};

pub use skat_analysis::hand_plan::{CLOSE_MARGIN, LIMIT_SHARE, WEAK_WIN_CHANCE};

/// Why Hand or pickup, tied to the own cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HandReason {
    /// Hand: the Skat adds (almost) nothing over the sampled Skats.
    HandEnough,
    /// Hand: the hand wins clearly more often than with pickup (the two
    /// discarded cards' Augen or the Spitzen shift decide).
    HandBetter,
    /// Pickup: a suit gap among the losers that the Skat often fills.
    PickupGap(Suit),
    /// Pickup: the Skat helps although no single suit is named.
    PickupHelps,
}

/// The other option when two are close.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Close {
    /// Its game.
    pub game: GameType,
    /// It plays Hand.
    pub hand: bool,
    /// Its sampled win chance in percent.
    pub win_percent: u8,
}

/// Advice for the bidding phase, plain data for the frontend to word.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BiddingAdvice {
    /// The learner's seat.
    pub seat: Seat,
    /// The game to play.
    pub game: GameType,
    /// Play Hand (otherwise pick up the Skat).
    pub hand: bool,
    /// Highest bid.
    pub limit: u16,
    /// Spitzen of the own ten cards (`None` for Null); the Skat can change them.
    pub spitzen: Option<Spitzen>,
    /// Own Trumpf of the game.
    pub trumpf: u8,
    /// Own cards that win a trick (bit set of cards).
    pub standing: CardSet,
    /// The named losers (Null: the cards that could be forced to win a trick).
    pub losers: CardSet,
    /// The reason for Hand or pickup.
    pub reason: HandReason,
    /// Sampled win chance of the advised option in percent.
    pub win_percent: u8,
    /// Sampled win chance of the same game in the other mode in percent.
    pub other_mode_percent: Option<u8>,
    /// The best option is weak: it wins less often than [`WEAK_WIN_CHANCE`].
    pub weak: bool,
    /// The best two options are within [`CLOSE_MARGIN`] points.
    pub close: Option<Close>,
    /// Plain card counting and the sampled games point to a different game
    /// or mode (the test of #731 counts these).
    pub counting_differs: bool,
    /// Not every planned distribution finished.
    pub partial: bool,
    /// Distributions the figures rest on.
    pub samples: u32,
    /// Set when the series standing changes the advice (#778): the advised
    /// option is the one with the best chance of finishing first, not the best
    /// single game. `None` in a free series, in practice and when the single
    /// game's best option is also the best for first place.
    pub series: Option<SeriesAdvice>,
}

fn percent(chance: f64) -> u8 {
    (chance * 100.0).round().clamp(0.0, 100.0) as u8
}

/// The advice for `plan` as a single game; `None` if no distribution finished.
pub fn advise(plan: &HandPlan) -> Option<BiddingAdvice> {
    advise_in_series(plan, None)
}

/// The advice for `plan` in a fixed-length series: the options are ranked by
/// the probability of finishing first (`docs/series-objective.md`) and the
/// result differs from [`advise`] exactly where that ranking differs.
/// `None` for `standing` is the single-game advice.
pub fn advise_in_series(plan: &HandPlan, standing: Option<&Standing>) -> Option<BiddingAdvice> {
    let single = plan.recommendation()?;
    let Some(standing) = standing else {
        return Some(build(plan, &single, None));
    };
    let ranked = plan.ranked();
    let options: Vec<&[skat_analysis::series_odds::Change]> = ranked
        .iter()
        .map(|(game, m)| plan.candidate(*game).map_or(&[][..], |c| c.changes(m.hand)))
        .collect();
    let (index, chances) = series_odds::pick(standing, &options, 0);
    if index == 0 {
        return Some(build(plan, &single, None));
    }
    let rec = plan.recommendation_at(index)?;
    let series = SeriesAdvice {
        gap: standing.gap(),
        games_left: standing.after + 1,
        chance: Chance::of(chances[index]),
        reason: series_reason(
            standing.gap(),
            percent(rec.estimate.win_chance),
            percent(single.estimate.win_chance),
        ),
        single_win_percent: percent(single.estimate.win_chance),
    };
    Some(build(plan, &rec, Some(series)))
}

fn build(
    plan: &HandPlan,
    rec: &skat_analysis::hand_plan::Recommendation,
    series: Option<SeriesAdvice>,
) -> BiddingAdvice {
    let rec = *rec;
    let candidate = plan
        .candidate(rec.game)
        .expect("a recommendation names an evaluated candidate");
    let reason = reason(candidate.losers, &rec);
    BiddingAdvice {
        seat: plan.seat,
        game: rec.game,
        hand: rec.hand,
        limit: rec.limit,
        spitzen: candidate.spitzen,
        trumpf: candidate.trumpf.len() as u8,
        standing: candidate.standing,
        losers: candidate.losers,
        reason,
        win_percent: percent(rec.estimate.win_chance),
        other_mode_percent: rec.other_mode.map(|m| percent(m.win_chance)),
        weak: rec.weak,
        close: rec
            .runner_up
            .filter(|_| rec.close)
            .map(|(game, hand, m)| Close {
                game,
                hand,
                win_percent: percent(m.win_chance),
            }),
        counting_differs: plan.rule_disagrees(&rec),
        partial: plan.status == PlanStatus::Partial,
        samples: rec.estimate.samples,
        series,
    }
}

fn reason(losers: CardSet, rec: &skat_analysis::hand_plan::Recommendation) -> HandReason {
    let other = rec.other_mode.map(|m| m.win_chance);
    let gap = Suit::ALL
        .into_iter()
        .map(|s| (s, (losers & s.cards()).len()))
        .filter(|&(_, n)| n > 0)
        .max_by_key(|&(_, n)| n)
        .map(|(s, _)| s);
    if rec.hand {
        match other {
            Some(p) if rec.estimate.win_chance - p >= CLOSE_CHANCE => HandReason::HandBetter,
            _ => HandReason::HandEnough,
        }
    } else {
        match gap {
            Some(s) if rec.game != GameType::Null => HandReason::PickupGap(s),
            _ => HandReason::PickupHelps,
        }
    }
}

/// Win chances closer than this count as the same for the Hand reason.
const CLOSE_CHANCE: f64 = 0.05;
