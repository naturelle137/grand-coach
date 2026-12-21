// SPDX-License-Identifier: EUPL-1.2

//! Whole-game self-play of one network (#723, part of #717): the learner
//! decides **every** decision of its seats – bidding (Reizen), Hand or
//! pick-up, discard (Drücken), the declaration (game type, Hand, Schneider,
//! Schwarz, Ouvert), Kontra/Re and the cards – from its own
//! [`PlayerView`] alone, and is trained by proximal policy optimisation
//! (PPO) from the game outcome.
//!
//! One network, one action space: the policy head of `skat-nn` already has a
//! slice of logits per phase ([`skat_nn::actions`]); the legal-action mask of
//! the view selects the phase's head, so a single trunk serves all phases
//! and the encoder needs no phase flag change. The reward of every decision
//! of a seat is that seat's final Seeger-Fabian points (0 for a deal thrown
//! in). There is no bootstrapping and no privileged critic: the value head
//! reads the same view and carries the credit from the cards back to the
//! bid through the advantage `reward - value` of each decision (Monte-Carlo
//! baseline). Kontra and Re are decided by this reward alone; no search
//! teacher and no rule of thumb labels them (the #422 teacher said Kontra
//! almost always).
//!
//! **Start and anti-collapse guards** (all configurable in [`WholeHyper`]):
//!
//! * The start model is the shipped card-play network. Its heads for the
//!   other phases are untrained, so the **anchor** pulls them towards the
//!   rules of thumb of [`skat_ai::BaselineOpponent`] (cross-entropy to the
//!   rules' choice in the pre-play phases, optionally decaying linearly to
//!   zero over `anchor_decay` iterations). Kontra/Re is never anchored.
//! * The **reference** term keeps card play near the start network.
//! * The **entropy bonus** has separate weights for card play (and
//!   Kontra/Re) and for the pre-play phases, whose few decisions per game
//!   would otherwise collapse to "always pass" first.
//! * The **opponent pool** mixes Classic levels, the start network (which
//!   plays pre-play by the rules of thumb like the app's Neural level) and
//!   snapshots of the learner itself, which play every phase.
//!
//! Reproducibility, resuming and checkpoints work as in [`crate::rl`]: every
//! random stream is keyed by run seed, iteration and game, games are
//! collected in game order, schedules depend on the iteration number only,
//! and `checkpoint/state.json` is written last and atomically, so a killed
//! run resumes exactly like an uninterrupted one. After every iteration the
//! current learner is also written as a model file `model.gcnn` that loads
//! as an arena engine (`nn:OUT/model.gcnn+ak`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use burn::module::Module;
use burn::optim::{AdamConfig, GradientsParams, ModuleOptimizer};
use burn::tensor::activation::log_softmax;
use burn::tensor::{Bytes, Device, Tensor};
use serde::{Deserialize, Serialize};
use skat_ai::{BaselineOpponent, Level, NeuralOpponent, Opponent, Player, Profile};
use skat_core::{Action, Contract, Game, GameType, KontraLevel, Phase, PlayerView, Seat};
use skat_nn::{
    ACTIONS, Choice, ModelHeader, NeuralModel, Phases, PolicyLevel, PolicyValueNet, action_index,
    masked_softmax, read_header, sha256, write_model,
};

use crate::rl::{
    KindLog, PoolKind, RlLimits, learner_seats, load_model, load_net, parse_pool, read_verified,
    rules_of_thumb, scalar, seat_kinds,
};
use crate::selfplay::{RULES, mix};
use crate::train::{SplitMix, VALUE_SCALE, from_record, hex, record_bytes, tensor, write_atomic};

/// Version of the whole-game recipe and run-directory layout.
pub const WHOLE_FORMAT: u32 = 1;

/// Model files stay below this size (D-63: "below 10 MB").
pub const MAX_MODEL_BYTES: usize = 10_000_000;

/// Names of the decision kinds in logs: the four pre-play phases, plain card
/// play and the decisions that offer Kontra or Re (the Kontra/Re call or its
/// refusal by playing a card).
pub const KINDS: [&str; 6] = ["reizen", "skat", "druecken", "ansage", "spiel", "kontra"];

const KIND_CARD: usize = 4;
const KIND_KONTRA: usize = 5;

const DEAL_KEY: u64 = 0x7768_6465_616c;
const POOL_KEY: u64 = 0x7768_706f_6f6c;
const OPPONENT_KEY: u64 = 0x7768_6f70_706f;
const SAMPLE_KEY: u64 = 0x7768_7361_6d70;
const ORDER_KEY: u64 = 0x7768_6f72_6465;
const MIXED_KEY: u64 = 0x7768_6d69_7865;

/// The decision kind of `view` (index into [`KINDS`]).
pub fn decision_kind(view: &PlayerView) -> usize {
    match view.phase {
        Phase::Reizen => 0,
        Phase::SkatAufnahme => 1,
        Phase::Druecken => 2,
        Phase::Ansage => 3,
        _ if view.legal_actions.iter().any(|&a| is_kontra_action(a)) => KIND_KONTRA,
        _ => KIND_CARD,
    }
}

fn is_kontra_action(action: Action) -> bool {
    matches!(
        action,
        Action::Kontra | Action::KeinKontra | Action::Re | Action::KeinRe
    )
}

/// Hyperparameters of a whole-game run. Everything here determines the
/// result; caps that only decide where a run stops are [`RlLimits`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WholeHyper {
    /// Games per iteration (a multiple of 6 rotates every seating evenly).
    pub games: usize,
    /// Learner decisions per Adam step.
    pub batch: usize,
    /// Passes over an iteration's decisions.
    pub passes: usize,
    /// Adam learning rate (constant).
    pub learning_rate: f64,
    /// PPO clip range of the probability ratio.
    pub clip: f32,
    /// Weight of the value loss.
    pub value_weight: f32,
    /// Weight of the taken option's score loss.
    pub score_weight: f32,
    /// Weight of the taken option's win loss.
    pub win_weight: f32,
    /// Entropy bonus of card play and Kontra/Re decisions.
    pub entropy_weight: f32,
    /// Entropy bonus of the pre-play decisions (Reizen, Hand/pick-up,
    /// Drücken, Ansage).
    pub preplay_entropy_weight: f32,
    /// Cross-entropy towards the rules of thumb in the pre-play decisions.
    pub anchor_weight: f32,
    /// The anchor decays linearly to zero over this many iterations; 0 keeps
    /// it constant.
    pub anchor_decay: usize,
    /// Cross-entropy towards the start network in card play.
    pub reference_weight: f32,
    /// A snapshot of the learner joins the pool every this many iterations.
    pub snapshot_every: usize,
    /// How many of the newest snapshots the pool holds.
    pub pool_snapshots: usize,
    /// Opponent kinds with their weights per game: `easy`, `medium`,
    /// `strong`, `ref` (the start network) and `snap` (learner snapshots
    /// that decide every phase).
    pub pool: Vec<(PoolKind, u32)>,
    /// Run seed.
    pub seed: u64,
}

impl Default for WholeHyper {
    fn default() -> WholeHyper {
        WholeHyper {
            games: 120,
            batch: 512,
            passes: 2,
            learning_rate: 1e-4,
            clip: 0.2,
            value_weight: 0.5,
            score_weight: 0.5,
            win_weight: 0.5,
            entropy_weight: 0.01,
            preplay_entropy_weight: 0.02,
            anchor_weight: 0.5,
            anchor_decay: 0,
            reference_weight: 0.05,
            snapshot_every: 10,
            pool_snapshots: 8,
            pool: parse_pool("easy=2,medium=2,strong=1,ref=1,snap=4").expect("valid default"),
            seed: 0,
        }
    }
}

impl WholeHyper {
    /// The anchor weight in iteration `iteration` (from 0).
    pub fn anchor_at(&self, iteration: usize) -> f32 {
        if self.anchor_decay == 0 {
            self.anchor_weight
        } else {
            let left = 1.0 - iteration as f32 / self.anchor_decay as f32;
            self.anchor_weight * left.max(0.0)
        }
    }
}

/// Everything that determines a whole-game run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WholeRecipe {
    /// [`WHOLE_FORMAT`].
    pub whole_format: u32,
    /// Encoder version of the model.
    pub encoder_version: u16,
    /// SHA-256 of the start model file (also the reference), hexadecimal.
    pub start_sha256: String,
    /// Hidden width of the start model.
    pub hidden: usize,
    /// Hidden layers of the start model.
    pub layers: usize,
    /// Hyperparameters.
    pub hyper: WholeHyper,
}

/// One learner decision of an iteration.
#[derive(Clone, Debug, PartialEq)]
pub struct WholeStep {
    /// The acting seat (bookkeeping, not a model input).
    pub seat: Seat,
    /// Index into [`KINDS`].
    pub kind: usize,
    /// The taken action.
    pub action: Action,
    /// The acting seat's encoded view: the only model input.
    pub features: Vec<f32>,
    /// Action indices of the legal actions, in the view's order.
    pub legal: Vec<u16>,
    /// Position of the taken action in `legal`.
    pub taken: usize,
    /// Log-probability of the taken action under the acting policy.
    pub log_prob: f32,
    /// Entropy of the acting policy over the legal actions (nats).
    pub entropy: f32,
    /// The acting network's value estimate.
    pub value: f32,
    /// Start-network policy over `legal` (card play only, else empty).
    pub reference: Vec<f32>,
    /// Position in `legal` of the rules of thumb's choice (pre-play only).
    pub anchor: Option<usize>,
    /// The seat's final Seeger-Fabian points (0 if thrown in): the reward.
    pub reward: f32,
    /// Whether the seat's party won (false if thrown in).
    pub won: bool,
}

/// One game of an iteration from the learner's side.
#[derive(Clone, Debug, PartialEq)]
pub struct WholePlayed {
    /// The deal seed (bookkeeping, never a model input).
    pub deal_seed: u64,
    /// Every action of the game in order, for replays.
    pub actions: Vec<Action>,
    /// The opponent kinds (the same kind twice).
    pub table: [PoolKind; 2],
    /// The opponent kind on each seat (`None` for the learner's seats).
    pub opponents: [Option<PoolKind>; 3],
    /// The declarer (`None` if thrown in).
    pub declarer: Option<Seat>,
    /// The learner's seats.
    pub learner: [bool; 3],
    /// Final Seeger-Fabian points per seat (zeros if thrown in).
    pub points: [i32; 3],
    /// Whether the deal was thrown in.
    pub thrown_in: bool,
    /// The game played (`None` if thrown in).
    pub contract: Option<Contract>,
    /// Kontra/Re level reached.
    pub kontra: KontraLevel,
    /// Whether the declarer won.
    pub declarer_won: bool,
    /// The learner's decisions in decision order.
    pub steps: Vec<WholeStep>,
}

/// The contracts the learner declared in an iteration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractMix {
    /// Games the learner declared.
    pub declared: usize,
    /// Of them, suit games.
    pub farbe: usize,
    /// Grand games.
    pub grand: usize,
    /// Null games.
    pub null: usize,
    /// Games played Hand.
    pub hand: usize,
    /// Ouvert games.
    pub ouvert: usize,
    /// Games with Schneider or Schwarz announced.
    pub announced: usize,
    /// Games the learner won.
    pub won: usize,
}

/// Decisions and mean acting entropy of one decision kind in an iteration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KindStats {
    /// Name in [`KINDS`].
    pub kind: String,
    /// Learner decisions.
    pub decisions: usize,
    /// Mean entropy of the acting policy over the legal actions (nats).
    pub entropy: f64,
}

/// Log of one iteration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WholeLog {
    /// Iteration number (from 1).
    pub iteration: usize,
    /// Games played.
    pub games: usize,
    /// Games thrown in (everybody passed).
    pub thrown_in: usize,
    /// Learner decisions trained on.
    pub decisions: usize,
    /// Results per pool kind, in [`PoolKind::ALL`] order.
    pub pool: Vec<(PoolKind, KindLog)>,
    /// Mean Seeger-Fabian points per learner seat-game (thrown-in deals
    /// count 0).
    pub mean_points: f64,
    /// Learner bidding decisions (asks, holds and passes).
    pub bid_decisions: usize,
    /// Of them, passes.
    pub passes: usize,
    /// The learner's declared contracts.
    pub contracts: ContractMix,
    /// Kontra or Re opportunities of the learner (decisions offering one).
    pub kontra_decisions: usize,
    /// Of them, Kontra or Re said.
    pub kontra_said: usize,
    /// Decisions and entropy per kind, in [`KINDS`] order.
    pub kinds: Vec<KindStats>,
    /// Anchor weight used in this iteration.
    pub anchor_weight: f32,
    /// Mean clipped surrogate loss over the Adam steps.
    pub policy_loss: f64,
    /// Root mean squared value error before the update, in points.
    pub value_rmse: f64,
    /// Mean cross-entropy to the rules of thumb over the anchored rows
    /// (nats).
    pub anchor_ce: f64,
    /// Mean KL divergence from the start network over card-play rows (nats).
    pub reference_kl: f64,
    /// Share of decisions whose probability ratio was clipped.
    pub clipped: f64,
    /// Seconds playing games.
    pub play_seconds: f64,
    /// Seconds updating the network.
    pub update_seconds: f64,
}

impl WholeLog {
    /// Share of passes among the learner's bidding decisions.
    pub fn pass_rate(&self) -> f64 {
        self.passes as f64 / self.bid_decisions.max(1) as f64
    }
}

/// A learner snapshot in the pool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WholeSnapshot {
    /// Iterations completed when it was taken.
    pub iteration: usize,
    /// File name in `OUT/snapshots`.
    pub file: String,
    /// SHA-256 of the model file, hexadecimal.
    pub sha256: String,
}

/// Progress of a run, written as `checkpoint/state.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WholeState {
    /// The recipe the run was started with.
    pub recipe: WholeRecipe,
    /// One log per completed iteration.
    pub logs: Vec<WholeLog>,
    /// Every snapshot taken, oldest first.
    pub snapshots: Vec<WholeSnapshot>,
    /// Directory of the latest checkpoint and the SHA-256 of its weights
    /// and optimizer files.
    pub checkpoint: Option<(String, [String; 2])>,
}

/// The result of [`run`].
#[derive(Debug)]
pub struct WholeRun {
    /// The current learner as a model file.
    pub model: Vec<u8>,
    /// Progress.
    pub state: WholeState,
    /// Why it stopped.
    pub stop: crate::rl::RlStop,
}

/// The recipe of a run starting from model file `start`.
///
/// # Errors
///
/// If `start` is not a supported model file or its size would exceed
/// [`MAX_MODEL_BYTES`].
pub fn recipe(start: &[u8], hyper: WholeHyper) -> io::Result<WholeRecipe> {
    let header = read_header(start).map_err(|e| io::Error::other(format!("{e:?}")))?;
    check_size(start.len())?;
    Ok(WholeRecipe {
        whole_format: WHOLE_FORMAT,
        encoder_version: header.encoder_version,
        start_sha256: hex(&sha256(start)),
        hidden: header.shape.hidden,
        layers: header.shape.layers,
        hyper,
    })
}

fn check_size(bytes: usize) -> io::Result<()> {
    if bytes >= MAX_MODEL_BYTES {
        return Err(io::Error::other(format!(
            "a model file of {bytes} bytes would reach the limit of {MAX_MODEL_BYTES} bytes (D-63)"
        )));
    }
    Ok(())
}

/// The frozen models an iteration plays with.
struct Models {
    learner: Arc<NeuralModel>,
    reference: Arc<NeuralModel>,
    snapshots: Vec<Arc<NeuralModel>>,
}

fn pool_player(
    kind: PoolKind,
    models: &Models,
    snapshot: usize,
    seed: u64,
) -> Box<dyn Player + Send + Sync> {
    let classic = |profile: Profile| Box::new(Opponent { profile, seed });
    match kind {
        PoolKind::Easy => classic(Level::Easy.profile()),
        PoolKind::Medium => classic(Level::Medium.profile()),
        PoolKind::Strong => classic(Level::Strong.profile()),
        PoolKind::Reference => Box::new(NeuralOpponent::new(
            Ok(models.reference.clone()),
            rules_of_thumb(seed),
        )),
        PoolKind::Snapshot => {
            let Some(model) = (!models.snapshots.is_empty())
                .then(|| models.snapshots[snapshot % models.snapshots.len()].clone())
            else {
                return pool_player(PoolKind::Reference, models, snapshot, seed);
            };
            // A snapshot decides every phase, Kontra/Re included, and
            // samples at temperature 1 so the pool stays varied.
            let classic = Opponent {
                profile: Profile {
                    search_kontra: true,
                    ..Level::Easy.profile()
                },
                seed,
            };
            Box::new(
                NeuralOpponent::new(Ok(model), classic)
                    .with_choice(Choice::Level(PolicyLevel::Medium)),
            )
        }
    }
}

fn draw(hyper: &WholeHyper, r: u64) -> PoolKind {
    let total: u64 = hyper.pool.iter().map(|&(_, w)| u64::from(w)).sum();
    let mut x = r % total;
    for &(kind, w) in &hyper.pool {
        if x < u64::from(w) {
            return kind;
        }
        x -= u64::from(w);
    }
    unreachable!("x < total")
}

/// One learner decision from `view` alone: samples an action from the
/// learner's masked policy with the uniform draw `u` in [0, 1). Reward and
/// win are filled in after the game. `reference` is consulted in card play
/// only; `anchor` asks for the rules of thumb's choice in the pre-play
/// phases.
///
/// # Errors
///
/// If an action has no index or the learner gives a non-finite policy.
pub fn whole_step(
    view: &PlayerView,
    learner: &NeuralModel,
    reference: Option<&NeuralModel>,
    anchor: bool,
    u: f32,
) -> io::Result<WholeStep> {
    let indices: Vec<usize> = view
        .legal_actions
        .iter()
        .map(|&a| action_index(a).ok_or_else(|| io::Error::other("action without index")))
        .collect::<io::Result<_>>()?;
    let kind = decision_kind(view);
    let features = learner.features(view);
    let out = learner.forward_all(features.clone());
    let probs = masked_softmax(&out.logits, &indices)
        .ok_or_else(|| io::Error::other("learner gave a non-finite policy"))?;
    let reference = match reference {
        Some(r) if kind == KIND_CARD => {
            if r.header().encoder_version != learner.header().encoder_version {
                return Err(io::Error::other(
                    "learner and reference use different encoders",
                ));
            }
            masked_softmax(&r.forward_all(features.clone()).logits, &indices)
                .ok_or_else(|| io::Error::other("reference gave a non-finite policy"))?
        }
        _ => Vec::new(),
    };
    let anchor = if anchor && kind < KIND_CARD {
        BaselineOpponent
            .decide(view)
            .and_then(|a| view.legal_actions.iter().position(|&l| l == a))
    } else {
        None
    };
    let mut taken = probs.len() - 1;
    let mut acc = 0.0;
    for (i, &p) in probs.iter().enumerate() {
        acc += p;
        if u < acc {
            taken = i;
            break;
        }
    }
    let entropy = -probs
        .iter()
        .filter(|&&p| p > 0.0)
        .map(|&p| p * p.ln())
        .sum::<f32>();
    Ok(WholeStep {
        seat: view.seat,
        kind,
        action: view.legal_actions[taken],
        features,
        legal: indices.iter().map(|&i| i as u16).collect(),
        taken,
        log_prob: probs[taken].max(f32::MIN_POSITIVE).ln(),
        entropy,
        value: out.value,
        reference,
        anchor,
        reward: 0.0,
        won: false,
    })
}

/// Plays game `game` of iteration `iteration` (from 0) of a run with
/// `hyper` and returns it from the learner's side.
fn play_game(
    hyper: &WholeHyper,
    models: &Models,
    iteration: usize,
    game: usize,
) -> io::Result<WholePlayed> {
    let key = |k: u64| mix(mix(mix(hyper.seed ^ k, iteration as u64), game as u64), 0);
    let learner = learner_seats(game);
    let kind = draw(hyper, key(POOL_KEY));
    let opponents = seat_kinds([kind, kind], learner, (key(MIXED_KEY) & 1) as usize);
    let snapshot = (key(POOL_KEY) >> 32) as usize;
    let seed_of = |seat: Seat| mix(key(OPPONENT_KEY), seat.index() as u64);
    let players: Vec<Option<Box<dyn Player + Send + Sync>>> = Seat::ALL
        .into_iter()
        .map(|s| opponents[s.index()].map(|kind| pool_player(kind, models, snapshot, seed_of(s))))
        .collect();
    let anchored = hyper.anchor_at(iteration) > 0.0;
    let referenced = hyper.reference_weight > 0.0;
    let mut rngs = Seat::ALL.map(|s| SplitMix(mix(key(SAMPLE_KEY), s.index() as u64)));
    let deal_seed = key(DEAL_KEY);
    let mut game = Game::new(deal_seed, RULES);
    let mut steps: Vec<WholeStep> = Vec::new();
    let mut actions = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let action = match &players[seat.index()] {
            None => {
                let u = rngs[seat.index()].unit();
                let step = whole_step(
                    &view,
                    &models.learner,
                    referenced.then_some(&*models.reference),
                    anchored,
                    u,
                )?;
                let action = step.action;
                steps.push(step);
                action
            }
            Some(player) => {
                player
                    .decide(&view, None)
                    .ok_or_else(|| io::Error::other("a player found no action"))?
                    .action
            }
        };
        game.apply(action)
            .map_err(|e| io::Error::other(format!("illegal action: {e:?}")))?;
        actions.push(action);
    }
    let (points, thrown_in, winners, declarer, declarer_won) = match game.result() {
        Some(r) => {
            let declarer = r.outcome.declarer;
            let won = Seat::ALL.map(|s| (s == declarer) == r.won);
            (r.seeger_fabian(), false, won, Some(declarer), r.won)
        }
        None => ([0; 3], true, [false; 3], None, false),
    };
    Ok(WholePlayed {
        deal_seed,
        actions,
        table: [kind, kind],
        opponents,
        declarer,
        learner,
        points,
        thrown_in,
        contract: game.contract(),
        kontra: game.kontra(),
        declarer_won,
        steps: steps
            .into_iter()
            .map(|mut s| {
                s.reward = points[s.seat.index()] as f32;
                s.won = winners[s.seat.index()];
                s
            })
            .collect(),
    })
}

fn play_iteration(
    hyper: &WholeHyper,
    models: &Models,
    iteration: usize,
    limits: &RlLimits,
) -> io::Result<Vec<WholePlayed>> {
    let next = AtomicUsize::new(0);
    let threads = std::num::NonZeroUsize::new(limits.cpus.get() / limits.workers)
        .unwrap_or(std::num::NonZeroUsize::MIN);
    let mut results: Vec<(usize, io::Result<WholePlayed>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..limits.workers.get())
            .map(|_| {
                scope.spawn(|| {
                    skat_analysis::with_max_threads(threads, || {
                        let mut done = Vec::new();
                        loop {
                            let g = next.fetch_add(1, Ordering::Relaxed);
                            if g >= hyper.games {
                                break done;
                            }
                            done.push((g, play_game(hyper, models, iteration, g)));
                        }
                    })
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("game worker"))
            .collect()
    });
    results.sort_by_key(|(g, _)| *g);
    results.into_iter().map(|(_, r)| r).collect()
}

/// Plays one game of iteration `iteration` of a run with `hyper`, the
/// learner being `learner` and the reference `reference` (tests and
/// inspection; a run plays its games through [`run`]).
///
/// # Errors
///
/// If a model gives an unusable output or a player no action.
pub fn play_one(
    hyper: &WholeHyper,
    learner: &[u8],
    reference: &[u8],
    iteration: usize,
    game: usize,
) -> io::Result<WholePlayed> {
    let models = Models {
        learner: load_model(learner)?,
        reference: load_model(reference)?,
        snapshots: Vec::new(),
    };
    play_game(hyper, &models, iteration, game)
}

/// Statistics of an update.
#[derive(Default)]
struct UpdateStats {
    policy: f64,
    clipped: f64,
    steps: usize,
    anchor_ce: f64,
    anchor_rows: usize,
    kl: f64,
    kl_rows: usize,
}

/// Mini-batch tensors of learner decisions.
struct Batch {
    features: Tensor<2>,
    mask: Tensor<2>,
    taken: Tensor<2>,
    reference: Tensor<2>,
    reference_entropy: Tensor<2>,
    /// 1 for card-play rows with a reference policy, else 0.
    reference_row: Tensor<2>,
    anchor: Tensor<2>,
    /// 1 for rows with an anchor, else 0.
    anchor_row: Tensor<2>,
    entropy_weight: Tensor<2>,
    log_prob: Tensor<2>,
    advantage: Tensor<2>,
    reward: Tensor<2>,
    won: Tensor<2>,
    anchor_rows: usize,
    reference_rows: usize,
}

fn batch(steps: &[&WholeStep], advantages: &[f32], hyper: &WholeHyper, device: &Device) -> Batch {
    let n = steps.len();
    let inputs = steps[0].features.len();
    let mut features = Vec::with_capacity(n * inputs);
    let mut mask = vec![-1e9f32; n * ACTIONS];
    let mut taken = vec![0.0f32; n * ACTIONS];
    let mut reference = vec![0.0f32; n * ACTIONS];
    let mut anchor = vec![0.0f32; n * ACTIONS];
    let mut reference_entropy = vec![0.0f32; n];
    let mut reference_row = vec![0.0f32; n];
    let mut anchor_row = vec![0.0f32; n];
    let mut entropy_weight = Vec::with_capacity(n);
    for (b, s) in steps.iter().enumerate() {
        features.extend_from_slice(&s.features);
        for &a in &s.legal {
            mask[b * ACTIONS + a as usize] = 0.0;
        }
        taken[b * ACTIONS + s.legal[s.taken] as usize] = 1.0;
        if !s.reference.is_empty() {
            reference_row[b] = 1.0;
            let mut h = 0.0;
            for (i, &a) in s.legal.iter().enumerate() {
                reference[b * ACTIONS + a as usize] = s.reference[i];
                if s.reference[i] > 0.0 {
                    h -= s.reference[i] * s.reference[i].ln();
                }
            }
            reference_entropy[b] = h;
        }
        if let Some(position) = s.anchor {
            anchor_row[b] = 1.0;
            anchor[b * ACTIONS + s.legal[position] as usize] = 1.0;
        }
        entropy_weight.push(if s.kind < KIND_CARD {
            hyper.preplay_entropy_weight
        } else {
            hyper.entropy_weight
        });
    }
    let column = |v: Vec<f32>| tensor(v, [n, 1], device);
    Batch {
        features: tensor(features, [n, inputs], device),
        mask: tensor(mask, [n, ACTIONS], device),
        taken: tensor(taken, [n, ACTIONS], device),
        reference: tensor(reference, [n, ACTIONS], device),
        reference_entropy: column(reference_entropy),
        anchor_rows: anchor_row.iter().filter(|&&x| x > 0.0).count(),
        reference_rows: reference_row.iter().filter(|&&x| x > 0.0).count(),
        reference_row: column(reference_row),
        anchor: tensor(anchor, [n, ACTIONS], device),
        anchor_row: column(anchor_row),
        entropy_weight: column(entropy_weight),
        log_prob: column(steps.iter().map(|s| s.log_prob).collect()),
        advantage: column(advantages.to_vec()),
        reward: column(steps.iter().map(|s| s.reward).collect()),
        won: column(steps.iter().map(|s| f32::from(u8::from(s.won))).collect()),
    }
}

/// The loss of a mini-batch (rows of every phase) and its statistics:
/// surrogate, clipped share, anchor cross-entropy sum, KL sum.
fn loss(
    net: &PolicyValueNet,
    b: Batch,
    hyper: &WholeHyper,
    anchor_weight: f32,
) -> (Tensor<1>, [f64; 4], [usize; 2]) {
    let counts = [b.anchor_rows, b.reference_rows];
    let o = net.forward_all(b.features);
    let log_p = log_softmax(o.policy + b.mask, 1);
    let taken_log_p = (log_p.clone() * b.taken.clone()).sum_dim(1);
    let ratio = (taken_log_p - b.log_prob).exp();
    let unclipped = ratio.clone() * b.advantage.clone();
    let clipped = ratio.clone().clamp(1.0 - hyper.clip, 1.0 + hyper.clip) * b.advantage;
    let surrogate = unclipped.min_pair(clipped).mean().neg();
    let entropy = (log_p.clone().exp() * log_p.clone()).sum_dim(1).neg();
    let entropy_bonus = (entropy * b.entropy_weight).mean();
    let anchor_ce = (b.anchor * log_p.clone()).sum_dim(1).neg() * b.anchor_row;
    let cross = (b.reference * log_p).sum_dim(1).neg();
    let kl = (cross.clone() - b.reference_entropy) * b.reference_row.clone();
    let value = ((o.value - b.reward.clone()) / VALUE_SCALE)
        .powi_scalar(2)
        .mean();
    let score = (o.score * b.taken.clone()).sum_dim(1);
    let score = ((score - b.reward) / VALUE_SCALE).powi_scalar(2).mean();
    let x = (o.win * b.taken).sum_dim(1);
    let win =
        (x.clone().clamp_min(0.0) - x.clone() * b.won + (x.abs().neg().exp() + 1.0).log()).mean();
    let out_of_range = {
        let r = ratio.into_data().try_to_vec::<f32>().expect("f32");
        r.iter().filter(|&&r| (r - 1.0).abs() > hyper.clip).count() as f64 / r.len().max(1) as f64
    };
    let stats = [
        scalar(surrogate.clone()),
        out_of_range,
        scalar(anchor_ce.clone().sum()),
        scalar(kl.sum()),
    ];
    let total = surrogate
        + value * hyper.value_weight
        + score * hyper.score_weight
        + win * hyper.win_weight
        - entropy_bonus
        + anchor_ce.mean() * anchor_weight
        + (cross * b.reference_row).mean() * hyper.reference_weight;
    (total, stats, counts)
}

/// One PPO update over `steps`. Advantages: reward minus the acting value,
/// normalised over the iteration.
fn update(
    mut net: PolicyValueNet,
    optim: &mut ModuleOptimizer,
    steps: &[WholeStep],
    hyper: &WholeHyper,
    iteration: usize,
    device: &Device,
) -> (PolicyValueNet, UpdateStats) {
    let raw: Vec<f32> = steps
        .iter()
        .map(|s| (s.reward - s.value) / VALUE_SCALE)
        .collect();
    let n = raw.len().max(1) as f32;
    let mean = raw.iter().sum::<f32>() / n;
    let std = (raw.iter().map(|a| (a - mean).powi(2)).sum::<f32>() / n).sqrt();
    let advantages: Vec<f32> = raw.iter().map(|a| (a - mean) / (std + 1e-6)).collect();
    let anchor_weight = hyper.anchor_at(iteration);
    let mut stats = UpdateStats::default();
    if steps.is_empty() {
        return (net, stats);
    }
    for pass in 0..hyper.passes {
        let mut rng = SplitMix(mix(
            mix(hyper.seed ^ ORDER_KEY, iteration as u64),
            pass as u64,
        ));
        let mut order: Vec<usize> = (0..steps.len()).collect();
        for i in (1..order.len()).rev() {
            let j = (rng.next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        for chunk in order.chunks(hyper.batch.max(1)) {
            let rows: Vec<&WholeStep> = chunk.iter().map(|&i| &steps[i]).collect();
            let adv: Vec<f32> = chunk.iter().map(|&i| advantages[i]).collect();
            let (total, [policy, clipped, anchor_ce, kl], [anchor_rows, kl_rows]) = loss(
                &net,
                batch(&rows, &adv, hyper, device),
                hyper,
                anchor_weight,
            );
            stats.policy += policy;
            stats.clipped += clipped;
            stats.anchor_ce += anchor_ce;
            stats.anchor_rows += anchor_rows;
            stats.kl += kl;
            stats.kl_rows += kl_rows;
            stats.steps += 1;
            let grads = GradientsParams::from_grads(total.backward(), &net);
            net = optim.step(hyper.learning_rate, net, grads);
        }
    }
    (net, stats)
}

/// One PPO update of model file `model` over `steps` with fresh Adam state
/// on `device` (an autodiff device), as iteration `iteration` of a run with
/// `hyper` would make it; returns the updated model file.
///
/// # Errors
///
/// If `model` is not a valid model file, does not match the steps' encoder
/// or the result would reach [`MAX_MODEL_BYTES`].
pub fn update_model(
    model: &[u8],
    steps: &[WholeStep],
    hyper: &WholeHyper,
    iteration: usize,
    device: &Device,
) -> io::Result<Vec<u8>> {
    let header = read_header(model).map_err(|e| io::Error::other(format!("{e:?}")))?;
    if steps
        .iter()
        .any(|s| s.features.len() != header.shape.inputs)
    {
        return Err(io::Error::other(
            "step features do not match the model encoder",
        ));
    }
    let mut optim = AdamConfig::new().init();
    let (net, _) = update(
        load_net(model, device)?,
        &mut optim,
        steps,
        hyper,
        iteration,
        device,
    );
    whole_model_file(net.valid(), &header)
}

/// The exported model file: every phase, below [`MAX_MODEL_BYTES`].
fn whole_model_file(net: PolicyValueNet, start: &ModelHeader) -> io::Result<Vec<u8>> {
    let header = ModelHeader {
        phases: Phases::ALL,
        ..*start
    };
    let bytes = write_model(&header, net).map_err(|e| io::Error::other(format!("{e:?}")))?;
    check_size(bytes.len())?;
    Ok(bytes)
}

fn write_state(dir: &Path, state: &WholeState) -> io::Result<()> {
    let mut bytes = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    bytes.push(b'\n');
    write_atomic(&dir.join("state.json"), &bytes)
}

fn summarise(
    iteration: usize,
    hyper: &WholeHyper,
    games: &[WholePlayed],
    steps: &[WholeStep],
) -> WholeLog {
    let mut kinds: Vec<(PoolKind, KindLog)> = PoolKind::ALL
        .iter()
        .map(|&k| (k, KindLog::default()))
        .collect();
    let mut contracts = ContractMix::default();
    let (mut seat_games, mut sum) = (0usize, 0i64);
    let mut thrown_in = 0;
    for g in games {
        thrown_in += usize::from(g.thrown_in);
        let log = &mut kinds
            .iter_mut()
            .find(|(k, _)| *k == g.table[0])
            .expect("every kind")
            .1;
        log.games += 1;
        for seat in 0..3 {
            if g.learner[seat] {
                log.learner_seats += 1;
                log.learner_points += i64::from(g.points[seat]);
                seat_games += 1;
                sum += i64::from(g.points[seat]);
                if g.declarer.is_some_and(|d| d.index() == seat) {
                    log.declarer_seats += 1;
                    log.declarer_points += i64::from(g.points[seat]);
                    if let Some(c) = g.contract {
                        contracts.declared += 1;
                        match c.game {
                            GameType::Farbe(_) => contracts.farbe += 1,
                            GameType::Grand => contracts.grand += 1,
                            GameType::Null => contracts.null += 1,
                        }
                        contracts.hand += usize::from(c.hand);
                        contracts.ouvert += usize::from(c.ouvert);
                        contracts.announced += usize::from(c.schneider || c.schwarz);
                        contracts.won += usize::from(g.declarer_won);
                    }
                }
            } else {
                log.opponent_seats += 1;
                log.opponent_points += i64::from(g.points[seat]);
            }
        }
    }
    let mut stats: Vec<KindStats> = KINDS
        .iter()
        .map(|k| KindStats {
            kind: (*k).to_string(),
            ..KindStats::default()
        })
        .collect();
    let (mut bid_decisions, mut passes) = (0, 0);
    let (mut kontra_decisions, mut kontra_said) = (0, 0);
    for s in steps {
        let k = &mut stats[s.kind];
        k.decisions += 1;
        k.entropy += f64::from(s.entropy);
        if s.kind == 0 {
            bid_decisions += 1;
            passes += usize::from(s.action == Action::Pass);
        }
        if s.kind == KIND_KONTRA {
            kontra_decisions += 1;
            kontra_said += usize::from(matches!(s.action, Action::Kontra | Action::Re));
        }
    }
    for k in &mut stats {
        k.entropy /= k.decisions.max(1) as f64;
    }
    let n = steps.len().max(1) as f64;
    WholeLog {
        iteration: iteration + 1,
        games: games.len(),
        thrown_in,
        decisions: steps.len(),
        pool: kinds.into_iter().filter(|(_, l)| l.games > 0).collect(),
        mean_points: sum as f64 / seat_games.max(1) as f64,
        bid_decisions,
        passes,
        contracts,
        kontra_decisions,
        kontra_said,
        kinds: stats,
        anchor_weight: hyper.anchor_at(iteration),
        policy_loss: 0.0,
        value_rmse: (steps
            .iter()
            .map(|s| f64::from(s.reward - s.value).powi(2))
            .sum::<f64>()
            / n)
            .sqrt(),
        anchor_ce: 0.0,
        reference_kl: 0.0,
        clipped: 0.0,
        play_seconds: 0.0,
        update_seconds: 0.0,
    }
}

fn checkpoint_dir(out: &Path) -> PathBuf {
    out.join("checkpoint")
}

/// Runs (or resumes) the whole-game run in `out` with `recipe`, starting
/// from model file `start` (also the reference), training on `device` (an
/// autodiff device). After every iteration it writes a checkpoint and the
/// current learner as `OUT/model.gcnn` and passes the log to `progress`,
/// which may stop the run by returning `false`.
///
/// # Errors
///
/// On IO errors, a run directory with another recipe, a checkpoint or
/// snapshot that does not match its hash, a start model that does not
/// match the recipe, a model giving unusable outputs or an exported model
/// of [`MAX_MODEL_BYTES`] or more.
pub fn run(
    out: &Path,
    recipe: &WholeRecipe,
    start: &[u8],
    device: &Device,
    limits: RlLimits,
    mut progress: impl FnMut(&WholeLog) -> bool,
) -> io::Result<WholeRun> {
    let began = Instant::now();
    if hex(&sha256(start)) != recipe.start_sha256 {
        return Err(io::Error::other(
            "the start model does not match the recipe",
        ));
    }
    if recipe.hyper.pool.iter().all(|&(_, w)| w == 0) {
        return Err(io::Error::other("the pool needs a positive weight"));
    }
    let hyper = &recipe.hyper;
    let header = read_header(start).map_err(|e| io::Error::other(format!("{e:?}")))?;
    check_size(start.len())?;
    let shape = header.shape;
    let dir = checkpoint_dir(out);
    let snaps = out.join("snapshots");
    fs::create_dir_all(&dir)?;
    fs::create_dir_all(&snaps)?;
    let adam = AdamConfig::new();
    let reference = load_model(start)?;

    let (mut net, mut optim, mut state) = match fs::read(dir.join("state.json")) {
        Ok(bytes) => {
            let state: WholeState = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            if state.recipe != *recipe {
                return Err(io::Error::other(format!(
                    "{} holds a run with another recipe",
                    out.display()
                )));
            }
            let (net, optim) = match &state.checkpoint {
                Some((name, [w, o])) => {
                    let weights = read_verified(&dir.join(name).join("weights.bpk"), w)?;
                    let optimizer = read_verified(&dir.join(name).join("optimizer.bpk"), o)?;
                    let optim: ModuleOptimizer = adam
                        .init()
                        .from_bytes(Bytes::from_bytes_vec(optimizer))
                        .map_err(io::Error::other)?;
                    (from_record(shape, weights, device)?, optim)
                }
                None => (load_net(start, device)?, adam.init()),
            };
            (net, optim, state)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let state = WholeState {
                recipe: recipe.clone(),
                logs: Vec::new(),
                snapshots: Vec::new(),
                checkpoint: None,
            };
            (load_net(start, device)?, adam.init(), state)
        }
        Err(e) => return Err(e),
    };
    let mut pool: Vec<Arc<NeuralModel>> = Vec::new();
    for s in &state.snapshots {
        pool.push(load_model(&read_verified(
            &snaps.join(&s.file),
            &s.sha256,
        )?)?);
    }

    let stop = loop {
        let iteration = state.logs.len();
        if iteration >= limits.iterations {
            break crate::rl::RlStop::Iterations;
        }
        if began.elapsed() >= limits.wall_time {
            break crate::rl::RlStop::WallTime;
        }
        let current = whole_model_file(net.valid(), &header)?;
        if iteration > 0
            && hyper.snapshot_every > 0
            && iteration.is_multiple_of(hyper.snapshot_every)
            && state
                .snapshots
                .last()
                .is_none_or(|s| s.iteration != iteration)
        {
            let file = format!("iter-{iteration:05}.gcnn");
            write_atomic(&snaps.join(&file), &current)?;
            state.snapshots.push(WholeSnapshot {
                iteration,
                file,
                sha256: hex(&sha256(&current)),
            });
            pool.push(load_model(&current)?);
        }
        let keep = hyper.pool_snapshots.min(pool.len());
        let models = Models {
            learner: load_model(&current)?,
            reference: reference.clone(),
            snapshots: pool[pool.len() - keep..].to_vec(),
        };
        let played_at = Instant::now();
        let games = play_iteration(hyper, &models, iteration, &limits)?;
        let play_seconds = played_at.elapsed().as_secs_f64();
        let steps: Vec<WholeStep> = games.iter().flat_map(|g| g.steps.clone()).collect();
        let mut log = summarise(iteration, hyper, &games, &steps);
        let updated_at = Instant::now();
        let (next, stats) = update(net, &mut optim, &steps, hyper, iteration, device);
        net = next;
        let per = stats.steps.max(1) as f64;
        log.policy_loss = stats.policy / per;
        log.clipped = stats.clipped / per;
        log.anchor_ce = stats.anchor_ce / stats.anchor_rows.max(1) as f64;
        log.reference_kl = stats.kl / stats.kl_rows.max(1) as f64;
        log.play_seconds = play_seconds;
        log.update_seconds = updated_at.elapsed().as_secs_f64();
        state.logs.push(log);

        // Each iteration's files go into their own directory; `state.json`,
        // written last and atomically, points at it with their hashes.
        let name = format!("iter-{:05}", iteration + 1);
        let weights = record_bytes(&net);
        let optimizer = optim.into_bytes().map_err(io::Error::other)?.to_vec();
        fs::create_dir_all(dir.join(&name))?;
        write_atomic(&dir.join(&name).join("weights.bpk"), &weights)?;
        write_atomic(&dir.join(&name).join("optimizer.bpk"), &optimizer)?;
        write_atomic(
            &out.join("model.gcnn"),
            &whole_model_file(net.valid(), &header)?,
        )?;
        state.checkpoint = Some((
            name.clone(),
            [hex(&sha256(&weights)), hex(&sha256(&optimizer))],
        ));
        write_state(&dir, &state)?;
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() && entry.file_name() != name.as_str() {
                fs::remove_dir_all(entry.path())?;
            }
        }
        if !progress(state.logs.last().expect("just pushed")) {
            break crate::rl::RlStop::Stopped;
        }
    };
    Ok(WholeRun {
        model: whole_model_file(net.valid(), &header)?,
        state,
        stop,
    })
}
