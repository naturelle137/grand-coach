// SPDX-License-Identifier: EUPL-1.2

//! Checkable effects of a proposed discard in a proposed game.
//!
//! These facts do not establish that an option is better, or that a
//! guarded ten will win a trick. They use only the declarer's own cards.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use skat_core::{
    Action, Announcement, Card, CardSet, Contract, GameOutcome, GameResult, GameType, KontraLevel,
    Phase, PlayerView, Rank, Seat, Suit, kontra_eligible, settle, spitzen,
};

use crate::analysis::{Solvers, run_parallel};
use crate::budget::Meter;
use crate::declaration_plan::{DeclarationOption, DeclarationPlan};
use crate::double_dummy::{Position, Stakes};
use crate::hand_plan::{PlanError, PlanStatus};
use crate::playout::{self, Setup, Table};
use crate::preplay::Range;
use crate::sampling::{Diagnostic, HiddenCards, World};
use crate::series_odds::Change;
use crate::{Cancel, evidence, hand};

/// Two choices within this many Seeger-Fabian points count as equally good
/// even when the sample could tell them apart: no player can use less.
pub const CLOSE_FLOOR: f64 = 3.0;

/// Deals per unit of the sample budget in the three stages: every candidate,
/// then the best of each pair, then the finalists. Each stage draws fresh
/// deals, so the final estimate does not carry the luck that selected it.
const STAGE_DEALS: [u32; 3] = [8, 64, 512];
/// Of those deals, the ones in which Null is solved open-handed, per two
/// units of the sample budget.
const NULL_DEALS: [u32; 3] = [1, 4, 16];
/// Deals per sample for the announcements after a pickup, Null included, and
/// the sample budget above which there are no more: every caller's budget
/// reaches it, so discard advice, declaration advice and review compare the
/// announcements on the same deals (#889).
const ANNOUNCEMENT_DEALS: u32 = 32;
const ANNOUNCEMENT_SAMPLES: u32 = 16;
/// Sample budgets above this add nothing a learner could use.
const MAX_SAMPLES: u32 = 32;
/// Candidates beyond the best game of each pair that reach the second stage.
const SECOND_STAGE_EXTRA: usize = 32;
/// Finalists, and as many finalists that keep every trump, Bube and Ass.
const FINALISTS: (usize, usize) = (24, 8);
/// Deals solved open-handed before a trump, Bube or Ass goes to the Skat,
/// per three units of the sample budget, and the search nodes allowed for
/// each.
const OPEN_DEALS: u32 = 2;
const OPEN_NODES: u64 = 20_000_000;
/// Choices keeping those cards that the open-handed check compares with.
const OPEN_KEPT: usize = 2;
/// Deals of one parallel task.
const CHUNK: usize = 8;
/// A Null with more cards that can be forced to take a trick counts as lost
/// without a search: open-handed defenders all but always force one.
const NULL_RISK: usize = 2;
/// Search nodes allowed for one open-handed Null deal.
const NULL_NODES: u64 = 20_000_000;

/// A fact about the cards left after a discard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DiscardReason {
    /// A trump, Bube or side-suit Ass goes to the Skat: every choice that
    /// keeps all of them does clearly worse.
    ClearlyBetter {
        /// The most valuable such card of the pair.
        card: Card,
    },
    /// The pair removes the last cards of a side suit.
    Void {
        /// The suit made void.
        suit: Suit,
    },
    /// Points put in the Skat count for the declarer in a trump game.
    SecuredPoints {
        /// The points in the pair.
        points: u8,
    },
    /// A ten and its ace are both kept in a side suit.
    GuardedTen {
        /// The ten.
        ten: Card,
        /// Its ace.
        guard: Card,
    },
    /// An unguarded side-suit ten is put in the Skat.
    LooseTen {
        /// The discarded ten.
        ten: Card,
    },
    /// No trump was discarded and this many remain in hand.
    KeptTrumps {
        /// The remaining trump count.
        count: u8,
    },
    /// A discarded Null card is higher than a retained card of that suit.
    NullHigher {
        /// The discarded card.
        card: Card,
        /// The retained, lower Null card.
        lower: Card,
    },
}

impl DiscardReason {
    /// Stable identifier of the fact detector.
    pub const fn detector_id(&self) -> &'static str {
        match self {
            Self::ClearlyBetter { .. } => "discard-gap",
            Self::Void { .. } => "discard-void",
            Self::SecuredPoints { .. } => "discard-secured-points",
            Self::GuardedTen { .. } => "discard-guarded-ten",
            Self::LooseTen { .. } => "discard-loose-ten",
            Self::KeptTrumps { .. } => "discard-kept-trumps",
            Self::NullHigher { .. } => "discard-null-higher",
        }
    }

    /// Whether `chosen` lacks this property of a recommended pair, so that
    /// it may be named as the learner's mistake. `hand` holds the cards
    /// before the discard, `game` is the recommended one.
    pub fn missed_by(&self, hand: CardSet, chosen: CardSet, game: GameType) -> bool {
        match *self {
            Self::ClearlyBetter { card } => !chosen.contains(card),
            // "No suit cleared": voiding another suit is not this mistake.
            Self::Void { .. } => !reasons(hand, chosen, game)
                .unwrap_or_default()
                .iter()
                .any(|r| matches!(r, Self::Void { .. })),
            Self::SecuredPoints { points } => chosen.augen() < points,
            // Split: exactly one of the two goes to the Skat.
            Self::GuardedTen { ten, guard } => chosen.contains(ten) != chosen.contains(guard),
            Self::LooseTen { ten } => !chosen.contains(ten),
            Self::KeptTrumps { .. } => !(chosen & game.trumps()).is_empty(),
            Self::NullHigher { card, .. } => !chosen.contains(card),
        }
    }
}

/// A pair and declaration compared by sampled playouts.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiscardCandidate {
    /// Two discarded cards.
    pub cards: CardSet,
    /// Game announced after the discard.
    pub game: GameType,
    /// Whether Null is announced Ouvert.
    pub ouvert: bool,
    /// Evidence-weighted mean Seeger-Fabian score for the declarer. For a
    /// candidate dropped after an earlier stage it is the first candidate's
    /// mean minus their gap on the same deals, so differences to the first
    /// candidate always compare like with like.
    pub mean: f64,
    /// Two standard errors of the paired difference from the first
    /// candidate. `None` when fewer than two effective sampled worlds are
    /// available.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paired_margin: Option<f64>,
    /// Effective sample size after weighting the sampled worlds.
    #[cfg_attr(feature = "serde", serde(default))]
    pub effective_samples: f64,
    /// Share of the deals of its last stage in which the declarer wins.
    #[cfg_attr(feature = "serde", serde(default))]
    pub win_chance: f64,
    /// Equally good as the first candidate: the gap is within its noise
    /// margin or [`CLOSE_FLOOR`].
    #[cfg_attr(feature = "serde", serde(default))]
    pub equal: bool,
    /// Exact, independently checkable features of the option.
    pub reasons: Vec<DiscardReason>,
}

/// One discard and announcement to play out.
#[derive(Clone, Copy)]
struct Choice {
    cards: CardSet,
    announcement: Announcement,
}

/// The declarer's side of a pickup game, fixed over all sampled deals.
struct Pickup<'a> {
    view: &'a PlayerView,
    /// The ten cards and the Skat.
    twelve: CardSet,
    hidden: HiddenCards,
    tables: Vec<(GameType, Table)>,
    eligible: [bool; 3],
}

/// Sampled deals with the results of the compared choices in each; a Null
/// choice has none beyond [`NULL_DEALS`] (or if its search did not finish).
struct Stage {
    weights: Vec<f64>,
    results: Vec<Vec<Option<GameResult>>>,
}

impl<'a> Pickup<'a> {
    fn new(view: &'a PlayerView, twelve: CardSet) -> Result<Pickup<'a>, PlanError> {
        let hidden = HiddenCards::from_view(view).map_err(PlanError::Inconsistent)?;
        let tables = Announcement::all(false)
            .into_iter()
            .filter(|a| !a.ouvert)
            .map(|a| (a.game, Table::new(a.game)))
            .collect();
        let eligible =
            Seat::ALL.map(|s| view.config.kontra_re && kontra_eligible(&view.bidding, s));
        Ok(Pickup {
            view,
            twelve,
            hidden,
            tables,
            eligible,
        })
    }

    /// The result of `choice` in `world`. Suit and Grand games are played
    /// out by the rules of thumb. Null is solved open-handed, as the bidding
    /// advice does: the rules of thumb hardly defend it and would call
    /// almost any hand a Null (#828).
    fn play(
        &self,
        solvers: &mut Solvers,
        world: &World,
        choice: Choice,
        cancel: Option<&Cancel>,
    ) -> Option<GameResult> {
        let game = choice.announcement.game;
        if game == GameType::Null {
            if hand::null_risk_cards(self.twelve - choice.cards).len() > NULL_RISK {
                return Some(settle(&GameOutcome {
                    declarer: self.view.seat,
                    contract: Contract::new(choice.announcement, false),
                    bid: self.view.bid,
                    spitzen: None,
                    declarer_augen: 0,
                    declarer_tricks: 1,
                    tricks_played: 1,
                    kontra: KontraLevel::None,
                }));
            }
            return self.solve(solvers, world, choice, NULL_NODES, cancel);
        }
        let mut hands = world.hands;
        hands[self.view.seat.index()] = self.twelve - choice.cards;
        let table = &self
            .tables
            .iter()
            .find(|t| t.0 == game)
            .expect("every game")
            .1;
        Some(playout::play(&Setup {
            table,
            hands,
            skat: choice.cards,
            declarer: self.view.seat,
            contract: Contract::new(choice.announcement, false),
            bid: self.view.bid,
            kontra_eligible: self.eligible,
        }))
    }

    /// The double-dummy result of `choice` in `world`; `None` if the search
    /// did not finish.
    fn solve(
        &self,
        solvers: &mut Solvers,
        world: &World,
        choice: Choice,
        nodes: u64,
        cancel: Option<&Cancel>,
    ) -> Option<GameResult> {
        let mut meter = Meter::new(nodes, cancel.cloned());
        let mut hands = world.hands;
        hands[self.view.seat.index()] = self.twelve - choice.cards;
        let game = choice.announcement.game;
        let position = Position {
            game,
            declarer: self.view.seat,
            hands,
            skat: choice.cards,
            trick: skat_core::Trick::default(),
            declarer_augen: 0,
            declarer_tricks: 0,
            tricks_played: 0,
        };
        let value = solvers.solve(&position, &mut meter).ok()?;
        Some(value.settle(
            self.view.seat,
            &Stakes {
                contract: Contract::new(choice.announcement, false),
                bid: self.view.bid,
                spitzen: spitzen(game, self.twelve),
                kontra: KontraLevel::None,
            },
        ))
    }

    /// Whether open-handed (double-dummy) play also prefers `given`, which
    /// puts a trump, Bube or Ass away, to each of `kept`, the best choices of
    /// the same game that keep them. The rules of thumb run a kept trump Ass
    /// into the Buben and so favour discarding it (#828). Another game is no
    /// yardstick: open-handed defenders beat nearly every Null.
    fn open_play_prefers(
        &self,
        given: Choice,
        kept: &[Choice],
        deals: u32,
        seed: u64,
        cancel: Option<&Cancel>,
    ) -> bool {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        rng.set_stream(3);
        let worlds: Vec<World> = (0..deals).map(|_| self.hidden.sample(&mut rng)).collect();
        let gaps = run_parallel(&worlds, |world| {
            let mut solvers = Solvers::default();
            let mut score = |choice: Choice| {
                let result = self.solve(&mut solvers, world, choice, OPEN_NODES, cancel)?;
                Some(f64::from(result.seeger_fabian()[self.view.seat.index()]))
            };
            let given = score(given)?;
            let gaps: Option<Vec<f64>> = kept.iter().map(|&k| Some(given - score(k)?)).collect();
            Some((evidence::weight(self.view, world), gaps?))
        });
        // An unfinished deal is left out; with none finished nothing is proven.
        let gaps: Vec<_> = gaps.into_iter().flatten().collect();
        !gaps.is_empty()
            && (0..kept.len()).all(|k| gaps.iter().map(|(w, g)| w * g[k]).sum::<f64>() > 0.0)
    }

    /// Plays every choice in the same fresh deals of stage `stream`.
    fn compare(
        &self,
        choices: &[Choice],
        deals: u32,
        null_deals: u32,
        seed: u64,
        stream: u64,
        cancel: Option<&Cancel>,
    ) -> Option<Stage> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        rng.set_stream(stream);
        let worlds: Vec<World> = (0..deals).map(|_| self.hidden.sample(&mut rng)).collect();
        let chunks: Vec<(usize, &[World])> = worlds.chunks(CHUNK).enumerate().collect();
        let rows = run_parallel(&chunks, |&(chunk, worlds)| {
            worlds
                .iter()
                .enumerate()
                .take_while(|_| !cancel.is_some_and(Cancel::is_cancelled))
                .map(|(i, world)| {
                    let weight = evidence::weight(self.view, world);
                    let null = chunk * CHUNK + i < null_deals as usize;
                    // Plain and Ouvert Null are one open-handed search.
                    let mut solvers = Solvers::default();
                    let results = choices
                        .iter()
                        .map(|&c| {
                            (null || c.announcement.game != GameType::Null)
                                .then(|| self.play(&mut solvers, world, c, cancel))
                                .flatten()
                        })
                        .collect();
                    (weight, results)
                })
                .collect::<Vec<(f64, Vec<Option<GameResult>>)>>()
        });
        if cancel.is_some_and(Cancel::is_cancelled) {
            return None;
        }
        let (weights, results): (Vec<f64>, Vec<_>) =
            rows.into_iter().flatten().filter(|r| r.0 > 0.0).unzip();
        (!weights.is_empty()).then_some(Stage { weights, results })
    }
}

impl Stage {
    /// Weight and declarer score of every deal that has a result of `index`.
    fn scores(&self, seat: Seat, index: usize) -> impl Iterator<Item = (f64, f64)> + Clone {
        self.weights
            .iter()
            .zip(&self.results)
            .filter_map(move |(&w, r)| {
                r[index].map(|r| (w, f64::from(r.seeger_fabian()[seat.index()])))
            })
    }

    /// Weighted share of the deals of `index` the declarer wins.
    fn win_chance(&self, index: usize) -> f64 {
        let (mut won, mut total) = (0.0, 0.0);
        for (&w, r) in self.weights.iter().zip(&self.results) {
            if let Some(result) = r[index] {
                total += w;
                won += w * f64::from(u8::from(result.won));
            }
        }
        if total > 0.0 { won / total } else { 0.0 }
    }

    fn effective(&self, seat: Seat, index: usize) -> f64 {
        let total: f64 = self.scores(seat, index).map(|r| r.0).sum();
        let squares: f64 = self.scores(seat, index).map(|r| r.0 * r.0).sum();
        if squares > 0.0 {
            total * total / squares
        } else {
            0.0
        }
    }

    /// Mean score of `index`; a choice without a single result ranks last.
    fn mean(&self, seat: Seat, index: usize) -> f64 {
        let total: f64 = self.scores(seat, index).map(|r| r.0).sum();
        if total > 0.0 {
            self.scores(seat, index).map(|(w, x)| w * x).sum::<f64>() / total
        } else {
            f64::MIN
        }
    }

    /// How much choice `a` is ahead of `b` in the deals that have both, and
    /// two standard errors of that difference.
    fn paired(&self, seat: Seat, a: usize, b: usize) -> (f64, Option<f64>) {
        let score = move |r: GameResult| f64::from(r.seeger_fabian()[seat.index()]);
        paired(
            self.weights
                .iter()
                .zip(&self.results)
                .filter_map(move |(&w, r)| Some((w, score(r[a]?) - score(r[b]?)))),
        )
    }
}

/// Weighted mean and two standard errors of per-deal differences.
fn paired(deltas: impl Iterator<Item = (f64, f64)> + Clone) -> (f64, Option<f64>) {
    let weights: f64 = deltas.clone().map(|d| d.0).sum();
    let squares: f64 = deltas.clone().map(|d| d.0 * d.0).sum();
    if weights <= 0.0 || squares <= 0.0 {
        return (0.0, None);
    }
    let gap = deltas.clone().map(|(w, d)| w * d).sum::<f64>() / weights;
    let effective = weights * weights / squares;
    if effective < 2.0 {
        return (gap, None);
    }
    let variance = deltas.map(|(w, d)| w * (d - gap).powi(2)).sum::<f64>() / weights;
    (gap, Some(2.0 * (variance / (effective - 1.0)).sqrt()))
}

/// Whether a gap lies within its noise margin or [`CLOSE_FLOOR`].
fn close((gap, margin): (f64, Option<f64>)) -> bool {
    gap <= margin.unwrap_or(f64::INFINITY).max(CLOSE_FLOOR)
}

/// Whether `other` is as good as `leader` in a plan of
/// [`announcement_plan`]: their gap, deal by deal, is within its noise
/// margin or [`CLOSE_FLOOR`].
pub fn equally_good(leader: &DeclarationOption, other: &DeclarationOption, seat: Seat) -> bool {
    let points = |c: &Change| f64::from(c.points[seat.index()]);
    close(paired(
        leader
            .changes
            .iter()
            .zip(&other.changes)
            .map(|(a, b)| (a.weight, points(a) - points(b))),
    ))
}

/// The trumps, Buben and side-suit Asse among `cards`: what a player gives
/// to the Skat only for a proven reason. None in Null.
pub fn precious(cards: CardSet, game: GameType) -> CardSet {
    if game == GameType::Null {
        return CardSet::EMPTY;
    }
    cards
        .iter()
        .filter(|&c| game.is_trump(c) || matches!(c.rank(), Rank::Bube | Rank::Ass))
        .collect()
}

/// The order among equally good choices, the most natural first: keep trumps,
/// Buben and Asse; announce the game with the most trumps; void suits; put
/// Augen away. The same hand therefore gets the same advice.
fn convention(twelve: CardSet, choice: Choice) -> impl Ord {
    let game = choice.announcement.game;
    let remaining = twelve - choice.cards;
    let voids = Suit::ALL
        .into_iter()
        .filter(|s| {
            let side = s.cards() - game.trumps();
            !(twelve & side).is_empty() && (remaining & side).is_empty()
        })
        .count();
    let augen = if game == GameType::Null {
        0
    } else {
        choice.cards.augen()
    };
    let strength = match game {
        GameType::Farbe(suit) => (0, 32 - (remaining & game.trumps()).len(), suit as usize),
        GameType::Grand => (1, 0, 0),
        GameType::Null => (2, 0, usize::from(choice.announcement.ouvert)),
    };
    let cards: Vec<_> = choice.cards.iter().map(Card::index).collect();
    (
        precious(choice.cards, game).len(),
        strength,
        std::cmp::Reverse(voids),
        std::cmp::Reverse(augen),
        cards,
    )
}

/// The named choice among `finalists` of a stage and whether it gives a
/// trump, Bube or Ass away. Such a choice is named only if it beats every
/// finalist that keeps them by more than the noise margin, and `open_play`
/// agrees; otherwise the most natural of the choices equal to the best one is
/// named.
fn name(
    stage: &Stage,
    seat: Seat,
    twelve: CardSet,
    finalists: &[(usize, Choice)],
    means: &[f64],
    open_play: impl Fn(Choice) -> bool,
) -> usize {
    let gives =
        |i: usize| !precious(finalists[i].1.cards, finalists[i].1.announcement.game).is_empty();
    let top = |allow: &dyn Fn(usize) -> bool| {
        (0..finalists.len())
            .filter(|&i| allow(i))
            .max_by(|&a, &b| means[a].total_cmp(&means[b]).then(b.cmp(&a)))
    };
    let best = top(&|_| true).expect("a finalist");
    let kept = top(&|i| !gives(i));
    // Stricter than "not close": a larger evaluation must still confirm it.
    let confirmed = gives(best)
        && kept.is_some_and(|k| {
            let (gap, margin) = stage.paired(seat, finalists[best].0, finalists[k].0);
            margin.is_some_and(|m| gap > m + CLOSE_FLOOR) && open_play(finalists[best].1)
        });
    let leader = match kept {
        Some(k) if !confirmed => k,
        _ => best,
    };
    (0..finalists.len())
        .filter(|&i| gives(i) == gives(leader))
        .filter(|&i| close(stage.paired(seat, finalists[leader].0, finalists[i].0)))
        .min_by_key(|&i| convention(twelve, finalists[i].1))
        .unwrap_or(leader)
}

/// The legal pickup announcements of `view`'s bid.
fn announcements(view: &PlayerView) -> Vec<Announcement> {
    Announcement::all(false)
        .into_iter()
        .filter(|&a| {
            Contract::new(a, false)
                .null_value()
                .is_none_or(|value| value >= view.bid)
        })
        .collect()
}

/// Indices of `values` in falling order, ties in index order.
fn falling(values: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[b].total_cmp(&values[a]).then(a.cmp(&b)));
    order
}

/// Compares each legal pair with each legal pickup announcement and returns
/// the named choice first, the rest by their estimate. Every seat plays the
/// shared baseline. The comparison narrows in three stages
/// ([`STAGE_DEALS`] times `samples` deals), all on the same deals within a
/// stage. `None` means the view or its public history was invalid, the
/// budget was zero, or the work was cancelled; incomplete comparisons are
/// never returned as a ranking.
pub fn rank(
    view: &PlayerView,
    samples: u32,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<Vec<DiscardCandidate>> {
    if samples == 0
        || view.phase != Phase::Druecken
        || view.current_seat != Some(view.seat)
        || view.declarer != Some(view.seat)
        || view.hand.len() != 12
    {
        return None;
    }
    let pairs: Vec<_> = view
        .legal_actions
        .iter()
        .map(|a| match a {
            Action::Discard(c) if c.len() == 2 && c.is_subset(view.hand) => Some(*c),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if pairs.len() != 66
        || pairs
            .iter()
            .enumerate()
            .any(|(i, p)| pairs[..i].contains(p))
    {
        return None;
    }
    let pickup = Pickup::new(view, view.hand).ok()?;
    let games = announcements(view);
    let choices: Vec<Choice> = pairs
        .iter()
        .flat_map(|&cards| {
            games.iter().map(move |&announcement| Choice {
                cards,
                announcement,
            })
        })
        .collect();
    let deals = STAGE_DEALS.map(|d| d * samples.min(MAX_SAMPLES));
    let null_deals = NULL_DEALS.map(|d| (d * samples.min(MAX_SAMPLES)).div_ceil(2));
    let seat = view.seat;

    let first = pickup.compare(&choices, deals[0], null_deals[0], seed, 0, cancel)?;
    let first_means: Vec<f64> = (0..choices.len()).map(|i| first.mean(seat, i)).collect();
    let order = falling(&first_means);
    // The best game of every pair, so that each pair a learner may choose
    // has a second-stage estimate, and the best of the rest.
    let mut second: Vec<usize> = Vec::new();
    for &i in &order {
        if !second.iter().any(|&j| choices[j].cards == choices[i].cards) {
            second.push(i);
        }
    }
    let extra: Vec<usize> = order
        .iter()
        .copied()
        .filter(|i| !second.contains(i))
        .take(SECOND_STAGE_EXTRA)
        .collect();
    second.extend(extra);
    second.sort_unstable();
    let compared: Vec<Choice> = second.iter().map(|&i| choices[i]).collect();
    let middle = pickup.compare(&compared, deals[1], null_deals[1], seed, 1, cancel)?;
    let middle_means: Vec<f64> = (0..compared.len()).map(|i| middle.mean(seat, i)).collect();

    let order = falling(&middle_means);
    let mut finalists: Vec<usize> = order.iter().copied().take(FINALISTS.0).collect();
    let kept: Vec<usize> = order
        .iter()
        .copied()
        .filter(|&i| precious(compared[i].cards, compared[i].announcement.game).is_empty())
        .take(FINALISTS.1)
        .filter(|i| !finalists.contains(i))
        .collect();
    finalists.extend(kept);
    let last_choices: Vec<Choice> = finalists.iter().map(|&i| compared[i]).collect();
    let last = pickup.compare(&last_choices, deals[2], null_deals[2], seed, 2, cancel)?;
    let last_means: Vec<f64> = (0..last_choices.len())
        .map(|i| last.mean(seat, i))
        .collect();
    let entries: Vec<(usize, Choice)> = last_choices.iter().copied().enumerate().collect();
    let open_deals = (OPEN_DEALS * samples.min(MAX_SAMPLES)).div_ceil(3);
    let named = name(&last, seat, view.hand, &entries, &last_means, |given| {
        let game = given.announcement.game;
        let kept: Vec<Choice> = falling(&middle_means)
            .into_iter()
            .map(|i| compared[i])
            .filter(|c| c.announcement.game == game && precious(c.cards, game).is_empty())
            .take(OPEN_KEPT)
            .collect();
        pickup.open_play_prefers(given, &kept, open_deals, seed, cancel)
    });
    if cancel.is_some_and(Cancel::is_cancelled) {
        return None;
    }

    let top = last_means[named];
    // The named choice's place in the second stage, to compare the others.
    let anchor = finalists[named];
    let first_anchor = second[anchor];
    let candidates: Vec<DiscardCandidate> = choices
        .iter()
        .enumerate()
        .map(|(index, &choice)| {
            let middle_index = second.binary_search(&index).ok();
            let last_index = middle_index.and_then(|m| finalists.iter().position(|&f| f == m));
            let (effective, gap, win_chance) = match (last_index, middle_index) {
                (Some(l), _) => (
                    last.effective(seat, l),
                    last.paired(seat, named, l),
                    last.win_chance(l),
                ),
                (None, Some(m)) => (
                    middle.effective(seat, m),
                    middle.paired(seat, anchor, m),
                    middle.win_chance(m),
                ),
                (None, None) => (
                    first.effective(seat, index),
                    first.paired(seat, first_anchor, index),
                    first.win_chance(index),
                ),
            };
            let mut reasons =
                reasons(view.hand, choice.cards, choice.announcement.game).unwrap_or_default();
            if index == first_anchor
                && let Some(card) = precious(choice.cards, choice.announcement.game)
                    .iter()
                    .max_by_key(|c| (c.augen(), c.rank() == Rank::Bube))
            {
                reasons.insert(0, DiscardReason::ClearlyBetter { card });
            }
            DiscardCandidate {
                cards: choice.cards,
                game: choice.announcement.game,
                ouvert: choice.announcement.ouvert,
                mean: top - gap.0,
                paired_margin: gap.1,
                effective_samples: effective,
                win_chance,
                equal: index != first_anchor && last_index.is_some() && close(gap),
                reasons,
            }
        })
        .collect();
    let mut candidates = candidates;
    let mut named = candidates.remove(first_anchor);
    // The game of the laid-away pair is named as at the Ansage, on the same
    // deals, so that the two advices cannot name different games (#889).
    let announced = pickup
        .announcements(named.cards, &games, samples, cancel)
        .ok()?
        .options
        .first()?
        .announcement;
    if (announced.game, announced.ouvert) != (named.game, named.ouvert) {
        candidates.retain(|c| {
            (c.cards, c.game, c.ouvert) != (named.cards, announced.game, announced.ouvert)
        });
        for c in candidates.iter_mut().filter(|c| c.cards == named.cards) {
            c.equal = false;
        }
        named.game = announced.game;
        named.ouvert = announced.ouvert;
        named.reasons = reasons(view.hand, named.cards, named.game).unwrap_or_default();
    }
    // A choice that gives a trump, Bube or Ass away without the proof the
    // named one would need is never offered as equally good.
    let gives = !precious(named.cards, named.game).is_empty();
    for candidate in &mut candidates {
        candidate.equal &= gives || precious(candidate.cards, candidate.game).is_empty();
    }
    candidates.sort_by(|a, b| b.mean.total_cmp(&a.mean));
    candidates.insert(0, named);
    Some(candidates)
}

/// The announcements after a pickup, compared by the same playouts as
/// [`rank`], so that the advice at the Ansage rests on the same evaluation as
/// the advice at the discard (#828). The deals depend only on the cards and
/// the bid, not on the caller. The named announcement is first.
pub fn announcement_plan(
    view: &PlayerView,
    samples: u32,
    cancel: Option<&Cancel>,
) -> Result<DeclarationPlan, PlanError> {
    let (Phase::Ansage, Some(skat), Some(false)) = (view.phase, view.own_skat, view.hand_game)
    else {
        return Err(PlanError::NotBidding);
    };
    if view.declarer != Some(view.seat) || view.hand.len() != 10 {
        return Err(PlanError::NotBidding);
    }
    let games: Vec<Announcement> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Announce(a) => Some(*a),
            _ => None,
        })
        .collect();
    if games.is_empty() {
        return Err(PlanError::NotBidding);
    }
    Pickup::new(view, view.hand | skat)?.announcements(skat, &games, samples, cancel)
}

impl Pickup<'_> {
    /// Every announcement of `games` with `skat` laid away, the named one
    /// first.
    fn announcements(
        &self,
        skat: CardSet,
        games: &[Announcement],
        samples: u32,
        cancel: Option<&Cancel>,
    ) -> Result<DeclarationPlan, PlanError> {
        let (view, twelve) = (self.view, self.twelve);
        let mut choices: Vec<Choice> = games
            .iter()
            .map(|&announcement| Choice {
                cards: skat,
                announcement,
            })
            .collect();
        choices.sort_by_key(|&c| convention(twelve, c));
        let planned = ANNOUNCEMENT_DEALS * samples.clamp(1, ANNOUNCEMENT_SAMPLES);
        let seed = u64::from(twelve.bits())
            ^ (u64::from(skat.bits()) << 32)
            ^ u64::from(view.bid).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let stage = self
            .compare(&choices, planned, planned, seed, 2, cancel)
            .ok_or_else(|| {
                if cancel.is_some_and(Cancel::is_cancelled) {
                    PlanError::Cancelled
                } else {
                    PlanError::Inconsistent(vec![Diagnostic::NoConsistentDeal])
                }
            })?;
        let seat = view.seat;
        // Only deals in which every announcement has a result, so that the
        // options stay comparable deal by deal.
        let deals: Vec<(f64, Vec<GameResult>)> = stage
            .weights
            .iter()
            .zip(&stage.results)
            .filter_map(|(&w, r)| Some((w, r.iter().copied().collect::<Option<Vec<_>>>()?)))
            .collect();
        let total: f64 = deals.iter().map(|d| d.0).sum();
        let effective = total * total / deals.iter().map(|d| d.0 * d.0).sum::<f64>();
        let mut options: Vec<DeclarationOption> = choices
            .iter()
            .enumerate()
            .map(|(index, choice)| {
                let rows = || deals.iter().map(move |(w, r)| (*w, &r[index]));
                let mean = |f: &dyn Fn(&GameResult) -> f64| {
                    rows().map(|(w, r)| w * f(r)).sum::<f64>() / total
                };
                let score = mean(&|r| f64::from(r.seeger_fabian()[seat.index()]));
                let variance =
                    mean(&|r| (f64::from(r.seeger_fabian()[seat.index()]) - score).powi(2));
                DeclarationOption {
                    announcement: choice.announcement,
                    spitzen: spitzen(choice.announcement.game, twelve),
                    win_chance: mean(&|r| f64::from(u8::from(r.won))),
                    overbid_chance: mean(&|r| f64::from(u8::from(r.ueberreizt))),
                    value: Range {
                        low: rows().map(|(_, r)| r.game_value).min().unwrap_or(0),
                        high: rows().map(|(_, r)| r.game_value).max().unwrap_or(0),
                    },
                    expected_score: score,
                    std_error: (variance / effective).sqrt(),
                    samples: deals.len() as u32,
                    changes: rows()
                        .map(|(weight, r)| Change {
                            weight,
                            points: r.seeger_fabian(),
                        })
                        .collect(),
                }
            })
            .collect();
        let means: Vec<f64> = options.iter().map(|o| o.expected_score).collect();
        let entries: Vec<(usize, Choice)> = choices.iter().copied().enumerate().collect();
        // The discard is made: only the game is left to name.
        let leader = falling(&means)[0];
        let named = entries
            .iter()
            .filter(|&&(i, _)| close(stage.paired(seat, leader, i)))
            .min_by_key(|&&(_, c)| convention(twelve, c))
            .map_or(leader, |&(i, _)| i);
        let named = options.remove(named);
        options.sort_by(|a, b| b.expected_score.total_cmp(&a.expected_score));
        options.insert(0, named);
        Ok(DeclarationPlan {
            seat,
            hand_game: false,
            bid: view.bid,
            status: if deals.len() == stage.weights.len() {
                PlanStatus::Complete
            } else {
                PlanStatus::Partial
            },
            planned,
            finished: deals.len() as u32,
            options,
        })
    }
}

/// Facts for a two-card subset of the held cards. Does not rank options.
pub fn reasons(hand: CardSet, pair: CardSet, game: GameType) -> Option<Vec<DiscardReason>> {
    if pair.len() != 2 || !pair.is_subset(hand) {
        return None;
    }
    let remaining = hand - pair;
    let mut facts = Vec::new();
    for suit in Suit::ALL {
        let side = if game == GameType::Null {
            suit.cards()
        } else {
            suit.cards() - game.trumps()
        };
        if !(hand & side).is_empty() && (remaining & side).is_empty() {
            facts.push(DiscardReason::Void { suit });
        }
    }
    if game != GameType::Null {
        for ten in pair
            .iter()
            .filter(|c| c.rank() == Rank::Zehn && !game.trumps().contains(*c))
        {
            if !hand.contains(Card::new(ten.suit(), Rank::Ass)) {
                facts.push(DiscardReason::LooseTen { ten });
            }
        }
        if pair.augen() > 0 {
            facts.push(DiscardReason::SecuredPoints {
                points: pair.augen(),
            });
        }
        for suit in Suit::ALL {
            let ten = Card::new(suit, Rank::Zehn);
            let guard = Card::new(suit, Rank::Ass);
            if !game.trumps().contains(ten) && remaining.contains(ten) && remaining.contains(guard)
            {
                facts.push(DiscardReason::GuardedTen { ten, guard });
            }
        }
        let trumps = game.trumps();
        let count = (remaining & trumps).len();
        if (pair & trumps).is_empty() && count > 0 {
            facts.push(DiscardReason::KeptTrumps { count: count as u8 });
        }
    } else {
        // Null rank is 7, 8, 9, 10, J, Q, K, A, matching Rank's order.
        for card in pair.iter() {
            if let Some(lower) = remaining
                .iter()
                .find(|c| c.suit() == card.suit() && c.rank() < card.rank())
            {
                facts.push(DiscardReason::NullHigher { card, lower });
            }
        }
    }
    Some(facts)
}

#[cfg(test)]
mod paired_tests {
    use super::{CLOSE_FLOOR, close, paired};

    #[test]
    fn paired_differences_respect_weights_and_require_more_than_one_world() {
        assert_eq!(paired([(1.0, 10.0)].into_iter()), (10.0, None));
        // Differences 10, 14 and 18, weights 1, 2 and 1: mean 14,
        // variance 8, effective sample size 16/6.
        let (gap, margin) = paired([(1.0, 10.0), (2.0, 14.0), (1.0, 18.0)].into_iter());
        let expected = 2.0 * (8.0_f64 / (16.0 / 6.0 - 1.0)).sqrt();
        assert!((gap - 14.0).abs() < 1e-12);
        assert!((margin.unwrap() - expected).abs() < 1e-12);
    }

    #[test]
    fn close_follows_the_margin_and_never_falls_below_the_floor() {
        assert!(close((CLOSE_FLOOR, Some(0.1))));
        assert!(!close((CLOSE_FLOOR + 0.1, Some(0.1))));
        assert!(close((9.0, Some(9.0))));
        assert!(!close((9.0, Some(8.9))));
        // Without a margin nothing can be told apart.
        assert!(close((40.0, None)));
    }
}
