// SPDX-License-Identifier: EUPL-1.2

//! Pre-play evaluation of the Ansage (#741): after the discard (or the
//! Hand decision) every legal announcement is played out on the same sampled
//! opposing distributions as the bidding advice of [`crate::hand_plan`] and
//! settled against the bid, so overbidding shows up as a lost game.
//!
//! The seat's permitted view only: the two discarded cards are known to the
//! declarer, the opposing hands (and, in a Hand game, the Skat) are sampled.
//! Card play is solved double-dummy, the same reference engine as
//! [`crate::hand_plan::evaluate`]; the whole-game engine can replace it behind
//! [`declare`]. Kontra and Re are not simulated.

use skat_core::{
    Action, Announcement, CardSet, Contract, GameType, KontraLevel, Phase, PlayerView, Seat,
    Spitzen, Trick, spitzen,
};

use crate::analysis::{Solvers, own_worlds, run_parallel};
use crate::budget::{Budget, Cancel, Interrupted, Meter};
use crate::double_dummy::{DdValue, Position, Stakes};
use crate::evidence;
use crate::hand::TRUMP_GAMES;
use crate::hand_plan::{CLOSE_MARGIN, PlanError, PlanStatus};
use crate::policy;
use crate::preplay::Range;
use crate::sampling::{Diagnostic, HiddenCards, World};
use crate::series_odds::Change;

/// One legal announcement over the sampled distributions.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeclarationOption {
    /// The announcement.
    pub announcement: Announcement,
    /// Spitzen of the ten cards plus the known Skat (`None` in a Hand game,
    /// where the Skat stays unseen, and in Null).
    pub spitzen: Option<Spitzen>,
    /// Probability the declarer wins at the current bid.
    pub win_chance: f64,
    /// Probability the game value stays below the bid (ISkO 5.4: lost).
    pub overbid_chance: f64,
    /// Lowest and highest game value over the sampled distributions.
    pub value: Range,
    /// Expected Seeger-Fabian points of the declarer.
    pub expected_score: f64,
    /// Standard error of `expected_score`.
    pub std_error: f64,
    /// Distributions it rests on.
    pub samples: u32,
    /// The sampled outcomes by seat, for the series-aware ranking (#778).
    pub changes: Vec<Change>,
}

/// The evaluation of the declarer's cards at the Ansage.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeclarationPlan {
    /// The evaluated seat.
    pub seat: Seat,
    /// Whether the game is played Hand.
    pub hand_game: bool,
    /// The bid the declaration must reach.
    pub bid: u16,
    /// Whether every planned distribution finished.
    pub status: PlanStatus,
    /// Distributions planned.
    pub planned: u32,
    /// Distributions finished.
    pub finished: u32,
    /// Every legal announcement, best expected points first.
    pub options: Vec<DeclarationOption>,
}

impl DeclarationPlan {
    /// The best option.
    pub fn best(&self) -> Option<&DeclarationOption> {
        self.options.first()
    }

    /// The best option of a different game, if any.
    pub fn best_other_game(&self) -> Option<&DeclarationOption> {
        let game = self.best()?.announcement.game;
        self.options.iter().find(|o| o.announcement.game != game)
    }

    /// The same game and Hand status without announcements.
    pub fn plain(&self, game: GameType) -> Option<&DeclarationOption> {
        self.options
            .iter()
            .find(|o| o.announcement == Announcement::plain(game))
    }

    /// `true` if `other` is within [`CLOSE_MARGIN`] points of the best.
    pub fn is_close(&self, other: &DeclarationOption) -> bool {
        self.best()
            .is_some_and(|b| b.expected_score - other.expected_score < CLOSE_MARGIN)
    }
}

/// What it takes for a game to still reach a bid its plain value misses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Needs {
    /// Schneider must be made.
    Schneider,
    /// Every trick must be taken (Schwarz).
    Schwarz,
    /// Not even Schwarz reaches it.
    Never,
}

/// The value of `game` after a pickup without any level earned in play: what
/// the declarer can count on. `spitzen` are those of the ten cards plus the
/// Skat (`None` in Null).
fn plain_value(game: GameType, spitzen: Option<Spitzen>) -> Option<u16> {
    match game.base_value() {
        Some(base) => spitzen.map(|s| base * (u16::from(s.count) + 1)),
        None => Contract::new(Announcement::plain(game), false).null_value(),
    }
}

/// A game whose value cannot be counted on to reach the bid (ISkO 5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Shortfall {
    /// The game.
    pub game: GameType,
    /// The bid it must reach.
    pub bid: u16,
    /// Its plain value.
    pub value: u16,
    /// What would still reach the bid.
    pub needs: Needs,
    /// What a lost game is scored with, as a loss: twice the smallest
    /// multiple of the base value that reaches the bid.
    pub lost: u16,
    /// Another legal game whose plain value does reach the bid, with it.
    pub higher: Option<(Announcement, u16)>,
}

/// The shortfall of announcing `game` after a pickup: `None` if its plain
/// value reaches `bid`, or for Null (whose value never changes). `others` are
/// the legal announcements, best first; `spitzen` of the declarer's twelve
/// cards by game.
pub fn shortfall(
    game: GameType,
    bid: u16,
    others: impl IntoIterator<Item = Announcement>,
    spitzen: impl Fn(GameType) -> Option<Spitzen>,
) -> Option<Shortfall> {
    let base = game.base_value()?;
    let value = plain_value(game, spitzen(game))?;
    if value >= bid {
        return None;
    }
    let higher = others.into_iter().find_map(|a| {
        let value = match Contract::new(a, false).null_value() {
            Some(value) => value,
            None => plain_value(a.game, spitzen(a.game))?,
        };
        (value >= bid).then_some((a, value))
    });
    Some(Shortfall {
        game,
        bid,
        value,
        needs: match (bid - value).div_ceil(base) {
            1 => Needs::Schneider,
            2 => Needs::Schwarz,
            _ => Needs::Never,
        },
        lost: 2 * bid.div_ceil(base) * base,
        higher,
    })
}

struct Sampled {
    dd: DdValue,
}

/// One game the declarer could announce after putting away the two cards the
/// continuation policy puts away for that game.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscardPlan {
    /// The game.
    pub game: GameType,
    /// The two cards put away.
    pub discard: CardSet,
    /// Share of the sampled distributions the declarer wins double-dummy at
    /// the current bid (an overbid counts as lost).
    pub win_chance: f64,
    /// Lowest game value over the sampled distributions.
    pub value: u16,
}

/// Evaluates each game with its own discard, for the declarer's Drücken with
/// twelve cards. Deterministic for `view`, `budget` and `seed` unless
/// cancelled.
pub fn discards(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<Vec<DiscardPlan>, PlanError> {
    if view.phase != Phase::Druecken
        || view.declarer != Some(view.seat)
        || view.current_seat != Some(view.seat)
        || view.hand.len() != 12
    {
        return Err(PlanError::NotBidding);
    }
    let puts: Vec<(GameType, CardSet)> = TRUMP_GAMES
        .into_iter()
        .chain([GameType::Null])
        .map(|g| (g, policy::discard_for(g, view.hand)))
        .filter(|&(_, put)| view.legal_actions.contains(&Action::Discard(put)))
        .collect();
    let hidden = HiddenCards::from_view(view).map_err(PlanError::Inconsistent)?;
    let (worlds, _) = own_worlds(&hidden, budget.samples.max(1) as usize, seed);
    let seat = view.seat;
    let results = run_parallel(&worlds, |world| {
        let mut meter = Meter::new(budget.nodes_per_task, cancel.cloned());
        meter.check_cancel()?;
        let mut solvers = Solvers::default();
        puts.iter()
            .map(|&(game, put)| {
                let mut hands = world.hands;
                hands[seat.index()] = view.hand - put;
                let position = Position {
                    game,
                    declarer: seat,
                    hands,
                    skat: put,
                    trick: Trick::default(),
                    declarer_augen: 0,
                    declarer_tricks: 0,
                    tricks_played: 0,
                };
                solvers.solve(&position, &mut meter)
            })
            .collect::<Result<Vec<DdValue>, Interrupted>>()
    });
    let finished: Vec<(f64, &Vec<DdValue>)> = results
        .iter()
        .zip(worlds.iter().map(|w| evidence::weight(view, w)))
        .filter_map(|(r, w)| r.as_ref().ok().map(|d| (w, d)))
        .filter(|&(w, _)| w > 0.0)
        .collect();
    if finished.is_empty() {
        return Err(if cancel.is_some_and(Cancel::is_cancelled) {
            PlanError::Cancelled
        } else {
            PlanError::Inconsistent(vec![Diagnostic::NoConsistentDeal])
        });
    }
    let total: f64 = finished.iter().map(|f| f.0).sum();
    Ok(puts
        .iter()
        .enumerate()
        .map(|(g, &(game, discard))| {
            let stakes = Stakes {
                contract: Contract::new(Announcement::plain(game), false),
                bid: view.bid,
                spitzen: spitzen(game, view.hand),
                kontra: KontraLevel::None,
            };
            let rows: Vec<(f64, skat_core::GameResult)> = finished
                .iter()
                .map(|&(w, d)| (w, d[g].settle(seat, &stakes)))
                .collect();
            DiscardPlan {
                game,
                discard,
                win_chance: rows.iter().filter(|r| r.1.won).map(|r| r.0).sum::<f64>() / total,
                value: rows.iter().map(|r| r.1.game_value).min().unwrap_or(0),
            }
        })
        .collect())
}

/// The plan the coach advises from. After a pickup it rests on the same
/// playouts as the discard advice, so that both name the same game
/// ([`crate::discard_advice::announcement_plan`], #828); a Hand game is
/// solved by [`declare`].
pub fn coach_plan(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<DeclarationPlan, PlanError> {
    if view.hand_game == Some(false) {
        crate::discard_advice::announcement_plan(view, budget.samples, cancel)
    } else {
        declare(view, budget, seed, cancel)
    }
}

/// Evaluates every legal announcement of `view` (an Ansage decision of the
/// declarer) with `budget.samples` distributions. Deterministic for `view`,
/// `budget` and `seed` unless cancelled.
pub fn declare(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<DeclarationPlan, PlanError> {
    if view.phase != Phase::Ansage
        || view.declarer != Some(view.seat)
        || view.current_seat != Some(view.seat)
        || view.hand.len() != 10
    {
        return Err(PlanError::NotBidding);
    }
    let announcements: Vec<Announcement> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Announce(a) => Some(*a),
            _ => None,
        })
        .collect();
    if announcements.is_empty() {
        return Err(PlanError::NotBidding);
    }
    let mut games: Vec<GameType> = Vec::new();
    for a in &announcements {
        if !games.contains(&a.game) {
            games.push(a.game);
        }
    }
    let hand_game = view.hand_game.unwrap_or(false);
    let hidden = HiddenCards::from_view(view).map_err(PlanError::Inconsistent)?;
    let samples = budget.samples.max(1) as usize;
    let (worlds, _) = own_worlds(&hidden, samples, seed);
    let seat = view.seat;
    let results = run_parallel(&worlds, |world| {
        let mut meter = Meter::new(budget.nodes_per_task, cancel.cloned());
        sample_world(view, world, &games, &mut meter)
    });
    let weights: Vec<f64> = worlds.iter().map(|w| evidence::weight(view, w)).collect();
    let finished: Vec<(f64, &Vec<Sampled>)> = results
        .iter()
        .zip(&weights)
        .filter_map(|(r, &w)| r.as_ref().ok().map(|s| (w, s)))
        .filter(|&(w, _)| w > 0.0)
        .collect();
    if finished.is_empty() {
        return Err(if cancel.is_some_and(Cancel::is_cancelled) {
            PlanError::Cancelled
        } else {
            PlanError::Inconsistent(vec![Diagnostic::NoConsistentDeal])
        });
    }
    let mut options: Vec<DeclarationOption> = announcements
        .iter()
        .map(|&announcement| {
            let g = games
                .iter()
                .position(|&x| x == announcement.game)
                .expect("collected from the announcements");
            let rows: Vec<(f64, skat_core::GameResult)> = worlds
                .iter()
                .zip(&results)
                .zip(&weights)
                .filter_map(|((world, r), &w)| {
                    let s = &r.as_ref().ok()?[g];
                    (w > 0.0).then(|| {
                        let stakes = Stakes {
                            contract: Contract::new(announcement, hand_game),
                            bid: view.bid,
                            spitzen: spitzen(
                                announcement.game,
                                view.hand | view.own_skat.unwrap_or(world.skat),
                            ),
                            kontra: KontraLevel::None,
                        };
                        (w, s.dd.settle(seat, &stakes))
                    })
                })
                .collect();
            let total: f64 = rows.iter().map(|r| r.0).sum();
            let mean = |f: &dyn Fn(&skat_core::GameResult) -> f64| {
                rows.iter().map(|(w, r)| w * f(r)).sum::<f64>() / total
            };
            let changes = rows
                .iter()
                .map(|&(weight, ref r)| Change {
                    weight,
                    points: r.seeger_fabian(),
                })
                .collect();
            let score = mean(&|r| f64::from(r.seeger_fabian()[seat.index()]));
            let variance = mean(&|r| (f64::from(r.seeger_fabian()[seat.index()]) - score).powi(2));
            let squares: f64 = rows.iter().map(|r| r.0 * r.0).sum();
            let ess = total * total / squares;
            DeclarationOption {
                announcement,
                spitzen: view
                    .own_skat
                    .and_then(|skat| spitzen(announcement.game, view.hand | skat)),
                win_chance: mean(&|r| f64::from(u8::from(r.won))),
                overbid_chance: mean(&|r| f64::from(u8::from(r.ueberreizt))),
                value: Range {
                    low: rows.iter().map(|(_, r)| r.game_value).min().unwrap_or(0),
                    high: rows.iter().map(|(_, r)| r.game_value).max().unwrap_or(0),
                },
                expected_score: score,
                std_error: (variance / ess).sqrt(),
                samples: rows.len() as u32,
                changes,
            }
        })
        .collect();
    options.sort_by(|a, b| b.expected_score.total_cmp(&a.expected_score));
    Ok(DeclarationPlan {
        seat,
        hand_game,
        bid: view.bid,
        status: if finished.len() == worlds.len() {
            PlanStatus::Complete
        } else {
            PlanStatus::Partial
        },
        planned: worlds.len() as u32,
        finished: finished.len() as u32,
        options,
    })
}

/// Solves each legal game once in one distribution.
fn sample_world(
    view: &PlayerView,
    world: &World,
    games: &[GameType],
    meter: &mut Meter,
) -> Result<Vec<Sampled>, Interrupted> {
    meter.check_cancel()?;
    let seat = view.seat;
    let skat = view.own_skat.unwrap_or(world.skat);
    let mut solvers = Solvers::default();
    let mut out = Vec::with_capacity(games.len());
    for &game in games {
        let mut hands = world.hands;
        hands[seat.index()] = view.hand;
        let position = Position {
            game,
            declarer: seat,
            hands,
            skat,
            trick: Trick::default(),
            declarer_augen: 0,
            declarer_tricks: 0,
            tricks_played: 0,
        };
        let dd = solvers.solve(&position, meter)?;
        out.push(Sampled { dd });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_core::Suit;

    const HERZ: GameType = GameType::Farbe(Suit::Herz);

    fn announced(game: GameType, ouvert: bool) -> Announcement {
        Announcement {
            ouvert,
            ..Announcement::plain(game)
        }
    }

    /// Mit 1 in every game: Herz is worth 20, Grand 48.
    fn short(bid: u16, others: &[Announcement]) -> Option<Shortfall> {
        shortfall(HERZ, bid, others.iter().copied(), |game| {
            (game != GameType::Null).then_some(Spitzen {
                mit: true,
                count: 1,
            })
        })
    }

    #[test]
    fn what_would_still_reach_the_bid_follows_the_plain_value() {
        assert_eq!(short(18, &[]), None);
        assert_eq!(short(20, &[]), None);
        let of = |bid| short(bid, &[]).map(|s| (s.value, s.needs, s.lost)).unwrap();
        assert_eq!(of(22), (20, Needs::Schneider, 60));
        assert_eq!(of(30), (20, Needs::Schneider, 60));
        assert_eq!(of(33), (20, Needs::Schwarz, 80));
        assert_eq!(of(40), (20, Needs::Schwarz, 80));
        assert_eq!(of(44), (20, Needs::Never, 100));
    }

    #[test]
    fn the_first_game_that_still_reaches_the_bid_is_named_with_its_value() {
        let others = [
            announced(HERZ, false),
            announced(GameType::Null, false),
            announced(GameType::Null, true),
            announced(GameType::Grand, false),
        ];
        let higher = |bid| short(bid, &others).unwrap().higher;
        assert_eq!(higher(23), Some((others[1], 23)));
        assert_eq!(higher(36), Some((others[2], 46)));
        assert_eq!(higher(48), Some((others[3], 48)));
        assert_eq!(higher(50), None);
    }

    #[test]
    fn null_is_never_short() {
        assert_eq!(shortfall(GameType::Null, 36, [], |_| None), None);
    }
}
