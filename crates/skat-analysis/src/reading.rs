// SPDX-License-Identifier: EUPL-1.2

//! Card reading: where a hidden card probably sits, how sure that is, which
//! observation says so, and whether the answer changes the best action.
//!
//! Everything is read from the seat's own information set. The likelihood of
//! a card is its weighted share of sampled distributions
//! ([`crate::sampling`], conditioned on the declarer for a defender in card
//! play, [`crate::declarer`]; weights from [`crate::evidence`]), taken over
//! its own larger sample ([`LIKELIHOOD_SAMPLES`]) so it does not depend on how
//! many distributions the options were evaluated on. The evidence is found by
//! leave-one-out: the bidding observation whose removal, or the declarer
//! model whose absence, lowers the likelihood most is the one that moves the
//! location. A proven void is a hard constraint of the sampler and is named
//! first.
//!
//! What a card is worth knowing comes from the same evaluated distributions
//! as the option comparison: the stake of a card is the expected gain of
//! choosing the best option per place of the card instead of the best option
//! overall, counting only gains clearly beyond the paired noise.

use skat_core::{Action, Card, CardSet, GameType, PlayerView, Seat, legal_cards};

use crate::analysis::{option_utilities, own_worlds, own_worlds_for};
use crate::budget::{Budget, Cancel};
use crate::declarer::HiddenModel;
use crate::evidence::{self, Evidence, Factor, PlaySignal};
use crate::sampling::{HiddenCards, Place, Slot, World};

/// Distributions the likelihoods are read from (all of them if fewer exist).
pub const LIKELIHOOD_SAMPLES: usize = 400;

/// Smallest chance that gets a likelihood word at all.
pub const RATHER: f64 = 0.6;

/// Smallest chance of "very probable".
pub const VERY_LIKELY: f64 = 0.85;

/// Fewest evaluated distributions a stake is estimated from.
pub const MIN_EVALUATED: usize = 8;

/// Fewest distributions of one place a gain is estimated from.
const MIN_PLACE_WORLDS: usize = 3;

/// A gain counts only beyond this many standard errors of its paired
/// difference (the coach's comparison margin).
const MARGIN_SE: f64 = 1.0;

/// Gains below this many points are ties (the coach's tie threshold).
const TIE_POINTS: f64 = 1.0;

/// A bidding observation names the location only if removing it lowers the
/// chance by at least this much.
pub const EVIDENCE_SHIFT: f64 = 0.03;

/// Points by which the gap between two cards must depend on a location for a
/// reading mistake.
pub const DECIDING_GAP: f64 = 2.0;
/// Most points the weaker card may still lose with the card elsewhere: the
/// review says it would then have cost little.
pub const LITTLE_GAP: f64 = 5.0;

/// Most readings one analysis keeps.
const KEPT: usize = 6;

/// Stream of the likelihood samples, apart from the evaluation samples.
const READING_STREAM: u64 = 0x7265_6164_6361_7264;

/// How sure the location is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Likelihood {
    /// Proven by the rules and the cards seen.
    Certain,
    /// Chance of at least [`VERY_LIKELY`].
    VeryLikely,
    /// Chance of at least [`RATHER`].
    Rather,
}

impl Likelihood {
    /// The word for `chance`, `proven` if the hard constraints leave one
    /// place. `None` below [`RATHER`].
    pub fn of(chance: f64, proven: bool) -> Option<Likelihood> {
        if proven {
            Some(Likelihood::Certain)
        } else if chance >= VERY_LIKELY {
            Some(Likelihood::VeryLikely)
        } else if chance >= RATHER {
            Some(Likelihood::Rather)
        } else {
            None
        }
    }
}

/// The observation that moves a card's location most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Cause {
    /// `seat` did not follow suit, so the card cannot be there.
    Void {
        /// The seat that cannot hold it.
        seat: Seat,
    },
    /// `seat` bid or held up to `value`.
    Bid {
        /// The bidder.
        seat: Seat,
        /// Highest value it bid or held.
        value: u16,
    },
    /// `seat` passed instead of bidding `value`.
    Pass {
        /// The passer.
        seat: Seat,
        /// The value it did not bid.
        value: u16,
    },
    /// What the declarer bid and announced ([`crate::declarer`]).
    Declarer {
        /// The declarer.
        seat: Seat,
    },
    /// The viewer declares and faces Kontra: a defender holds what it takes
    /// to say it ([`crate::declarer`]).
    Kontra,
    /// `seat` played `card` in a way the card policy would rarely do with
    /// the card elsewhere.
    Play {
        /// Who played.
        seat: Seat,
        /// The card played.
        card: Card,
        /// How it looked.
        signal: PlaySignal,
    },
    /// The declarer put two cards away.
    Druecken {
        /// The declarer.
        seat: Seat,
    },
    /// No single observation: the cards seen leave no other place.
    Counting,
}

/// Where one hidden card probably is.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CardReading {
    /// The hidden card.
    pub card: Card,
    /// Its most likely place.
    pub place: Place,
    /// Weighted share of the distributions with the card there.
    pub chance: f64,
    /// The chance in words.
    pub likelihood: Likelihood,
    /// Expected Seeger-Fabian points of knowing the place: how much the best
    /// option per place beats the best option overall. 0 if too few
    /// distributions were evaluated.
    pub stake: f64,
    /// The observation behind the place.
    pub cause: Cause,
}

impl CardReading {
    /// `true` if a Null play placed the card: a card played under the trick
    /// or a suit thrown off.
    pub fn is_null_signal(&self) -> bool {
        matches!(
            self.cause,
            Cause::Play {
                signal: PlaySignal::Under { .. } | PlaySignal::Throw,
                ..
            }
        )
    }
}

/// One evaluated distribution: its weight and the utility of every option
/// (`None`: not evaluated there).
pub(crate) struct Evaluated<'a> {
    pub worlds: &'a [World],
    pub weights: &'a [f64],
    pub utilities: &'a [Vec<Option<f64>>],
}

/// The likelihood of every card the seat has not seen and some place is
/// likely for. Sorted by stake, most valuable first, then by chance.
pub(crate) fn read(
    view: &PlayerView,
    model: &Evidence<'_>,
    hidden: &HiddenCards,
    evaluated: &Evaluated<'_>,
    seed: u64,
) -> Vec<CardReading> {
    let (worlds, enumerated) = likelihood_worlds(view, hidden, seed);
    let uniform = uniform_worlds(view, model, hidden, enumerated, seed);
    let applied: Vec<u64> = worlds.iter().map(|w| model.applied(w)).collect();
    let mut out = read_all(
        view,
        model,
        hidden,
        evaluated,
        &worlds,
        &applied,
        enumerated,
        uniform.as_ref(),
    );
    out.sort_by(|a, b| {
        b.stake
            .total_cmp(&a.stake)
            .then(b.chance.total_cmp(&a.chance))
            .then(a.card.index().cmp(&b.card.index()))
    });
    // Null keeps every card a play signal places: the coach names those even
    // without a stake.
    let rest = out.split_off(KEPT.min(out.len()));
    out.extend(rest.into_iter().filter(CardReading::is_null_signal));
    out
}

/// The distributions card likelihoods are read from.
fn likelihood_worlds(view: &PlayerView, hidden: &HiddenCards, seed: u64) -> (Vec<World>, bool) {
    let seed = seed ^ READING_STREAM;
    let model = HiddenModel::default();
    own_worlds_for(view, hidden, LIKELIHOOD_SAMPLES, seed, model)
}

/// The same draws without the declarer model and their weights, to name the
/// model as evidence; `None` if it does not condition the draws.
fn uniform_worlds(
    view: &PlayerView,
    model: &Evidence<'_>,
    hidden: &HiddenCards,
    enumerated: bool,
    seed: u64,
) -> Option<(Vec<World>, Vec<f64>)> {
    (HiddenModel::default().conditions(view) && !enumerated).then(|| {
        let (worlds, _) = own_worlds(hidden, LIKELIHOOD_SAMPLES, seed ^ READING_STREAM);
        let weights = worlds.iter().map(|w| model.weight(w)).collect();
        (worlds, weights)
    })
}

/// A reading for every hidden card some place is likely for.
#[allow(clippy::too_many_arguments)]
fn read_all(
    view: &PlayerView,
    model: &Evidence<'_>,
    hidden: &HiddenCards,
    evaluated: &Evaluated<'_>,
    worlds: &[World],
    applied: &[u64],
    enumerated: bool,
    uniform: Option<&(Vec<World>, Vec<f64>)>,
) -> Vec<CardReading> {
    let weights: Vec<f64> = applied.iter().map(|&m| model.weight_of(m)).collect();
    let present = applied.iter().fold(0u64, |a, &m| a | m);
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let slots = hidden.slots();
    let place_of = |world: &World, card: Card, slot: usize| match slots[slot].place {
        Place::Seat(seat) => world.hands[seat.index()].contains(card),
        Place::Skat => world.skat.contains(card),
    };
    let signals = evidence::signals(&view.bidding);
    let mut out = Vec::new();
    for card in hidden.unseen() {
        let mass: Vec<f64> = (0..slots.len())
            .map(|s| {
                worlds
                    .iter()
                    .zip(&weights)
                    .filter(|(w, _)| place_of(w, card, s))
                    .map(|(_, &w)| w)
                    .sum()
            })
            .collect();
        let Some((best, &top)) = mass.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)) else {
            continue;
        };
        let chance = top / total;
        let allowed: Vec<usize> = (0..slots.len())
            .filter(|&s| slots[s].allowed.contains(card))
            .collect();
        let proven = allowed.len() == 1 || (enumerated && chance >= 1.0 - 1e-12);
        let Some(likelihood) = Likelihood::of(chance, proven) else {
            continue;
        };
        let place = slots[best].place;
        let stake = stake(view, evaluated, card, place);
        let excluded = slots.iter().find_map(|s| match s.place {
            Place::Seat(seat) if s.place != place && !s.allowed.contains(card) => Some(seat),
            _ => None,
        });
        let cause = if let Some(seat) = excluded {
            Cause::Void { seat }
        } else {
            let mut found = (EVIDENCE_SHIFT, None);
            if let (Some((worlds, weights)), Some(declarer)) = (uniform, view.declarer) {
                let all: f64 = weights.iter().sum();
                let with_card: f64 = worlds
                    .iter()
                    .zip(weights)
                    .filter(|(w, _)| place_of(w, card, best))
                    .map(|(_, &w)| w)
                    .sum();
                let shift = chance - with_card / all;
                if all > 0.0 && shift >= found.0 {
                    // The model for the viewer's own game is the Kontra.
                    let cause = if declarer == view.seat {
                        Cause::Kontra
                    } else {
                        Cause::Declarer { seat: declarer }
                    };
                    found = (shift, Some(cause));
                }
            }
            for i in 0..u64::BITS as usize {
                let bit = 1u64 << i;
                if present & bit == 0 {
                    continue;
                }
                let factor = Factor::from_index(i);
                if let Factor::Play(p) = factor
                    && !(model.play(p).speaks_about(card)
                        && place != Place::Seat(model.play(p).seat))
                    && matches!(
                        model.play(p).signal,
                        PlaySignal::Under { .. } | PlaySignal::Throw
                    )
                {
                    continue;
                }
                // Chance with this observation removed.
                let (mut with_card, mut all) = (0.0, 0.0);
                for ((world, &flags), &w) in worlds.iter().zip(applied).zip(&weights) {
                    let w = if flags & bit != 0 {
                        w / model.value(factor)
                    } else {
                        w
                    };
                    all += w;
                    if place_of(world, card, best) {
                        with_card += w;
                    }
                }
                if all <= 0.0 {
                    continue;
                }
                let shift = chance - with_card / all;
                if shift >= found.0 {
                    let cause = match factor {
                        Factor::Bid(seat) => Cause::Bid {
                            seat,
                            value: signals[seat.index()].shown,
                        },
                        Factor::Pass(seat) => Cause::Pass {
                            seat,
                            value: signals[seat.index()].refused.unwrap_or(0),
                        },
                        Factor::Druecken => Cause::Druecken {
                            seat: view.declarer.expect("a declarer discarded"),
                        },
                        Factor::Play(p) => {
                            let play = model.play(p);
                            Cause::Play {
                                seat: play.seat,
                                card: play.card,
                                signal: play.signal,
                            }
                        }
                    };
                    found = (shift, Some(cause));
                }
            }
            found.1.unwrap_or(Cause::Counting)
        };
        out.push(CardReading {
            card,
            place,
            chance,
            likelihood,
            stake,
            cause,
        });
    }
    out
}

/// Distributions a reading mistake is tested on.
pub const MISTAKE_WORLDS: usize = 32;
/// Most cards one decision is tested for.
const MISTAKE_CARDS: usize = 8;
/// Stream of the mistake samples.
const MISTAKE_STREAM: u64 = 0x7265_6164_6d69_7374;

/// The card whose location made `better` the better card than `chosen`,
/// if that location was [`Likelihood::Certain`] or
/// [`Likelihood::VeryLikely`] in the permitted `view` of the decision.
///
/// The location counts as decisive if, with the card moved to another
/// hidden place (swapped with one card there), the gap between the two cards
/// would shrink by [`DECIDING_GAP`] points or more, to at most half and at
/// most [`LITTLE_GAP`] points. `None`
/// without such a card, outside card play, or if a solve is interrupted.
pub fn mistake_reading(
    view: &PlayerView,
    chosen: Card,
    better: Card,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<CardReading> {
    let option = |card| {
        view.legal_actions
            .iter()
            .position(|&a| a == Action::Play(card))
    };
    let options = [option(better)?, option(chosen)?];
    let hidden = HiddenCards::from_view(view).ok()?;
    let slots = hidden.slots();
    let mut candidates = certain_readings(view, &hidden, seed);
    candidates.sort_by_key(|r| {
        let game = view.contract.map(|c| c.game);
        let trump = game.is_some_and(|g| g.is_trump(r.card));
        // In Null no card counts Augen: the suits of the decision go first.
        let apart = game == Some(GameType::Null)
            && ![Some(chosen), Some(better), view.current_trick.led()]
                .iter()
                .flatten()
                .any(|c| c.suit() == r.card.suit());
        (
            !trump,
            apart,
            std::cmp::Reverse(r.card.augen()),
            r.card.index(),
        )
    });
    candidates.truncate(MISTAKE_CARDS);
    if candidates.is_empty() {
        return None;
    }
    let (worlds, _) = own_worlds_for(
        view,
        &hidden,
        MISTAKE_WORLDS,
        seed ^ MISTAKE_STREAM,
        HiddenModel::default(),
    );
    let model = Evidence::new(view);
    let gap = |world: &World| {
        let u = option_utilities(view, world, &options, budget.nodes_per_task, cancel)?;
        Some(u[0] - u[1])
    };
    let mut gaps = Vec::with_capacity(worlds.len());
    for world in &worlds {
        gaps.push(gap(world)?);
    }
    let mut found: Option<(f64, CardReading)> = None;
    for reading in candidates {
        // The same worlds with the card there and with it moved away.
        let (mut there, mut moved, mut total) = (0.0, 0.0, 0.0);
        for (i, (world, &actual)) in worlds.iter().zip(&gaps).enumerate() {
            let w = model.weight(world);
            let Some(other) = move_card(view, world, slots, reading.card, reading.place, i) else {
                continue;
            };
            there += w * actual;
            moved += w * gap(&other)?;
            total += w;
        }
        if total <= 0.0 {
            continue;
        }
        let (there, moved) = (there / total, moved / total);
        let shrink = there - moved;
        if shrink >= DECIDING_GAP
            && there > 0.0
            && moved <= (there / 2.0).min(LITTLE_GAP)
            && found.is_none_or(|(best, _)| shrink > best)
        {
            found = Some((shrink, reading));
        }
    }
    found.map(|(shrink, mut reading)| {
        reading.stake = shrink;
        reading
    })
}

/// `world` with `card` swapped from `place` to another hidden place; `None`
/// if the card is not at `place` there or no swap leaves the current trick
/// as it can have been played.
fn move_card(
    view: &PlayerView,
    world: &World,
    slots: &[Slot],
    card: Card,
    place: Place,
    pick: usize,
) -> Option<World> {
    let cards = |w: &World, p: Place| match p {
        Place::Seat(seat) => w.hands[seat.index()],
        Place::Skat => w.skat,
    };
    if !cards(world, place).contains(card) {
        return None;
    }
    // Another hand before the Skat: that is where the learner would expect it.
    let mut others: Vec<Place> = slots
        .iter()
        .map(|s| s.place)
        .filter(|&p| p != place)
        .collect();
    others.sort_by_key(|&p| p == Place::Skat);
    others.into_iter().find_map(|other| {
        let there: Vec<Card> = cards(world, other).iter().collect();
        (0..there.len()).find_map(|n| {
            let back = there[(pick + n) % there.len()];
            let mut out = *world;
            for (p, gone, come) in [(place, card, back), (other, back, card)] {
                let set = match p {
                    Place::Seat(seat) => &mut out.hands[seat.index()],
                    Place::Skat => &mut out.skat,
                };
                set.remove(gone);
                set.insert(come);
            }
            trick_stands(view, &out).then_some(out)
        })
    })
}

/// Whether every card of the current trick could be played from the hands of
/// `world`: a seat that did not follow holds no card of the led kind.
fn trick_stands(view: &PlayerView, world: &World) -> bool {
    let trick = &view.current_trick;
    let (Some(contract), Some(leader), Some(led)) = (view.contract, trick.leader, trick.cards[0])
    else {
        return true;
    };
    trick.cards.iter().enumerate().skip(1).all(|(i, played)| {
        played.is_none_or(|played| {
            let seat = Seat::from_index(leader.index() + i);
            let held = world.hands[seat.index()] | CardSet::single(played);
            legal_cards(contract.game, held, Some(led)).contains(played)
        })
    })
}

/// Every hidden card whose place is certain or very probable, with its
/// cause; the stake is not computed.
fn certain_readings(view: &PlayerView, hidden: &HiddenCards, seed: u64) -> Vec<CardReading> {
    let model = Evidence::new(view);
    let (worlds, enumerated) = likelihood_worlds(view, hidden, seed);
    let uniform = uniform_worlds(view, &model, hidden, enumerated, seed);
    let applied: Vec<u64> = worlds.iter().map(|w| model.applied(w)).collect();
    let empty = Evaluated {
        worlds: &[],
        weights: &[],
        utilities: &[],
    };
    let mut out = read_all(
        view,
        &model,
        hidden,
        &empty,
        &worlds,
        &applied,
        enumerated,
        uniform.as_ref(),
    );
    out.retain(|r| r.likelihood != Likelihood::Rather);
    out
}

/// The chance of `card` at each place and the highest chance, over a fresh
/// likelihood sample: the shared likelihood without evaluating any option.
/// For calibration checks and frontends that only need where a card is.
pub fn chances(view: &PlayerView, samples: usize, seed: u64) -> Vec<(Card, Place, f64, bool)> {
    let Ok(hidden) = HiddenCards::from_view(view) else {
        return Vec::new();
    };
    let (worlds, enumerated) = own_worlds_for(
        view,
        &hidden,
        samples,
        seed ^ READING_STREAM,
        HiddenModel::default(),
    );
    let model = Evidence::new(view);
    let weights: Vec<f64> = worlds.iter().map(|w| model.weight(w)).collect();
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let slots = hidden.slots();
    let mut out = Vec::new();
    for card in hidden.unseen() {
        let mut best: Option<(Place, f64)> = None;
        for slot in slots {
            let mass: f64 = worlds
                .iter()
                .zip(&weights)
                .filter(|(w, _)| match slot.place {
                    Place::Seat(seat) => w.hands[seat.index()].contains(card),
                    Place::Skat => w.skat.contains(card),
                })
                .map(|(_, &w)| w)
                .sum();
            if best.is_none_or(|(_, m)| mass > m) {
                best = Some((slot.place, mass));
            }
        }
        if let Some((place, mass)) = best {
            let chance = mass / total;
            let places = slots.iter().filter(|s| s.allowed.contains(card)).count();
            out.push((
                card,
                place,
                chance,
                places == 1 || (enumerated && chance >= 1.0 - 1e-12),
            ));
        }
    }
    out
}

/// The weighted chance of every unseen card at each of its places under
/// `model`: what [`chances`] picks the likeliest place from. For paired
/// calibration measurements.
pub fn locations(
    view: &PlayerView,
    samples: usize,
    seed: u64,
    model: HiddenModel,
) -> Vec<(Card, Vec<(Place, f64)>)> {
    let Ok(hidden) = HiddenCards::from_view(view) else {
        return Vec::new();
    };
    let (worlds, _) = own_worlds_for(view, &hidden, samples, seed ^ READING_STREAM, model);
    let weights: Vec<f64> = worlds.iter().map(|w| evidence::weight(view, w)).collect();
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    hidden
        .unseen()
        .iter()
        .map(|card| {
            let places = hidden
                .slots()
                .iter()
                .map(|slot| {
                    let mass: f64 = worlds
                        .iter()
                        .zip(&weights)
                        .filter(|(w, _)| match slot.place {
                            Place::Seat(seat) => w.hands[seat.index()].contains(card),
                            Place::Skat => w.skat.contains(card),
                        })
                        .map(|(_, &w)| w)
                        .sum();
                    (slot.place, mass / total)
                })
                .collect();
            (card, places)
        })
        .collect()
}

/// Expected points of knowing whether `card` is at `likeliest` (see the
/// module documentation).
fn stake(view: &PlayerView, evaluated: &Evaluated<'_>, card: Card, likeliest: Place) -> f64 {
    let rows: Vec<usize> = (0..evaluated.worlds.len())
        .filter(|&i| evaluated.weights[i] > 0.0)
        .collect();
    let n_options = view.legal_actions.len();
    if rows.len() < MIN_EVALUATED || n_options < 2 {
        return 0.0;
    }
    // Options evaluated on every finished distribution.
    let options: Vec<usize> = (0..n_options)
        .filter(|&o| rows.iter().all(|&i| evaluated.utilities[i][o].is_some()))
        .collect();
    if options.len() < 2 {
        return 0.0;
    }
    let mean = |set: &[usize], o: usize| {
        let total: f64 = set.iter().map(|&i| evaluated.weights[i]).sum();
        set.iter()
            .map(|&i| evaluated.weights[i] * evaluated.utilities[i][o].unwrap_or(0.0))
            .sum::<f64>()
            / total
    };
    let best = options
        .iter()
        .copied()
        .max_by(|&a, &b| mean(&rows, a).total_cmp(&mean(&rows, b)).then(b.cmp(&a)))
        .expect("two options");
    let total: f64 = rows.iter().map(|&i| evaluated.weights[i]).sum();
    let mut stake = 0.0;
    // The question the advice line answers: is the card at its likeliest
    // place or not?
    let at = |i: usize| match likeliest {
        Place::Seat(seat) => evaluated.worlds[i].hands[seat.index()].contains(card),
        Place::Skat => evaluated.worlds[i].skat.contains(card),
    };
    for there in [true, false] {
        let set: Vec<usize> = rows.iter().copied().filter(|&i| at(i) == there).collect();
        if set.len() < MIN_PLACE_WORLDS {
            continue;
        }
        let share: f64 = set.iter().map(|&i| evaluated.weights[i]).sum::<f64>() / total;
        let mut gain = 0.0f64;
        for &o in &options {
            if o == best {
                continue;
            }
            let diffs: Vec<(f64, f64)> = set
                .iter()
                .map(|&i| {
                    let u = |o: usize| evaluated.utilities[i][o].unwrap_or(0.0);
                    (evaluated.weights[i], u(o) - u(best))
                })
                .collect();
            let w: f64 = diffs.iter().map(|d| d.0).sum();
            let m = diffs.iter().map(|d| d.0 * d.1).sum::<f64>() / w;
            let var = diffs.iter().map(|d| d.0 * (d.1 - m).powi(2)).sum::<f64>() / w;
            let squares: f64 = diffs.iter().map(|d| d.0 * d.0).sum();
            let ess = w * w / squares;
            let se = (var / ess).sqrt();
            if m >= TIE_POINTS && m > MARGIN_SE * se {
                gain = gain.max(m);
            }
        }
        stake += share * gain;
    }
    stake
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::baseline;
    use skat_core::{Game, Phase, RuleConfig};

    #[test]
    fn words_follow_the_thresholds() {
        assert_eq!(Likelihood::of(0.3, true), Some(Likelihood::Certain));
        assert_eq!(Likelihood::of(0.9, false), Some(Likelihood::VeryLikely));
        assert_eq!(Likelihood::of(0.85, false), Some(Likelihood::VeryLikely));
        assert_eq!(Likelihood::of(0.7, false), Some(Likelihood::Rather));
        assert_eq!(Likelihood::of(0.59, false), None);
    }

    /// Moving a card for the reading-mistake test never hands a seat a card
    /// it would have had to play to the current trick.
    #[test]
    fn a_moved_card_keeps_the_current_trick_possible() {
        let mut moves = 0;
        for seed in 0..200 {
            let mut game = Game::new(seed, RuleConfig::default());
            let mut step = seed as usize;
            while let Some(seat) = game.current_seat() {
                let view = game.view(seat);
                let trick = &view.current_trick;
                let thrown = view.contract.zip(trick.cards[0]).zip(trick.cards[1]);
                if let Some(((contract, led), second)) = thrown
                    && contract.game.follow(led) != contract.game.follow(second)
                    && let Ok(hidden) = HiddenCards::from_view(&view)
                {
                    let (worlds, _) =
                        own_worlds_for(&view, &hidden, 8, seed, HiddenModel::default());
                    for (n, world) in worlds.iter().enumerate() {
                        for card in hidden.unseen() {
                            for slot in hidden.slots() {
                                let moved =
                                    move_card(&view, world, hidden.slots(), card, slot.place, n);
                                if let Some(moved) = moved {
                                    assert!(trick_stands(&view, &moved), "seed {seed}: {card:?}");
                                    let at = trick.leader.expect("a led trick").index() + 1;
                                    let held = moved.hands[Seat::from_index(at).index()];
                                    let kind = contract.game.cards_of(contract.game.follow(led));
                                    assert!((held & kind).is_empty(), "seed {seed}: {card:?}");
                                    moves += 1;
                                }
                            }
                        }
                    }
                }
                // Any legal course of bidding and declaring will do.
                step += 7;
                let action = if view.phase == Phase::Spiel {
                    baseline::play(&view)
                } else {
                    view.legal_actions[step % view.legal_actions.len()]
                };
                game.apply(action).expect("legal");
            }
        }
        assert!(moves > 1_000, "{moves}");
    }
}
