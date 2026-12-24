// SPDX-License-Identifier: EUPL-1.2

//! Diagnosis of a whole-game model on Null-suitable deals (#753, part of
//! #717): does the declaration head want Null, and would Null win if it
//! were declared?
//!
//! Every deal gives one learner seat a hand of low cards
//! ([`Sparse::Null`]). The seat is forced to win the bidding (opponents
//! pass), then the learner decides Hand/pick-up and Drücken by sampling.
//! At the declaration the game is branched three ways:
//!
//! * **free**: the learner declares by sampling its head; the card play is
//!   the learner's, the defenders are Classic Strong;
//! * **forced Null**: a plain Null (the learner's Hand choice kept) is
//!   declared and the learner plays the cards;
//! * **forced Null, Strong**: the same Null, the cards played by Classic
//!   Strong, the reference for what the hand can win.

use std::io;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};

use skat_ai::{Level, Opponent};
use skat_core::{Action, Game, GameType, Phase, Seat};
use skat_nn::NeuralModel;

use crate::selfplay::{RULES, mix};
use crate::train::SplitMix;
use crate::whole::{KINDS, Sparse, whole_step};

const DIAG_KEY: u64 = 0x6e75_6c6c_6469;

/// Results of [`diagnose`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NullDiagnosis {
    /// Deals asked for.
    pub deals: usize,
    /// Deals with a Null-suitable hand found.
    pub suitable: usize,
    /// Games that reached the declaration.
    pub declared: usize,
    /// Hand chosen over pick-up (decisions in the Skat phase).
    pub hand_chosen: usize,
    /// Drücken decisions equal to the rules of thumb's discard.
    pub discard_like_rules: usize,
    /// Declared in the free branch: Null (Ouvert included).
    pub free_null: usize,
    /// Declared in the free branch: Null Ouvert.
    pub free_ouvert: usize,
    /// Declared in the free branch: Grand.
    pub free_grand: usize,
    /// Declared in the free branch: a suit game.
    pub free_suit: usize,
    /// Free-branch games won by the declarer.
    pub free_won: usize,
    /// Of the free-branch Null declarations (Ouvert included), the games won.
    pub free_null_won: usize,
    /// Mean probability mass the head puts on all Null declarations.
    pub mean_null_mass: f64,
    /// Mean probability of the declaration the learner sampled.
    pub mean_chosen_probability: f64,
    /// Mean probability of the most likely non-Null declaration.
    pub mean_best_other_probability: f64,
    /// Deals where Null had a probability above 10 %.
    pub null_above_tenth: usize,
    /// Forced-Null games the learner played.
    pub forced_games: usize,
    /// Of them won.
    pub forced_won: usize,
    /// Forced-Null games the learner played greedily (most probable card).
    pub greedy_won: usize,
    /// Learner's mean Seeger-Fabian points as the forced Null declarer.
    pub forced_points: f64,
    /// Forced-Null games Classic Strong played.
    pub strong_games: usize,
    /// Of them won.
    pub strong_won: usize,
    /// Strong's mean points as the forced Null declarer.
    pub strong_points: f64,
    /// Mean points of the free branch's declarer (the learner).
    pub free_points: f64,
}

impl NullDiagnosis {
    /// Adds the counts and undivided sums of another part.
    fn add(&mut self, o: &NullDiagnosis) {
        self.suitable += o.suitable;
        self.declared += o.declared;
        self.hand_chosen += o.hand_chosen;
        self.discard_like_rules += o.discard_like_rules;
        self.free_null += o.free_null;
        self.free_ouvert += o.free_ouvert;
        self.free_grand += o.free_grand;
        self.free_suit += o.free_suit;
        self.free_won += o.free_won;
        self.free_null_won += o.free_null_won;
        self.mean_null_mass += o.mean_null_mass;
        self.mean_chosen_probability += o.mean_chosen_probability;
        self.mean_best_other_probability += o.mean_best_other_probability;
        self.null_above_tenth += o.null_above_tenth;
        self.forced_games += o.forced_games;
        self.forced_won += o.forced_won;
        self.greedy_won += o.greedy_won;
        self.forced_points += o.forced_points;
        self.strong_games += o.strong_games;
        self.strong_won += o.strong_won;
        self.strong_points += o.strong_points;
        self.free_points += o.free_points;
    }

    /// Share of free declarations that are Null (Ouvert included).
    pub fn null_share(&self) -> f64 {
        self.free_null as f64 / self.declared.max(1) as f64
    }

    /// Win rate of the learner's forced Null.
    pub fn forced_win_rate(&self) -> f64 {
        self.forced_won as f64 / self.forced_games.max(1) as f64
    }

    /// Win rate of Strong's forced Null.
    pub fn strong_win_rate(&self) -> f64 {
        self.strong_won as f64 / self.strong_games.max(1) as f64
    }
}

fn is_null(a: Action) -> bool {
    matches!(a, Action::Announce(x) if x.game == GameType::Null)
}

/// Plays `game` to its end with the learner `model` as `seat` and Classic
/// Strong on the other two; returns the declarer's win and points.
fn finish(
    mut game: Game,
    seat: Seat,
    model: Option<&NeuralModel>,
    greedy: bool,
    rng: &mut SplitMix,
    seed: u64,
) -> io::Result<(bool, f64)> {
    let strong = Opponent {
        profile: Level::Strong.profile().without_plan(),
        seed,
    };
    while let Some(s) = game.current_seat() {
        let view = game.view(s);
        let action = match model {
            Some(m) if s == seat && greedy => {
                let indices: Vec<usize> = view
                    .legal_actions
                    .iter()
                    .filter_map(|&a| skat_nn::action_index(a))
                    .collect();
                let probs =
                    skat_nn::masked_softmax(&m.forward_all(m.features(&view)).logits, &indices)
                        .ok_or_else(|| io::Error::other("non-finite policy"))?;
                let best = probs
                    .iter()
                    .enumerate()
                    .fold(0, |b, (i, &p)| if p > probs[b] { i } else { b });
                view.legal_actions[best]
            }
            Some(m) if s == seat => whole_step(&view, m, None, false, rng.unit())?.action,
            _ => {
                strong
                    .decide(&view, None)
                    .ok_or_else(|| io::Error::other("Strong found no action"))?
                    .action
            }
        };
        game.apply(action)
            .map_err(|e| io::Error::other(format!("illegal action: {e:?}")))?;
    }
    let r = game.result().ok_or_else(|| io::Error::other("no result"))?;
    Ok((
        r.won,
        f64::from(r.seeger_fabian()[r.outcome.declarer.index()]),
    ))
}

/// [`diagnose`] for a model file.
///
/// # Errors
///
/// If `bytes` is no usable model file or a game cannot be played.
pub fn diagnose_file(
    bytes: &[u8],
    deals: usize,
    seed: u64,
    max_risks: usize,
    cpus: usize,
) -> io::Result<NullDiagnosis> {
    diagnose(
        &*crate::rl::load_model(bytes)?,
        deals,
        seed,
        max_risks,
        cpus,
    )
}

/// Diagnoses `model` on `deals` seeded Null-suitable deals with `cpus`
/// deal threads; the result does not depend on their number.
///
/// # Errors
///
/// If the model gives an unusable policy or a game cannot be played.
pub fn diagnose(
    model: &NeuralModel,
    deals: usize,
    seed: u64,
    max_risks: usize,
    cpus: usize,
) -> io::Result<NullDiagnosis> {
    let threads = cpus.clamp(1, deals.max(1));
    let next = AtomicUsize::new(0);
    let mut parts: Vec<(usize, NullDiagnosis)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= deals {
                            return Ok(done);
                        }
                        // One analysis thread per deal thread.
                        let part = skat_analysis::with_max_threads(NonZeroUsize::MIN, || {
                            diagnose_deal(model, seed, max_risks, i)
                        })?;
                        done.push((i, part));
                    }
                })
            })
            .collect();
        let mut parts = Vec::new();
        for worker in workers {
            let done: io::Result<Vec<_>> = worker.join().expect("diagnosis thread");
            parts.extend(done?);
        }
        Ok::<_, io::Error>(parts)
    })?;
    // Sums of floating-point values in deal order, whatever finished first.
    parts.sort_by_key(|&(i, _)| i);
    let mut out = NullDiagnosis {
        deals,
        ..NullDiagnosis::default()
    };
    for (_, part) in &parts {
        out.add(part);
    }
    let n = out.declared.max(1) as f64;
    out.mean_null_mass /= n;
    out.mean_best_other_probability /= n;
    out.mean_chosen_probability /= n;
    out.free_points /= n;
    out.forced_points /= out.forced_games.max(1) as f64;
    out.strong_points /= out.strong_games.max(1) as f64;
    Ok(out)
}

/// The sums of one deal; the `mean_*` and `*_points` fields are not yet
/// divided.
fn diagnose_deal(
    model: &NeuralModel,
    seed: u64,
    max_risks: usize,
    i: usize,
) -> io::Result<NullDiagnosis> {
    let mut out = NullDiagnosis::default();
    let key = mix(mix(seed, DIAG_KEY), i as u64);
    let seat = Seat::ALL[i % 3];
    let Some(deal_seed) = (0..4096u64).map(|a| mix(mix(key, 1), a)).find(|&d| {
        let hand = Game::new(d, RULES).view(seat).hand;
        Sparse::Null.suits(hand) && skat_analysis::hand::null_risks(hand) <= max_risks
    }) else {
        return Ok(out);
    };
    out.suitable += 1;
    let mut rng = SplitMix(mix(key, 2));
    let mut game = Game::new(deal_seed, RULES);
    // Bidding forced to the learner, then its own pick-up and discard.
    while game.phase() != Phase::Ansage {
        let Some(s) = game.current_seat() else { break };
        let view = game.view(s);
        let action = if s != seat {
            *view
                .legal_actions
                .iter()
                .find(|&&a| a == Action::Pass)
                .unwrap_or(&view.legal_actions[0])
        } else if game.phase() == Phase::Reizen {
            *view
                .legal_actions
                .iter()
                .find(|&&a| a != Action::Pass)
                .unwrap_or(&view.legal_actions[0])
        } else {
            let step = whole_step(&view, model, None, true, rng.unit())?;
            match KINDS[step.kind] {
                "skat" => out.hand_chosen += usize::from(step.action == Action::Hand),
                "druecken" => {
                    out.discard_like_rules += usize::from(step.anchor == Some(step.taken));
                }
                _ => {}
            }
            step.action
        };
        game.apply(action)
            .map_err(|e| io::Error::other(format!("illegal action: {e:?}")))?;
    }
    if game.phase() != Phase::Ansage || game.current_seat() != Some(seat) {
        return Ok(out);
    }
    out.declared += 1;
    let view = game.view(seat);
    let step = whole_step(&view, model, None, false, rng.unit())?;
    // The head's probabilities over the legal declarations.
    let probs = {
        let indices: Vec<usize> = view
            .legal_actions
            .iter()
            .filter_map(|&a| skat_nn::action_index(a))
            .collect();
        let logits = model.forward_all(model.features(&view)).logits;
        skat_nn::masked_softmax(&logits, &indices)
            .ok_or_else(|| io::Error::other("non-finite policy"))?
    };
    let null_mass: f64 = view
        .legal_actions
        .iter()
        .zip(&probs)
        .filter(|(a, _)| is_null(**a))
        .map(|(_, &p)| f64::from(p))
        .sum();
    let best_other = view
        .legal_actions
        .iter()
        .zip(&probs)
        .filter(|(a, _)| !is_null(**a))
        .map(|(_, &p)| f64::from(p))
        .fold(0.0, f64::max);
    out.mean_null_mass += null_mass;
    out.mean_best_other_probability += best_other;
    out.mean_chosen_probability += f64::from(step.log_prob.exp());
    out.null_above_tenth += usize::from(null_mass > 0.1);
    // Free branch.
    if let Action::Announce(a) = step.action {
        match a.game {
            GameType::Null => {
                out.free_null += 1;
                out.free_ouvert += usize::from(a.ouvert);
            }
            GameType::Grand => out.free_grand += 1,
            GameType::Farbe(_) => out.free_suit += 1,
        }
    }
    let mut free = game.clone();
    free.apply(step.action)
        .map_err(|e| io::Error::other(format!("illegal action: {e:?}")))?;
    let (won, points) = finish(free, seat, Some(model), false, &mut rng, mix(key, 3))?;
    out.free_won += usize::from(won);
    out.free_null_won += usize::from(won && is_null(step.action));
    out.free_points += points;
    // Forced plain Null, played by the learner and by Strong.
    let Some(null) = view
        .legal_actions
        .iter()
        .copied()
        .find(|&a| matches!(a, Action::Announce(x) if x.game == GameType::Null && !x.ouvert))
    else {
        return Ok(out);
    };
    let mut forced = game.clone();
    forced
        .apply(null)
        .map_err(|e| io::Error::other(format!("illegal action: {e:?}")))?;
    let (won, points) = finish(
        forced.clone(),
        seat,
        Some(model),
        false,
        &mut rng,
        mix(key, 4),
    )?;
    out.forced_games += 1;
    out.forced_won += usize::from(won);
    out.forced_points += points;
    let (won, _) = finish(
        forced.clone(),
        seat,
        Some(model),
        true,
        &mut rng,
        mix(key, 4),
    )?;
    out.greedy_won += usize::from(won);
    let (won, points) = finish(forced, seat, None, false, &mut rng, mix(key, 5))?;
    out.strong_games += 1;
    out.strong_won += usize::from(won);
    out.strong_points += points;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rl::load_model;

    #[test]
    #[ignore = "slow: CI only (docs/testing.md)"]
    fn diagnosis_counts_are_consistent_on_the_shipped_net() {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/models/card-play.gcnn"
        ))
        .expect("shipped model");
        let model = load_model(&bytes).expect("model");
        let d = diagnose(&model, 6, 1, 4, 3).expect("diagnosis");
        assert!(d.suitable > 0 && d.declared <= d.suitable);
        assert_eq!(
            d.free_null + d.free_grand + d.free_suit,
            d.declared,
            "{d:?}"
        );
        assert!(d.free_null_won <= d.free_null.min(d.free_won), "{d:?}");
        assert!(d.forced_games <= d.declared && d.forced_won <= d.forced_games);
        assert!(d.strong_won <= d.strong_games);
        assert_eq!(
            d,
            diagnose(&model, 6, 1, 4, 1).expect("diagnosis"),
            "deterministic, whatever the thread count"
        );
    }
}
