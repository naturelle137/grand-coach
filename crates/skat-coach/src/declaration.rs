// SPDX-License-Identifier: EUPL-1.2

//! Declaration advice at the Ansage (#741): the game to declare, whether to
//! announce Schneider, Schwarz or Ouvert, the game value against the bid
//! (overbid risk) and one reason tied to the declarer's own cards. Everything
//! is read off one [`DeclarationPlan`] of `skat-analysis`; this module only
//! picks and labels, and returns no texts. Losers and standing cards come from
//! the same [`standing_and_losers`] as the bidding advice, so the two advices
//! read as one plan on the same cards.

use skat_analysis::declaration_plan::{DeclarationOption, DeclarationPlan, Shortfall, shortfall};
use skat_analysis::discard_advice::equally_good;
use skat_analysis::hand_plan::{PlanStatus, REAL_CHANCE, WEAK_WIN_CHANCE, standing_and_losers};
use skat_analysis::series_odds::{self, Chance, Change};
use skat_core::{Announcement, Card, CardSet, GameType, Rank, Seat, Spitzen};

use crate::series::{SeriesAdvice, Standing, reason as series_reason};

pub use skat_analysis::hand_plan::CLOSE_MARGIN;

/// Why this game, tied to the own cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DeclarationReason {
    /// Grand: Buben and standing Aces decide.
    Grand {
        /// Buben in the ten cards.
        jacks: u8,
        /// Standing Aces (Aces at the top of their side suit).
        aces: u8,
    },
    /// Suit game: the trump length decides.
    Trumps {
        /// Trumpf in the ten cards, Buben included.
        trumps: u8,
        /// Buben among them.
        jacks: u8,
    },
    /// Null with no card that can be forced to take a trick.
    NullSafe,
    /// Null although some cards could be forced to take a trick.
    NullRisk {
        /// Number of those cards.
        losers: u8,
    },
}

/// A different game, for the comparison.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OtherGame {
    /// What would be announced.
    pub announcement: Announcement,
    /// Lowest game value over the sampled distributions.
    pub value_low: u16,
    /// Highest game value.
    pub value_high: u16,
    /// Sampled win chance in percent.
    pub win_percent: u8,
    /// As good as the advised option: Hand within [`CLOSE_MARGIN`] points,
    /// after a pickup within the paired noise margin.
    pub close: bool,
}

/// Advice for the Ansage, plain data for the frontend to word.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeclarationAdvice {
    /// The learner's seat.
    pub seat: Seat,
    /// What to announce: game, and Schneider, Schwarz or Ouvert.
    pub announcement: Announcement,
    /// The game is played Hand.
    pub hand: bool,
    /// The bid the game must reach.
    pub bid: u16,
    /// Lowest game value over the sampled distributions.
    pub value_low: u16,
    /// Highest game value over the sampled distributions.
    pub value_high: u16,
    /// Share of the sampled distributions in which the value stays below the
    /// bid, in percent (the game is then lost, ISkO 5.4).
    pub overbid_percent: u8,
    /// Spitzen of the ten cards plus the Skat (`None`: Hand game or Null).
    pub spitzen: Option<Spitzen>,
    /// Own Trumpf of the game (Buben included).
    pub trumpf: u8,
    /// Own cards that win a trick whatever the opposing hands are.
    pub standing: CardSet,
    /// The named losers (Null: cards that could be forced to win a trick).
    pub losers: CardSet,
    /// The reason, tied to the cards.
    pub reason: DeclarationReason,
    /// Sampled win chance of the advised option in percent.
    pub win_percent: u8,
    /// Win chance of the same game without announcements, if it was one.
    pub plain_percent: Option<u8>,
    /// The advised option wins less often than [`WEAK_WIN_CHANCE`].
    pub weak: bool,
    /// The best option of another game, if any.
    pub other: Option<OtherGame>,
    /// Not every planned distribution finished.
    pub partial: bool,
    /// Distributions the figures rest on.
    pub samples: u32,
    /// Set when the series standing changes the advice (#778): the advised
    /// announcement has the best chance of finishing first, not the best
    /// expected points. `None` in a free series, in practice and when both
    /// agree.
    pub series: Option<SeriesAdvice>,
    /// Set when the pickup did not help: the advised game is probably lost
    /// (#860). `None` for a Hand game.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub lost: Option<LostGame>,
    /// Set after a pickup when the advised game's value does not reach the
    /// bid on its own (#889); said before anything else.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub shortfall: Option<Shortfall>,
}

/// What is left when the game after a pickup is probably lost (#860).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LostGame {
    /// Every announcement is probably lost.
    pub every: bool,
    /// The advised game still wins at least as often as [`REAL_CHANCE`].
    pub real_chance: bool,
    /// Another announcement with a real chance where the advised one has
    /// none, and its win chance in percent.
    pub hope: Option<(Announcement, u8)>,
}

fn percent(chance: f64) -> u8 {
    (chance * 100.0).round().clamp(0.0, 100.0) as u8
}

/// The advice for `plan` on the declarer's `hand` (the ten cards played) as a
/// single game; `None` if no distribution finished.
pub fn advise(plan: &DeclarationPlan, hand: CardSet) -> Option<DeclarationAdvice> {
    advise_in_series(plan, hand, None)
}

/// The advice in a fixed-length series: the announcements are ranked by the
/// probability of finishing first (`docs/series-objective.md`) and the result
/// differs from [`advise`] exactly where that ranking differs. `None` for
/// `standing` is the single-game advice.
pub fn advise_in_series(
    plan: &DeclarationPlan,
    hand: CardSet,
    standing: Option<&Standing>,
) -> Option<DeclarationAdvice> {
    let single = plan.best()?;
    let Some(standing) = standing else {
        return Some(build(plan, hand, single, None));
    };
    let options: Vec<&[Change]> = plan.options.iter().map(|o| o.changes.as_slice()).collect();
    let (index, chances) = series_odds::pick(standing, &options, 0);
    if index == 0 {
        return Some(build(plan, hand, single, None));
    }
    let chosen = &plan.options[index];
    let series = SeriesAdvice {
        gap: standing.gap(),
        games_left: standing.after + 1,
        chance: Chance::of(chances[index]),
        reason: series_reason(
            standing.gap(),
            percent(chosen.win_chance),
            percent(single.win_chance),
        ),
        single_win_percent: percent(single.win_chance),
    };
    Some(build(plan, hand, chosen, Some(series)))
}

fn build(
    plan: &DeclarationPlan,
    hand: CardSet,
    best: &DeclarationOption,
    series: Option<SeriesAdvice>,
) -> DeclarationAdvice {
    let game = best.announcement.game;
    let (standing, losers) = standing_and_losers(game, hand);
    let trumps = hand & game.trumps();
    let jacks = hand.iter().filter(|c| c.rank() == Rank::Bube).count() as u8;
    let reason = match game {
        GameType::Null if losers.is_empty() => DeclarationReason::NullSafe,
        GameType::Null => DeclarationReason::NullRisk {
            losers: losers.len() as u8,
        },
        GameType::Grand => DeclarationReason::Grand {
            jacks,
            aces: standing
                .iter()
                .filter(|c: &Card| c.rank() == Rank::Ass)
                .count() as u8,
        },
        GameType::Farbe(_) => DeclarationReason::Trumps {
            trumps: trumps.len() as u8,
            jacks,
        },
    };
    let announced = best.announcement != Announcement::plain(game);
    DeclarationAdvice {
        seat: plan.seat,
        announcement: best.announcement,
        hand: plan.hand_game,
        bid: plan.bid,
        value_low: best.value.low,
        value_high: best.value.high,
        overbid_percent: percent(best.overbid_chance),
        spitzen: best.spitzen,
        trumpf: trumps.len() as u8,
        standing,
        losers,
        reason,
        win_percent: percent(best.win_chance),
        plain_percent: plain_chance(plan, best, announced),
        weak: best.win_chance < WEAK_WIN_CHANCE,
        other: other_game(plan, game).map(|o| other(plan, best, o, series.is_none())),
        partial: plan.status == PlanStatus::Partial,
        samples: best.samples,
        series,
        lost: lost(plan, best),
        shortfall: (!plan.hand_game)
            .then(|| {
                shortfall(
                    best.announcement.game,
                    plan.bid,
                    plan.options.iter().map(|o| o.announcement),
                    |g| {
                        plan.options
                            .iter()
                            .find(|o| o.announcement.game == g)
                            .and_then(|o| o.spitzen)
                    },
                )
            })
            .flatten(),
    }
}

fn lost(plan: &DeclarationPlan, best: &DeclarationOption) -> Option<LostGame> {
    if plan.hand_game || best.win_chance >= WEAK_WIN_CHANCE {
        return None;
    }
    let real_chance = best.win_chance >= REAL_CHANCE;
    Some(LostGame {
        every: plan.options.iter().all(|o| o.win_chance < WEAK_WIN_CHANCE),
        real_chance,
        hope: plan
            .options
            .iter()
            .filter(|o| !real_chance && o.win_chance >= REAL_CHANCE)
            .max_by(|a, b| a.win_chance.total_cmp(&b.win_chance))
            .map(|o| (o.announcement, percent(o.win_chance))),
    })
}

/// The best option of a game other than `game`.
fn other_game(plan: &DeclarationPlan, game: GameType) -> Option<&DeclarationOption> {
    plan.options.iter().find(|o| o.announcement.game != game)
}

fn plain_chance(plan: &DeclarationPlan, best: &DeclarationOption, announced: bool) -> Option<u8> {
    announced
        .then(|| plan.plain(best.announcement.game))
        .flatten()
        .map(|p| percent(p.win_chance))
}

/// `close` only means something for the single game's best option: in a
/// series the advice is not ranked by expected points.
fn other(
    plan: &DeclarationPlan,
    best: &DeclarationOption,
    o: &DeclarationOption,
    single_game: bool,
) -> OtherGame {
    OtherGame {
        announcement: o.announcement,
        value_low: o.value.low,
        value_high: o.value.high,
        win_percent: percent(o.win_chance),
        // A Hand game is solved open-handed and keeps the fixed margin; after
        // a pickup the deals are paired, as in the discard advice.
        close: single_game
            && if plan.hand_game {
                best.expected_score - o.expected_score < CLOSE_MARGIN
            } else {
                equally_good(best, o, plan.seat)
            },
    }
}
