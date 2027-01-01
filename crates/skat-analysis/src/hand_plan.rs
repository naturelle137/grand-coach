// SPDX-License-Identifier: EUPL-1.2

//! Pre-play evaluation of the own ten cards during bidding (#731, D-80): per
//! candidate game (the four Farbspiele, Grand, Null) the named losers and
//! standing cards, the Spitzen, a bid limit and the expected outcome of
//! playing Hand or picking up the Skat.
//!
//! The outcomes are sampled from the seat's permitted view only: distributions
//! of the unseen cards (the Skat is one of the places they can go; bidding
//! evidence weights them like in [`crate::analyze`]), then for each one the
//! Skat is picked up (continuation discard of the candidate game) or left
//! unseen (Hand), and card play is solved double-dummy. Both sides therefore
//! play perfectly: the estimates are optimistic for the declarer, the same
//! reference engine the option evaluation uses. The whole-game engine can
//! replace the sampling behind [`evaluate`] without changing these types.
//! Kontra and Re are not simulated.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use skat_core::{
    Action, Announcement, Card, CardSet, Contract, GameType, KontraLevel, Phase, PlayerView, Seat,
    Spitzen, reizwerte, spitzen,
};

use crate::analysis::{Solvers, own_worlds, run_parallel};
use crate::budget::{Budget, Cancel, Interrupted, Meter};
use crate::double_dummy::{DdValue, Position, Stakes};
use crate::evidence;
use crate::hand::{TRUMP_GAMES, null_risk_cards, power};
use crate::policy;
use crate::preplay::Range;
use crate::sampling::{Diagnostic, HiddenCards, World};
use crate::series_odds::Change;

/// Share of the sampled Skats in which a game must reach a bid for it to be
/// within the bid limit (D-80).
pub const LIMIT_SHARE: f64 = 0.8;
/// Two options whose expected Seeger-Fabian points differ by less than this
/// are called close (D-80).
pub const CLOSE_MARGIN: f64 = 5.0;
/// Below this win chance the best option is still a weak game (D-80).
pub const WEAK_WIN_CHANCE: f64 = 0.5;
/// A game that wins at least this often still has a real chance; below it
/// the advice names the cheapest loss (#860).
pub const REAL_CHANCE: f64 = 0.2;
/// Distributions of the bidding estimate ([`evaluate_bidding`]).
pub const BID_SAMPLES: u32 = 16;
/// Search nodes per distribution of the bidding estimate: enough to finish,
/// so no caller's budget changes the answer.
const BID_NODES: u64 = 1_000_000_000;

/// Why no evaluation exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    /// The view is not a bidding decision (the Skat is not yet decided).
    NotBidding,
    /// The view is inconsistent.
    Inconsistent(Vec<Diagnostic>),
    /// Cancelled before any distribution finished.
    Cancelled,
}

/// Whether the sampling finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlanStatus {
    /// Every planned distribution finished.
    Complete,
    /// Some distributions ran out of budget or were cancelled; the figures
    /// use the finished ones only.
    Partial,
}

/// Expected outcome of one candidate game played Hand or with pickup.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ModeEstimate {
    /// Played Hand (otherwise with pickup).
    pub hand: bool,
    /// Highest bid the game reaches in at least [`LIMIT_SHARE`] of the sampled
    /// Skats (0: none reaches the lowest bid).
    pub limit: u16,
    /// Lowest and highest game value (Spitzen and Hand only) over the
    /// sampled Skats.
    pub value: Range,
    /// Probability the declarer wins when bidding up to `limit`.
    pub win_chance: f64,
    /// Expected Seeger-Fabian points when bidding up to `limit`.
    pub expected_score: f64,
    /// Standard error of `expected_score`.
    pub std_error: f64,
    /// Distributions it rests on.
    pub samples: u32,
}

/// The own ten cards seen as one candidate game.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Candidate {
    /// The candidate game.
    pub game: GameType,
    /// Spitzen of the own ten cards (`None` for Null); the Skat can change them.
    pub spitzen: Option<Spitzen>,
    /// Own Trumpf (Buben included); empty for Null.
    pub trumpf: CardSet,
    /// Own cards that win a trick whatever the Skat is: the unbroken run from
    /// the top of the Trumpf and of every side suit. Empty for Null.
    pub standing: CardSet,
    /// Own cards that are probably lost: side-suit cards below a gap in the
    /// run from the top (Farbspiel, Grand) or cards of a Null hand that could
    /// be forced to take a trick.
    pub losers: CardSet,
    /// With pickup; `None` if no distribution finished.
    pub pickup: Option<ModeEstimate>,
    /// Hand; `None` if no distribution finished.
    pub hand: Option<ModeEstimate>,
    /// The sampled outcomes of playing with pickup, for the series-aware
    /// ranking (#778).
    pub pickup_changes: Vec<Change>,
    /// The sampled outcomes of playing Hand.
    pub hand_changes: Vec<Change>,
}

impl Candidate {
    /// The estimate of one mode.
    pub fn mode(&self, hand: bool) -> Option<&ModeEstimate> {
        if hand { &self.hand } else { &self.pickup }.as_ref()
    }

    /// The sampled outcomes of one mode (by seat of the game in progress).
    pub fn changes(&self, hand: bool) -> &[Change] {
        if hand {
            &self.hand_changes
        } else {
            &self.pickup_changes
        }
    }
}

/// What the plain counting rule (Trumpf, Jacks, Aces) would choose for the
/// same ten cards; for the comparison the caller reports, never for the learner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RuleChoice {
    /// Its game.
    pub game: GameType,
    /// Its bid limit (0: it passes).
    pub limit: u16,
    /// It plays Hand.
    pub hand: bool,
}

/// The best option when the bidding has to go up to `bid` (D-80): an overbid
/// suit or Grand game is settled as lost, a Null below the bid is no option.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BidOption {
    /// The bid.
    pub bid: u16,
    /// Its game.
    pub game: GameType,
    /// It plays Hand.
    pub hand: bool,
    /// Probability of winning.
    pub win_chance: f64,
    /// Expected Seeger-Fabian points; passing counts 0.
    pub expected_score: f64,
    /// Standard error of `expected_score`.
    pub std_error: f64,
}

/// The evaluation of the own ten cards in the bidding phase.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HandPlan {
    /// The evaluated seat.
    pub seat: Seat,
    /// Whether every planned distribution finished.
    pub status: PlanStatus,
    /// Distributions planned.
    pub planned: u32,
    /// Distributions finished.
    pub finished: u32,
    /// Seed used for sampling.
    pub seed: u64,
    /// Kreuz, Pik, Herz, Karo, Grand, Null.
    pub candidates: Vec<Candidate>,
    /// The counting rule on the same cards.
    pub rule: RuleChoice,
    /// The best option at every standard bid, lowest first.
    pub bids: Vec<BidOption>,
    /// At the Hand-or-pickup decision: every option that may still be
    /// announced, settled against the bid reached (#860), candidate order,
    /// pickup before Hand. Empty while bidding.
    #[cfg_attr(feature = "serde", serde(default))]
    pub reached: Vec<ReachedOption>,
}

/// One game and mode settled against the bid the declarer holds.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReachedOption {
    /// The game.
    pub game: GameType,
    /// Play Hand (otherwise pick up the Skat).
    pub hand: bool,
    /// Probability of winning.
    pub win_chance: f64,
    /// Expected Seeger-Fabian points.
    pub expected_score: f64,
    /// Standard error of `expected_score`.
    pub std_error: f64,
    /// Share of the distributions in which the value stays below the bid.
    pub overbid_chance: f64,
    /// Points of every finished distribution, for the series ranking.
    pub changes: Vec<Change>,
}

impl ReachedOption {
    /// The value reaches the bid as surely as a bid limit demands
    /// ([`LIMIT_SHARE`]).
    pub fn reaches_bid(&self) -> bool {
        self.overbid_chance <= 1.0 - LIMIT_SHARE + 1e-9
    }

    /// The option may be advised at its bid. A Hand game is fixed with the
    /// advice and must reach the bid surely; after a pickup the game is still
    /// open, so it must only reach it more often than not (its points already
    /// count the overbid Skats as lost).
    pub fn advisable(&self) -> bool {
        if self.hand {
            self.reaches_bid()
        } else {
            self.overbid_chance < 0.5
        }
    }
}

/// The best option of a [`HandPlan`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Recommendation {
    /// The game to play.
    pub game: GameType,
    /// Play Hand (otherwise pick up the Skat).
    pub hand: bool,
    /// Highest bid.
    pub limit: u16,
    /// The best option's estimate.
    pub estimate: ModeEstimate,
    /// The next best option (another game, or the other mode of this game).
    pub runner_up: Option<(GameType, bool, ModeEstimate)>,
    /// The runner-up is within [`CLOSE_MARGIN`] points.
    pub close: bool,
    /// The best option wins less often than [`WEAK_WIN_CHANCE`].
    pub weak: bool,
    /// The same game in the other mode, if it was evaluated.
    pub other_mode: Option<ModeEstimate>,
}

impl HandPlan {
    /// The options of [`HandPlan::reached`] the Hand-or-pickup decision may
    /// name: the advisable ones, or all if none is. A Hand game that is
    /// probably lost and scores worse than picking up is never among them: it
    /// cannot be taken back, while after the pickup the game is still open. The
    /// best pickup then stands in, advisable or not.
    pub fn pickup_choices(&self) -> Vec<&ReachedOption> {
        let pickup = self.reached.iter().filter(|o| !o.hand).reduce(|a, b| {
            if b.expected_score > a.expected_score {
                b
            } else {
                a
            }
        });
        let hopeless = |o: &ReachedOption| {
            o.hand
                && o.win_chance < WEAK_WIN_CHANCE
                && pickup.is_some_and(|p| o.expected_score < p.expected_score)
        };
        let any = self.reached.iter().any(ReachedOption::advisable);
        let named = |o: &ReachedOption| !any || o.advisable();
        let dropped = self.reached.iter().any(|o| named(o) && hopeless(o));
        self.reached
            .iter()
            .filter(|o| {
                (named(o) && !hopeless(o))
                    || (dropped && pickup.is_some_and(|p| std::ptr::eq(p, *o)))
            })
            .collect()
    }

    /// The candidate of `game`.
    pub fn candidate(&self, game: GameType) -> Option<&Candidate> {
        self.candidates.iter().find(|c| c.game == game)
    }

    /// The best option at `bid` (a standard bid value).
    pub fn at_bid(&self, bid: u16) -> Option<&BidOption> {
        self.bids.iter().find(|b| b.bid == bid)
    }

    /// The highest bid at which playing is worth more than passing; 0: pass.
    pub fn bid_limit(&self) -> u16 {
        self.bids
            .iter()
            .filter(|b| b.expected_score > 0.0)
            .map(|b| b.bid)
            .max()
            .unwrap_or(0)
    }

    /// Every evaluated option, best expected points first (ties: candidate
    /// order, pickup before Hand).
    pub fn ranked(&self) -> Vec<(GameType, ModeEstimate)> {
        let mut all: Vec<(GameType, ModeEstimate)> = self
            .candidates
            .iter()
            .flat_map(|c| {
                [c.pickup, c.hand]
                    .into_iter()
                    .flatten()
                    .map(move |m| (c.game, m))
            })
            .collect();
        all.sort_by(|a, b| b.1.expected_score.total_cmp(&a.1.expected_score));
        all
    }

    /// The best game of one mode and its estimate (ties: candidate order);
    /// `None` if the mode was not evaluated.
    pub fn best_in_mode(&self, hand: bool) -> Option<(GameType, ModeEstimate)> {
        self.ranked().into_iter().find(|(_, m)| m.hand == hand)
    }

    /// The best option and how clear it is; `None` if nothing finished.
    pub fn recommendation(&self) -> Option<Recommendation> {
        self.recommendation_at(0)
    }

    /// The option at `index` of [`HandPlan::ranked`] as a recommendation (the
    /// series-aware advice picks another one than the best single game, #778);
    /// its runner-up is then the best single-game option and never "close".
    pub fn recommendation_at(&self, index: usize) -> Option<Recommendation> {
        let ranked = self.ranked();
        let &(game, estimate) = ranked.get(index)?;
        let runner_up = ranked
            .get(if index == 0 { 1 } else { 0 })
            .map(|&(g, m)| (g, m.hand, m));
        let other_mode = self
            .candidate(game)
            .and_then(|c| c.mode(!estimate.hand))
            .copied();
        Some(Recommendation {
            game,
            hand: estimate.hand,
            limit: estimate.limit,
            estimate,
            close: index == 0
                && runner_up.is_some_and(|(_, _, m)| {
                    estimate.expected_score - m.expected_score < CLOSE_MARGIN
                }),
            runner_up,
            weak: estimate.win_chance < WEAK_WIN_CHANCE,
            other_mode,
        })
    }

    /// `true` if the counting rule would choose another game or mode than the
    /// sampled best option, or pass where the sampled option is not weak.
    pub fn rule_disagrees(&self, rec: &Recommendation) -> bool {
        (self.rule.limit == 0 && !rec.weak)
            || (self.rule.limit != 0 && (self.rule.game != rec.game || self.rule.hand != rec.hand))
    }
}

/// Candidate games in order.
fn games() -> Vec<GameType> {
    let mut games = TRUMP_GAMES.to_vec();
    games.push(GameType::Null);
    games
}

/// Standing and lost cards of `cards` for `game` (see [`Candidate`]).
pub fn standing_and_losers(game: GameType, cards: CardSet) -> (CardSet, CardSet) {
    if game == GameType::Null {
        return (CardSet::EMPTY, null_risk_cards(cards));
    }
    let run = |all: CardSet| -> CardSet {
        let mut ordered: Vec<Card> = all.iter().collect();
        ordered.sort_by_key(|&c| -power(game, c));
        ordered
            .into_iter()
            .take_while(|&c| cards.contains(c))
            .collect()
    };
    let trumps = game.trumps();
    let mut standing = run(trumps);
    let mut losers = CardSet::EMPTY;
    for suit in skat_core::Suit::ALL {
        let side = suit.cards() - trumps;
        let top = run(side);
        standing |= top;
        losers |= (cards & side) - top;
    }
    (standing, losers)
}

/// The solved distributions of one request. Every bidding turn of a seat asks
/// for the same ten cards, worlds and node budget; only the evidence weights
/// differ, so the solves are kept (bounded, deterministic).
type Request = Arc<Vec<Result<Vec<Sampled>, Interrupted>>>;
type CacheKey = (usize, u32, u64, Vec<World>);
const CACHE_SIZE: usize = 64;
static CACHE: Mutex<VecDeque<(CacheKey, Request)>> = Mutex::new(VecDeque::new());

fn solved(
    view: &PlayerView,
    worlds: &[World],
    games: &[GameType],
    nodes_per_task: u64,
    cancel: Option<&Cancel>,
) -> Request {
    let key = (
        view.seat.index(),
        view.hand.bits(),
        nodes_per_task,
        worlds.to_vec(),
    );
    let cache = || CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if !cancel.is_some_and(Cancel::is_cancelled)
        && let Some((_, hit)) = cache().iter().find(|(k, _)| *k == key)
    {
        return hit.clone();
    }
    let results: Request = Arc::new(run_parallel(worlds, |world| {
        let mut meter = Meter::new(nodes_per_task, cancel.cloned());
        sample_world(view, world, games, &mut meter)
    }));
    // A cancelled run is incomplete and must not answer a later request.
    if !cancel.is_some_and(Cancel::is_cancelled) {
        let mut cache = cache();
        cache.truncate(CACHE_SIZE - 1);
        cache.push_front((key, results.clone()));
    }
    results
}

/// Distributions the bidding estimate already solved, by seat and own cards.
/// The solves depend on nothing else, so every later bid of the same auction
/// only settles and weights them again.
type Solved = Vec<((Seat, CardSet, World), Vec<Sampled>)>;
static BID_SOLVED: Mutex<Solved> = Mutex::new(Vec::new());
/// Distributions kept in [`BID_SOLVED`]: the plans of one deal's three seats,
/// and one more.
const BID_SOLVED_KEPT: usize = 4 * BID_SAMPLES as usize;

/// One distribution's solved options: per game, per mode (pickup, Hand).
#[derive(Clone, Copy)]
struct Sampled {
    value: u16,
    dd: DdValue,
    stakes: Stakes,
}

/// Finished bidding plans of the last views asked about: the advice, the move
/// rating and the review ask about the same view one after the other.
static BID_PLANS: Mutex<Vec<(PlayerView, HandPlan)>> = Mutex::new(Vec::new());
/// Plans kept in [`BID_PLANS`].
const BID_PLANS_KEPT: usize = 8;

/// The one estimate behind every bidding answer (advice, drill, move rating
/// and review): the same ten cards, seat and bidding give the same plan,
/// whoever asks.
pub fn evaluate_bidding(view: &PlayerView, cancel: Option<&Cancel>) -> Result<HandPlan, PlanError> {
    let plans = || BID_PLANS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, plan)) = plans().iter().find(|(v, _)| v == view) {
        return Ok(plan.clone());
    }
    let budget = Budget {
        samples: BID_SAMPLES,
        nodes_per_task: BID_NODES,
    };
    let seed = u64::from(view.hand.bits()) << 2 | view.seat.index() as u64;
    let plan = evaluate(view, budget, seed, cancel)?;
    if plan.status == PlanStatus::Complete {
        let mut kept = plans();
        if kept.len() >= BID_PLANS_KEPT {
            kept.remove(0);
        }
        kept.push((view.clone(), plan.clone()));
    }
    Ok(plan)
}

/// Evaluates the own ten cards of `view` (a bidding decision) with
/// `budget.samples` distributions. Deterministic for `view`, `budget` and
/// `seed` unless cancelled.
pub fn evaluate(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<HandPlan, PlanError> {
    // The pickup-or-Hand decision of the declarer is judged on the same ten
    // cards (#760); the bidding is over, the Skat still unseen.
    let bidding = view.phase == Phase::Reizen && view.declarer.is_none();
    let skat_decision = view.phase == Phase::SkatAufnahme
        && view.declarer == Some(view.seat)
        && view.hand.len() == 10;
    if !bidding && !skat_decision {
        return Err(PlanError::NotBidding);
    }
    let hidden = HiddenCards::from_view(view).map_err(PlanError::Inconsistent)?;
    let samples = budget.samples.max(1) as usize;
    let (worlds, _) = own_worlds(&hidden, samples, seed);
    let games = games();
    let seat = view.seat;
    // The bidding budget shares solves per distribution; every other budget
    // keeps whole requests, so a smaller one runs out as it would on its own.
    let bidding_solves = || {
        run_parallel(&worlds, |world| {
            let mut meter = Meter::new(budget.nodes_per_task, cancel.cloned());
            meter.check_cancel()?;
            let key = (seat, view.hand, *world);
            let solved = || BID_SOLVED.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((_, known)) = solved().iter().find(|(k, _)| *k == key) {
                return Ok(known.clone());
            }
            let fresh = sample_world(view, world, &games, &mut meter)?;
            let mut kept = solved();
            if kept.len() >= BID_SOLVED_KEPT {
                kept.remove(0);
            }
            kept.push((key, fresh.clone()));
            Ok(fresh)
        })
    };
    let results = if budget.nodes_per_task == BID_NODES {
        Arc::new(bidding_solves())
    } else {
        solved(view, &worlds, &games, budget.nodes_per_task, cancel)
    };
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
    let candidates = games
        .iter()
        .enumerate()
        .map(|(g, &game)| {
            let (standing, losers) = standing_and_losers(game, view.hand);
            let mode = |hand: bool| {
                let items: Vec<(f64, &Sampled)> = finished
                    .iter()
                    .map(|&(w, s)| (w, &s[g * 2 + usize::from(hand)]))
                    .collect();
                estimate(seat, hand, &items)
            };
            let changes = |hand: bool| -> Vec<Change> {
                finished
                    .iter()
                    .map(|&(w, s)| {
                        let s = &s[g * 2 + usize::from(hand)];
                        let stakes = Stakes {
                            bid: mode(hand).map_or(0, |m| m.limit),
                            ..s.stakes
                        };
                        Change {
                            weight: w,
                            points: s.dd.settle(seat, &stakes).seeger_fabian(),
                        }
                    })
                    .collect()
            };
            Candidate {
                game,
                spitzen: spitzen(game, view.hand),
                trumpf: view.hand & game.trumps(),
                standing,
                losers,
                pickup: mode(false),
                hand: mode(true),
                pickup_changes: changes(false),
                hand_changes: changes(true),
            }
        })
        .collect();
    let (rule_game, rule_limit) = policy::choose_game(view.hand);
    let bids = bid_options(seat, &games, &finished);
    let reached = if skat_decision {
        reached_options(seat, view.bid, &games, &finished)
    } else {
        Vec::new()
    };
    Ok(HandPlan {
        bids,
        reached,
        seat,
        status: if finished.len() == worlds.len() {
            PlanStatus::Complete
        } else {
            PlanStatus::Partial
        },
        planned: worlds.len() as u32,
        finished: finished.len() as u32,
        seed,
        candidates,
        rule: RuleChoice {
            game: rule_game,
            limit: rule_limit,
            hand: policy::hand_or_pickup(view.hand) == Action::Hand,
        },
    })
}

/// The best option at every standard bid over the sampled distributions.
fn bid_options(
    seat: Seat,
    games: &[GameType],
    finished: &[(f64, &Vec<Sampled>)],
) -> Vec<BidOption> {
    let total: f64 = finished.iter().map(|(w, _)| w).sum();
    let squares: f64 = finished.iter().map(|(w, _)| w * w).sum();
    reizwerte()
        .into_iter()
        .filter_map(|bid| {
            // Settling a Null does not look at the bid: an overbid one would
            // count as won.
            (0..games.len() * 2)
                .filter(|&option| {
                    let announcement = Announcement::plain(games[option / 2]);
                    announceable(Contract::new(announcement, option % 2 == 1), bid)
                })
                .map(|option| {
                    let (mut score, mut square, mut won) = (0.0, 0.0, 0.0);
                    for &(w, s) in finished {
                        let s = &s[option];
                        let result = s.dd.settle(seat, &Stakes { bid, ..s.stakes });
                        let points = f64::from(result.seeger_fabian()[seat.index()]);
                        score += w * points;
                        square += w * points * points;
                        won += w * f64::from(u8::from(result.won));
                    }
                    let score = score / total;
                    let variance = (square / total - score * score).max(0.0);
                    BidOption {
                        bid,
                        game: games[option / 2],
                        hand: option % 2 == 1,
                        win_chance: won / total,
                        expected_score: score,
                        std_error: (variance * squares).sqrt() / total,
                    }
                })
                // Ties keep the first: candidate order, pickup before Hand.
                .reduce(|a, b| {
                    if b.expected_score > a.expected_score {
                        b
                    } else {
                        a
                    }
                })
        })
        .collect()
}

/// Whether the declarer holding `bid` may announce `contract`: a Null below
/// the bid is refused (ISkO 3.4.4). A suit or Grand game may be announced even
/// if it ends up overbid.
pub(crate) fn announceable(contract: Contract, bid: u16) -> bool {
    contract.null_value().is_none_or(|value| value >= bid)
}

/// Every announceable game and mode settled against `bid`.
fn reached_options(
    seat: Seat,
    bid: u16,
    games: &[GameType],
    finished: &[(f64, &Vec<Sampled>)],
) -> Vec<ReachedOption> {
    let total: f64 = finished.iter().map(|(w, _)| w).sum();
    let squares: f64 = finished.iter().map(|(w, _)| w * w).sum();
    (0..games.len() * 2)
        .filter(|&option| {
            let announcement = Announcement::plain(games[option / 2]);
            announceable(Contract::new(announcement, option % 2 == 1), bid)
        })
        .map(|option| {
            let (mut score, mut square, mut won, mut over) = (0.0, 0.0, 0.0, 0.0);
            let changes: Vec<Change> = finished
                .iter()
                .map(|&(w, s)| {
                    let s = &s[option];
                    let result = s.dd.settle(seat, &Stakes { bid, ..s.stakes });
                    let points = f64::from(result.seeger_fabian()[seat.index()]);
                    score += w * points;
                    square += w * points * points;
                    won += w * f64::from(u8::from(result.won));
                    over += w * f64::from(u8::from(s.value < bid));
                    Change {
                        weight: w,
                        points: result.seeger_fabian(),
                    }
                })
                .collect();
            let score = score / total;
            let variance = (square / total - score * score).max(0.0);
            ReachedOption {
                game: games[option / 2],
                hand: option % 2 == 1,
                win_chance: won / total,
                expected_score: score,
                std_error: (variance * squares).sqrt() / total,
                overbid_chance: over / total,
                changes,
            }
        })
        .collect()
}

/// The reizwert limit, value range and outcome of one mode over the sampled
/// distributions.
fn estimate(seat: Seat, hand: bool, items: &[(f64, &Sampled)]) -> Option<ModeEstimate> {
    let total: f64 = items.iter().map(|(w, _)| w).sum();
    if items.is_empty() || total <= 0.0 {
        return None;
    }
    let share = |v: u16| {
        items
            .iter()
            .filter(|(_, s)| s.value >= v)
            .map(|(w, _)| w)
            .sum::<f64>()
            / total
    };
    let limit = reizwerte()
        .into_iter()
        .filter(|&v| share(v) >= LIMIT_SHARE)
        .max()
        .unwrap_or(0);
    let rows: Vec<(f64, i32, bool)> = items
        .iter()
        .map(|&(w, s)| {
            let stakes = Stakes {
                bid: limit,
                ..s.stakes
            };
            let result = s.dd.settle(seat, &stakes);
            (w, result.seeger_fabian()[seat.index()], result.won)
        })
        .collect();
    let mean =
        |f: &dyn Fn(&(f64, i32, bool)) -> f64| rows.iter().map(|r| r.0 * f(r)).sum::<f64>() / total;
    let score = mean(&|r| f64::from(r.1));
    let variance = mean(&|r| (f64::from(r.1) - score).powi(2));
    let squares: f64 = rows.iter().map(|r| r.0 * r.0).sum();
    let ess = total * total / squares;
    Some(ModeEstimate {
        hand,
        limit,
        value: Range {
            low: items.iter().map(|(_, s)| s.value).min().unwrap_or(0),
            high: items.iter().map(|(_, s)| s.value).max().unwrap_or(0),
        },
        win_chance: mean(&|r| f64::from(u8::from(r.2))),
        expected_score: score,
        std_error: (variance / ess).sqrt(),
        samples: rows.len() as u32,
    })
}

/// Solves every candidate game, pickup and Hand, in one distribution.
fn sample_world(
    view: &PlayerView,
    world: &World,
    games: &[GameType],
    meter: &mut Meter,
) -> Result<Vec<Sampled>, Interrupted> {
    meter.check_cancel()?;
    let seat = view.seat;
    let mut solvers = Solvers::default();
    let mut out = Vec::with_capacity(games.len() * 2);
    for &game in games {
        for hand in [false, true] {
            let twelve = view.hand | world.skat;
            let (own, skat) = if hand {
                (view.hand, world.skat)
            } else {
                let put = policy::discard_for(game, twelve);
                (twelve - put, put)
            };
            let mut hands = world.hands;
            hands[seat.index()] = own;
            let contract = Contract::new(Announcement::plain(game), hand);
            let position = Position {
                game,
                declarer: seat,
                hands,
                skat,
                trick: skat_core::Trick::default(),
                declarer_augen: 0,
                declarer_tricks: 0,
                tricks_played: 0,
            };
            let value = match contract.null_value() {
                Some(v) => v,
                None => {
                    let base = game.base_value().expect("suit or Grand");
                    base * (spitzen(game, twelve).map_or(0, |s| u16::from(s.count))
                        + 1
                        + u16::from(hand))
                }
            };
            let dd = solvers.solve(&position, meter)?;
            out.push(Sampled {
                value,
                dd,
                stakes: Stakes {
                    contract,
                    bid: 0,
                    spitzen: spitzen(game, twelve),
                    kontra: KontraLevel::None,
                },
            });
        }
    }
    Ok(out)
}
