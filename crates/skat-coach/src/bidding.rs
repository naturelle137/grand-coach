// SPDX-License-Identifier: EUPL-1.2

//! Bidding advice on the learner's own ten cards (#731, D-80): the bid limit,
//! the game, Hand or pickup, the named losers and one reason tied to the
//! cards. Everything is read off one [`HandPlan`] of `skat-analysis`; this
//! module only picks and labels. It returns no texts.
//!
//! The plan rests on the learner's permitted view: the Skat and the other
//! hands are sampled, never known, so the advice names no hidden card.

use skat_analysis::hand_plan::{
    Candidate, HandPlan, ModeEstimate, PlanStatus, REAL_CHANCE, ReachedOption, Recommendation,
};
use skat_analysis::policy;
use skat_analysis::preplay::Range;
use skat_analysis::series_odds::{self, Chance, Change};
use skat_core::Action;
use skat_core::{CardSet, GameType, Rank, Seat, Spitzen, Suit};

use crate::series::{SeriesAdvice, SeriesReason, Standing, reason as series_reason};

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
    /// Pickup: as Hand the game does not reach the bid.
    HandShort,
    /// Hand: with the Skat the game does not reach the bid.
    PickupShort,
}

/// The answer to "Hand or pickup" at the bid reached (#860).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Pickup {
    /// The bid the game must reach.
    pub bid: u16,
    /// No game and mode may be advised for this bid.
    pub overbids: bool,
    /// The advised pickup does not reach the bid with every Skat.
    pub bid_risk: bool,
    /// The advised option wins less often than [`WEAK_WIN_CHANCE`].
    pub lost: bool,
    /// It still wins at least as often as [`REAL_CHANCE`].
    pub real_chance: bool,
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

/// What the one reason of the advice speaks about: the own cards as a club
/// player counts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HandFacts {
    /// Trumpf of the game (Buben included); 0 for Null.
    pub trumps: u8,
    /// Own Buben.
    pub jacks: u8,
    /// Own Asse.
    pub aces: u8,
    /// Named losers of the game.
    pub losers: u8,
    /// The learner leads the first trick (Vorhand).
    pub leads: bool,
}

/// Above the bid `from` the advised game no longer pays; another one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Above {
    /// Highest bid of the advised game.
    pub from: u16,
    /// The game that carries the higher bids.
    pub game: GameType,
    /// It plays Hand.
    pub hand: bool,
}

/// Advice for the bidding phase, plain data for the frontend to word.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BiddingAdvice {
    /// The learner's seat.
    pub seat: Seat,
    /// The game to play; for a pass the longest own suit, which the reason
    /// speaks about.
    pub game: GameType,
    /// Play Hand (otherwise pick up the Skat).
    pub hand: bool,
    /// Highest bid at which playing is worth more than passing; 0: pass.
    pub limit: u16,
    /// The own cards the reason counts.
    #[cfg_attr(feature = "serde", serde(default))]
    pub facts: HandFacts,
    /// A higher bid needs another game.
    #[cfg_attr(feature = "serde", serde(default))]
    pub above: Option<Above>,
    /// The series standing turns a single game's pass into a bid.
    #[cfg_attr(feature = "serde", serde(default))]
    pub single_passes: bool,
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
    /// Pass: no game is worth bidding for.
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
    /// Set at the Hand-or-pickup decision; `None` while bidding.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub pickup: Option<Pickup>,
}

fn percent(chance: f64) -> u8 {
    (chance * 100.0).round().clamp(0.0, 100.0) as u8
}

/// The advice for `plan` as a single game; `None` if no distribution finished.
pub fn advise(plan: &HandPlan) -> Option<BiddingAdvice> {
    advise_in_series(plan, None)
}

/// The advice for `plan` in a fixed-length series: passing and every option
/// are ranked by the probability of finishing first
/// (`docs/series-objective.md`) and the result differs from [`advise`] exactly
/// where that ranking differs. `None` for `standing` is the single-game advice.
pub fn advise_in_series(plan: &HandPlan, standing: Option<&Standing>) -> Option<BiddingAdvice> {
    let single = plan.recommendation()?;
    let advised = single_game(plan, &single);
    let Some(standing) = standing else {
        return Some(advised);
    };
    let Some(series) = series_bid(plan, standing) else {
        return Some(advised);
    };
    let single_passes = advised.limit == 0;
    let passes = series.chosen.is_none();
    let (mut advice, win) = match series.chosen {
        Some(rec) => (build(plan, &rec, rec.limit, None), rec.estimate.win_chance),
        None => (pass(plan, &single), 0.0),
    };
    let single_win = single.estimate.win_chance;
    advice.single_passes = single_passes;
    advice.series = Some(SeriesAdvice {
        gap: standing.gap(),
        games_left: standing.after + 1,
        chance: Chance::of(series.chosen_chance),
        reason: if passes {
            SeriesReason::Safety
        } else if single_passes {
            SeriesReason::Risk
        } else {
            series_reason(standing.gap(), percent(win), percent(single_win))
        },
        single_win_percent: percent(single_win),
    });
    Some(advice)
}

/// `true` if the standing calls for another action than the single game at
/// this position (`reached` is the bid so far). The single game's expected
/// points then do not tell which action is better.
pub fn standing_decides(
    plan: &HandPlan,
    standing: &Standing,
    reached: u16,
    legal: &[Action],
) -> bool {
    let (Some(single), Some(series)) = (advise(plan), series_bid(plan, standing)) else {
        return false;
    };
    let series_limit = series.chosen.map_or(0, |r| r.limit);
    policy::bid(single.limit, reached, legal) != policy::bid(series_limit, reached, legal)
}

/// Where the series standing changes the single game's bidding answer.
#[derive(Clone, Copy, Debug)]
pub struct SeriesBid {
    /// The option that is best for first place; `None`: pass.
    pub chosen: Option<Recommendation>,
    /// Its chance of finishing first.
    pub chosen_chance: f64,
    /// The chance with the single-game answer.
    pub single_chance: f64,
}

/// `None` when the single game's answer is also the best for first place.
/// Passing changes nobody's points.
pub fn series_bid(plan: &HandPlan, standing: &Standing) -> Option<SeriesBid> {
    let single = plan.recommendation()?;
    let ranked = plan.ranked();
    let options: Vec<&[Change]> = ranked
        .iter()
        .map(|(game, m)| plan.candidate(*game).map_or(&[][..], |c| c.changes(m.hand)))
        .collect();
    let passing: Vec<Change> = options
        .first()?
        .iter()
        .map(|c| Change {
            weight: c.weight,
            points: [0; 3],
        })
        .collect();
    let mut all = vec![passing.as_slice()];
    all.extend(options);
    let advised = single_game(plan, &single);
    let base = if advised.limit == 0 {
        0
    } else {
        1 + ranked
            .iter()
            .position(|(g, m)| (*g, m.hand) == (advised.game, advised.hand))?
    };
    let (mut index, chances) = series_odds::pick(standing, &all, base);
    // Passing replaces a game only where it is clearly better than the best
    // one: a lead that both keep does not end the bidding (#778).
    if index == 0 && base != 0 {
        let play = (2..all.len()).fold(1, |b, i| if chances[i] > chances[b] { i } else { b });
        if chances[0] - chances[play] < series_odds::MIN_GAIN {
            index = if chances[play] - chances[base] >= series_odds::MIN_GAIN {
                play
            } else {
                base
            };
        }
    }
    if index == base {
        return None;
    }
    let chosen = match index.checked_sub(1) {
        Some(i) => Some(plan.recommendation_at(i)?),
        None => None,
    };
    Some(SeriesBid {
        chosen,
        chosen_chance: chances[index],
        single_chance: chances[base],
    })
}

/// The single game's answer: pass, or the bid limit and the game.
fn single_game(plan: &HandPlan, single: &Recommendation) -> BiddingAdvice {
    let limit = plan.bid_limit();
    if limit == 0 {
        return pass(plan, single);
    }
    // The best option is advised unless it is not worth any bid itself.
    let rec = if single.estimate.expected_score > 0.0 {
        *single
    } else {
        plan.at_bid(18)
            .and_then(|b| {
                plan.ranked()
                    .iter()
                    .position(|(g, m)| (*g, m.hand) == (b.game, b.hand))
            })
            .and_then(|i| plan.recommendation_at(i))
            .unwrap_or(*single)
    };
    let above = plan
        .at_bid(limit)
        .filter(|top| (top.game, top.hand) != (rec.game, rec.hand))
        .and_then(|top| {
            let from = plan
                .bids
                .iter()
                .filter(|b| b.bid < limit && (b.game, b.hand) == (rec.game, rec.hand))
                .map(|b| b.bid)
                .max()?;
            Some(Above {
                from,
                game: top.game,
                hand: top.hand,
            })
        });
    build(plan, &rec, limit, above)
}

/// Pass, explained with the longest own suit (never a Null).
fn pass(plan: &HandPlan, single: &Recommendation) -> BiddingAdvice {
    let strength = |c: &&Candidate| {
        let aces = (c.standing | c.losers)
            .iter()
            .filter(|x| x.rank() == Rank::Ass)
            .count();
        (c.trumpf.len(), aces)
    };
    let suit = plan
        .candidates
        .iter()
        .filter(|c| matches!(c.game, GameType::Farbe(_)))
        .reduce(|a, b| if strength(&b) > strength(&a) { b } else { a });
    let mut rec = *single;
    if let Some(suit) = suit {
        rec.game = suit.game;
        rec.hand = false;
    }
    let mut advice = build(plan, &rec, 0, None);
    advice.close = None;
    advice
}

fn build(plan: &HandPlan, rec: &Recommendation, limit: u16, above: Option<Above>) -> BiddingAdvice {
    let rec = *rec;
    let candidate = plan
        .candidate(rec.game)
        .expect("a recommendation names an evaluated candidate");
    let reason = reason(candidate.losers, &rec);
    // Own cards: what stands and what is lost covers every side suit; the
    // Buben count from the Trumpf of any trump game.
    let grand = plan.candidate(GameType::Grand);
    let jacks = grand.map_or(0, |c| c.trumpf.len()) as u8;
    let aces = grand.map_or(0, |c| {
        (c.standing | c.losers)
            .iter()
            .filter(|x| x.rank() == Rank::Ass)
            .count()
    }) as u8;
    BiddingAdvice {
        seat: plan.seat,
        game: rec.game,
        hand: rec.hand,
        limit,
        facts: HandFacts {
            trumps: candidate.trumpf.len() as u8,
            jacks,
            aces,
            losers: candidate.losers.len() as u8,
            leads: plan.seat == Seat::Vorhand,
        },
        above,
        single_passes: false,
        spitzen: candidate.spitzen,
        trumpf: candidate.trumpf.len() as u8,
        standing: candidate.standing,
        losers: candidate.losers,
        reason,
        win_percent: percent(rec.estimate.win_chance),
        other_mode_percent: rec.other_mode.map(|m| percent(m.win_chance)),
        weak: limit == 0,
        close: rec
            .runner_up
            .filter(|_| rec.close)
            .map(|(game, hand, m)| Close {
                game,
                hand,
                win_percent: percent(m.win_chance),
            }),
        counting_differs: if limit == 0 {
            plan.rule.limit != 0
        } else {
            plan.rule_disagrees(&rec)
        },
        partial: plan.status == PlanStatus::Partial,
        samples: rec.estimate.samples,
        series: None,
        pickup: None,
    }
}

/// The advice at the Hand-or-pickup decision (#860): the best option of
/// `plan` settled against the bid it was evaluated for. Options that are not
/// [`ReachedOption::advisable`] there are only named if none is. In a fixed-length
/// series the options are ranked as in the bidding advice. `None` if the plan
/// is not of a pickup decision.
pub fn advise_pickup(
    plan: &HandPlan,
    bid: u16,
    standing: Option<&Standing>,
) -> Option<BiddingAdvice> {
    let overbids = !plan.reached.iter().any(ReachedOption::advisable);
    let eligible: Vec<&ReachedOption> = plan
        .reached
        .iter()
        .filter(|o| overbids || o.advisable())
        .collect();
    // Ties keep the first: candidate order, pickup before Hand.
    let single = best(eligible.iter().copied())?;
    let base = eligible.iter().position(|o| std::ptr::eq(*o, single))?;
    let (index, series) = match standing {
        Some(standing) => {
            let changes: Vec<&[Change]> = eligible.iter().map(|o| o.changes.as_slice()).collect();
            let (index, chances) = series_odds::pick(standing, &changes, base);
            let series = (index != base).then(|| {
                let win = percent(eligible[index].win_chance);
                SeriesAdvice {
                    gap: standing.gap(),
                    games_left: standing.after + 1,
                    chance: Chance::of(chances[index]),
                    reason: series_reason(standing.gap(), win, percent(single.win_chance)),
                    single_win_percent: percent(single.win_chance),
                }
            });
            (index, series)
        }
        None => (base, None),
    };
    let chosen = eligible[index];
    let other = best(eligible.iter().copied().filter(|o| o.hand != chosen.hand));
    let candidate = plan.candidate(chosen.game)?;
    let estimate = candidate
        .mode(chosen.hand)
        .copied()
        .unwrap_or(ModeEstimate {
            hand: chosen.hand,
            limit: 0,
            value: Range { low: 0, high: 0 },
            win_chance: chosen.win_chance,
            expected_score: chosen.expected_score,
            std_error: chosen.std_error,
            samples: chosen.changes.len() as u32,
        });
    let rec = Recommendation {
        game: chosen.game,
        hand: chosen.hand,
        limit: estimate.limit,
        estimate: ModeEstimate {
            win_chance: chosen.win_chance,
            expected_score: chosen.expected_score,
            std_error: chosen.std_error,
            ..estimate
        },
        runner_up: None,
        close: false,
        weak: chosen.win_chance < WEAK_WIN_CHANCE,
        other_mode: None,
    };
    let mut advice = build(plan, &rec, estimate.limit, None);
    // The reason compares the two ways of playing, not two bids.
    // The same game the other way, or the best other way, falls short.
    let short = !overbids
        && [
            plan.reached
                .iter()
                .find(|o| o.game == chosen.game && o.hand != chosen.hand),
            best(plan.reached.iter().filter(|o| o.hand != chosen.hand)),
        ]
        .into_iter()
        .flatten()
        .any(|o| !o.advisable());
    advice.reason = if short && chosen.hand {
        HandReason::PickupShort
    } else if short {
        HandReason::HandShort
    } else {
        let mode_only = Recommendation {
            other_mode: other.map(|o| ModeEstimate {
                hand: o.hand,
                win_chance: o.win_chance,
                expected_score: o.expected_score,
                std_error: o.std_error,
                ..estimate
            }),
            ..rec
        };
        reason(candidate.losers, &mode_only)
    };
    advice.weak = chosen.win_chance < WEAK_WIN_CHANCE;
    advice.other_mode_percent = other.map(|o| percent(o.win_chance));
    advice.close = other
        .filter(|o| series.is_none() && chosen.expected_score - o.expected_score < CLOSE_MARGIN)
        .map(|o| Close {
            game: o.game,
            hand: o.hand,
            win_percent: percent(o.win_chance),
        });
    advice.counting_differs = plan.rule.hand != chosen.hand;
    advice.series = series;
    advice.pickup = Some(Pickup {
        bid,
        overbids,
        bid_risk: !overbids && !chosen.hand && !chosen.reaches_bid(),
        lost: chosen.win_chance < WEAK_WIN_CHANCE,
        real_chance: chosen.win_chance >= REAL_CHANCE,
    });
    Some(advice)
}

/// The option with the most expected points (ties: the first).
fn best<'a>(options: impl Iterator<Item = &'a ReachedOption>) -> Option<&'a ReachedOption> {
    options.reduce(|a, b| {
        if b.expected_score > a.expected_score {
            b
        } else {
            a
        }
    })
}

fn reason(losers: CardSet, rec: &Recommendation) -> HandReason {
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
