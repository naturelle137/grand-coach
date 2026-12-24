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

use skat_core::{Card, PlayerView, Seat};

use crate::analysis::{own_worlds, own_worlds_for};
use crate::declarer::HiddenModel;
use crate::evidence::{self, Factor};
use crate::sampling::{HiddenCards, Place, World};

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
    hidden: &HiddenCards,
    evaluated: &Evaluated<'_>,
    seed: u64,
) -> Vec<CardReading> {
    let model = HiddenModel::default();
    let (worlds, enumerated) = own_worlds_for(
        view,
        hidden,
        LIKELIHOOD_SAMPLES,
        seed ^ READING_STREAM,
        model,
    );
    // The same draws without the declarer model, to name it as evidence.
    let uniform = (model.conditions(view) && !enumerated).then(|| {
        let (worlds, _) = own_worlds(hidden, LIKELIHOOD_SAMPLES, seed ^ READING_STREAM);
        let weights: Vec<f64> = worlds.iter().map(|w| evidence::weight(view, w)).collect();
        (worlds, weights)
    });
    let applied: Vec<[bool; Factor::COUNT]> =
        worlds.iter().map(|w| evidence::applied(view, w)).collect();
    let weights: Vec<f64> = applied.iter().map(evidence::weight_of).collect();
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
            if let (Some((worlds, weights)), Some(declarer)) = (&uniform, view.declarer) {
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
            for i in 0..Factor::COUNT {
                let factor = Factor::from_index(i);
                let (Factor::Bid(seat) | Factor::Pass(seat)) = factor;
                // Chance with this observation removed.
                let (mut with_card, mut all) = (0.0, 0.0);
                for ((world, flags), &w) in worlds.iter().zip(&applied).zip(&weights) {
                    let w = if flags[i] { w / factor.value() } else { w };
                    all += w;
                    if place_of(world, card, best) {
                        with_card += w;
                    }
                }
                if all > 0.0 && flags_any(&applied, i) {
                    let shift = chance - with_card / all;
                    if shift >= found.0 {
                        let signal = signals[seat.index()];
                        let cause = match factor {
                            Factor::Bid(_) => Cause::Bid {
                                seat,
                                value: signal.shown,
                            },
                            Factor::Pass(_) => Cause::Pass {
                                seat,
                                value: signal.refused.unwrap_or(0),
                            },
                        };
                        found = (shift, Some(cause));
                    }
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
    out.sort_by(|a, b| {
        b.stake
            .total_cmp(&a.stake)
            .then(b.chance.total_cmp(&a.chance))
            .then(a.card.index().cmp(&b.card.index()))
    });
    out.truncate(KEPT);
    out
}

fn flags_any(applied: &[[bool; Factor::COUNT]], i: usize) -> bool {
    applied.iter().any(|f| f[i])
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
    let weights: Vec<f64> = worlds.iter().map(|w| evidence::weight(view, w)).collect();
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

    #[test]
    fn words_follow_the_thresholds() {
        assert_eq!(Likelihood::of(0.3, true), Some(Likelihood::Certain));
        assert_eq!(Likelihood::of(0.9, false), Some(Likelihood::VeryLikely));
        assert_eq!(Likelihood::of(0.85, false), Some(Likelihood::VeryLikely));
        assert_eq!(Likelihood::of(0.7, false), Some(Likelihood::Rather));
        assert_eq!(Likelihood::of(0.59, false), None);
    }
}
