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
use skat_core::{
    Action, CardSet, Contract, Game, GameType, KontraLevel, Phase, PlayerView, Rank, Seat, Suit,
};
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

const KIND_SKAT: usize = 1;
const KIND_ANSAGE: usize = 3;
const KIND_CARD: usize = 4;
const KIND_KONTRA: usize = 5;

const DEAL_KEY: u64 = 0x7768_6465_616c;
const POOL_KEY: u64 = 0x7768_706f_6f6c;
const OPPONENT_KEY: u64 = 0x7768_6f70_706f;
const SAMPLE_KEY: u64 = 0x7768_7361_6d70;
const ORDER_KEY: u64 = 0x7768_6f72_6465;
const MIXED_KEY: u64 = 0x7768_6d69_7865;
const NULL_DEAL_KEY: u64 = 0x7768_6e64_6c73;
const SPARSE_KEY: u64 = 0x7768_7370_7273;
const GAUNTLET_KEY: u64 = 0x7768_6761_6e74;

/// Candidate deals tried per curriculum game before it falls back to the
/// unfiltered deal.
pub const SPARSE_TRIES: usize = 4096;

/// A kind of rare contract the sparse-contract curriculum deals towards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sparse {
    /// A hand of low cards for a Null game.
    Null,
    /// A hand the rules of thumb themselves play Null with: at most one suit
    /// in which the declarer could be forced to take a trick. Dealt by
    /// `--null-deal-share`, not part of the [`Sparse::ALL`] cycle.
    NullRisk,
    /// A strong hand worth playing Hand (without the Skat).
    Hand,
    /// A hand so lopsided that an open game can pay (a very low hand or four
    /// Jacks with Aces).
    Ouvert,
}

impl Sparse {
    /// Every kind, in the order the curriculum cycles through them.
    pub const ALL: [Sparse; 3] = [Sparse::Null, Sparse::Hand, Sparse::Ouvert];

    /// Whether the ten cards `hand` suit this kind of contract. A coarse
    /// filter of the deal, not a rule of play: it only decides which deals
    /// the learner meets, never what it must declare.
    pub fn suits(self, hand: CardSet) -> bool {
        let (mut jacks, mut aces, mut low) = (0, 0, 0);
        let mut suit_len = [0usize; 4];
        for c in hand.iter() {
            low += usize::from(c.rank().index());
            match c.rank() {
                Rank::Bube => jacks += 1,
                Rank::Ass => aces += 1,
                _ => {}
            }
            if c.rank() != Rank::Bube {
                suit_len[Suit::ALL.iter().position(|&s| s == c.suit()).expect("suit")] += 1;
            }
        }
        let longest = suit_len.into_iter().max().unwrap_or(0);
        match self {
            // Mean of a random hand is 35.
            Sparse::Null => low <= 22,
            Sparse::NullRisk => skat_analysis::hand::null_risks(hand) <= 1,
            Sparse::Hand => {
                (jacks >= 3 && aces >= 2) || (jacks >= 2 && jacks + longest >= 8 && aces >= 2)
            }
            Sparse::Ouvert => low <= 17 || (jacks == 4 && aces >= 2),
        }
    }
}

/// The deal seed of a curriculum game: `seed` itself or the first of
/// [`SPARSE_TRIES`] derived seeds in which a learner seat holds a hand that
/// suits `kind`; `seed` if there is none. Deterministic.
pub fn sparse_deal(seed: u64, learner: [bool; 3], kind: Sparse) -> (u64, bool) {
    for attempt in 0..SPARSE_TRIES {
        let candidate = if attempt == 0 {
            seed
        } else {
            mix(seed, attempt as u64)
        };
        let game = Game::new(candidate, RULES);
        if Seat::ALL
            .into_iter()
            .any(|s| learner[s.index()] && kind.suits(game.view(s).hand))
        {
            return (candidate, true);
        }
    }
    (seed, false)
}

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
    /// Share of games (0 to 1) dealt by the sparse-contract curriculum: the
    /// deal is searched until a learner seat holds a hand for Null, Hand or
    /// Ouvert (cycling by game). 0 keeps today's plain deals.
    #[serde(default)]
    pub sparse_share: f32,
    /// Advantages of the Hand/pick-up and declaration decisions are
    /// normalised per contract kind (Hand, pick-up, Null, Ouvert, other
    /// games) instead of over the whole iteration, so rare contracts are
    /// not judged against the common ones.
    #[serde(default)]
    pub contract_norm: bool,
    /// Entropy floor (nats) of the Hand/pick-up and declaration decisions:
    /// below it a hinge penalty pushes the policy back up; 0 is off.
    #[serde(default)]
    pub declaration_entropy_floor: f32,
    /// Weight of that penalty (mean over the affected rows).
    #[serde(default)]
    pub declaration_floor_weight: f32,
    /// Absolute weight of a cross-entropy towards the plain Null declaration
    /// where the declarer's ten cards could carry it (at most one risky
    /// suit); it does not decay with the anchor. 0 is off.
    #[serde(default)]
    pub null_anchor: f32,
    /// Absolute weight of a cross-entropy towards holding or bidding up to
    /// the Null value (23) with a hand that could carry Null (at most one
    /// risky suit); it does not decay with the anchor. Without it a model
    /// that stopped bidding such hands never reaches a Null again. 0 is off.
    #[serde(default, skip_serializing_if = "is_off")]
    pub null_bid_anchor: f32,
    /// Absolute weight of a cross-entropy towards Classic Strong's card in
    /// the learner's own Null games (from the learner's view). 0 is off.
    #[serde(default)]
    pub null_card_anchor: f32,
    /// Share of games (0 to 1) dealt so that a learner seat holds a hand the
    /// rules of thumb play Null with ([`Sparse::NullRisk`]); drawn before
    /// the sparse-contract curriculum. 0 is off.
    #[serde(default)]
    pub null_deal_share: f32,
    /// In those Null deals the opponents pass at the bidding, so the learner
    /// meets the declaration it would otherwise rarely reach.
    #[serde(default)]
    pub null_free_bid: bool,
    /// In those Null deals the declaration is fixed to Null where
    /// [`null_choice`] finds one (a planned action: trained by the Null anchor, not
    /// by the PPO surrogate), so the Null card play gets enough games.
    #[serde(default)]
    pub null_plan: bool,
    /// Extra supervised epochs per iteration over the Null-game card rows
    /// alone (cross-entropy to Classic Strong's card). Null rows are a few
    /// per cent of an iteration, too few Adam steps for the PPO passes to
    /// teach the card play. 0 is off.
    #[serde(default)]
    pub null_card_epochs: usize,
    /// Extra Null warm-up games per iteration: Null-risk deals, opponents
    /// pass, Null declared by plan. Only their Null card rows are used (the
    /// supervised epochs above); they are not logged and not part of the
    /// PPO update, so the iteration's statistics stay those of the ordinary
    /// games. 0 is off.
    #[serde(default)]
    pub null_warm_games: usize,
    /// Learning-rate factor of the supervised Null card epochs (0 counts as
    /// 1).
    #[serde(default)]
    pub null_card_lr_scale: f64,
    /// Null-game card rows (the rows of the Null card anchor) are trained by
    /// that supervised anchor alone: no PPO surrogate, no entropy bonus and
    /// no KL pull towards the reference. Their sampled-game advantage is
    /// noise against a few hundred rows, and entropy/KL erode the Strong
    /// labels the warm start taught.
    #[serde(default)]
    pub null_card_protect: bool,
    /// The learner declares Null (Ouvert included) only where
    /// [`null_choice`]'s filter holds (at most one risky suit in its ten
    /// cards): elsewhere the Null announcements are not legal for it. Null
    /// games from hands outside the filter lose, and the declaration head
    /// cannot tell the hands apart on its own.
    #[serde(default)]
    pub null_filter: bool,
    /// A gauntlet against Strong runs every this many iterations (0: never).
    /// It is logged only, never trained on.
    #[serde(default)]
    pub gauntlet_every: usize,
    /// Games per gauntlet (a multiple of 6 rotates every seating evenly).
    #[serde(default)]
    pub gauntlet_games: usize,
    /// Run seed.
    pub seed: u64,
}

fn is_off(weight: &f32) -> bool {
    *weight == 0.0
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
            sparse_share: 0.0,
            contract_norm: false,
            declaration_entropy_floor: 0.0,
            declaration_floor_weight: 0.0,
            null_anchor: 0.0,
            null_bid_anchor: 0.0,
            null_card_anchor: 0.0,
            null_deal_share: 0.0,
            null_free_bid: false,
            null_plan: false,
            null_card_epochs: 0,
            null_warm_games: 0,
            null_card_lr_scale: 0.0,
            null_card_protect: false,
            null_filter: false,
            gauntlet_every: 0,
            gauntlet_games: 0,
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
    /// The action was fixed by the curriculum, not sampled from the policy.
    pub planned: bool,
    /// Absolute weight of the extra Null anchor on this row (0: none); a row
    /// with it is anchored by this weight alone, not the decaying anchor.
    pub null_weight: f32,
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
    /// Risky suits ([`skat_analysis::hand::null_risks`]) of the declarer's
    /// ten cards at the declaration (`None` if thrown in).
    pub declarer_null_risks: Option<usize>,
    /// Whether the sparse-contract curriculum dealt this game.
    pub sparse: bool,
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
    /// Of the Null games (Ouvert included), those the learner won.
    #[serde(default)]
    pub null_won: usize,
    /// Of the Null games, those whose declarer's ten cards hold at most one
    /// risky suit (the filter of [`WholeHyper::null_filter`]).
    #[serde(default)]
    pub null_safe: usize,
    /// Of those, the ones the learner won.
    #[serde(default)]
    pub null_safe_won: usize,
}

/// A gauntlet of the current learner against Classic Strong, played on the
/// same deals every time and logged only (never trained on).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gauntlet {
    /// Games played.
    pub games: usize,
    /// Learner seat-games (one or two seats per game).
    pub seat_games: usize,
    /// Sum of the learner's Seeger-Fabian points over those seat-games.
    pub points: i64,
    /// Learner points per seat-game.
    pub mean_points: f64,
    /// Strong's points per seat-game.
    pub opponent_mean_points: f64,
    /// Games thrown in.
    pub thrown_in: usize,
    /// The contracts the learner declared.
    pub contracts: ContractMix,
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
    /// Declaration decisions where the rules of thumb choose Null.
    #[serde(default)]
    pub null_teacher_rows: usize,
    /// Of them, fixed to Null by `--null-plan` instead of sampled.
    #[serde(default)]
    pub null_planned: usize,
    /// Decisions and entropy per kind, in [`KINDS`] order.
    pub kinds: Vec<KindStats>,
    /// Games dealt by the sparse-contract curriculum (a filtered deal found).
    #[serde(default)]
    pub sparse_games: usize,
    /// The Strong gauntlet after this iteration's update, if one ran.
    #[serde(default)]
    pub gauntlet: Option<Gauntlet>,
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
    /// Mean hinge penalty of the declaration entropy floor over its rows.
    #[serde(default)]
    pub floor_penalty: f64,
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
        PoolKind::Easy => classic(Level::Easy.profile().without_plan()),
        PoolKind::Medium => classic(Level::Medium.profile().without_plan()),
        PoolKind::Strong => classic(Level::Strong.profile().without_plan()),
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
                    ..Level::Easy.profile().without_plan()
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
    whole_step_forced(view, learner, reference, anchor, u, None)
}

/// [`whole_step`] with the action fixed to `forced` (if it is legal): the
/// step records the learner's own probability of it and is marked
/// `planned`, so the PPO update does not treat it as a sampled choice.
pub fn whole_step_forced(
    view: &PlayerView,
    learner: &NeuralModel,
    reference: Option<&NeuralModel>,
    anchor: bool,
    u: f32,
    forced: Option<Action>,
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
    let planned = forced.and_then(|f| view.legal_actions.iter().position(|&l| l == f));
    if let Some(i) = planned {
        taken = i;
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
        planned: planned.is_some(),
        null_weight: 0.0,
        reward: 0.0,
        won: false,
    })
}

/// Position in `view.legal_actions` of the plain Null declaration if the
/// declarer's ten cards could carry it (at most one risky suit, the rules of
/// thumb's own Null threshold), else `None`.
fn null_choice(view: &PlayerView) -> Option<usize> {
    if skat_analysis::hand::null_risks(view.hand) > 1 {
        return None;
    }
    view.legal_actions
        .iter()
        .position(|a| matches!(a, Action::Announce(x) if x.game == GameType::Null && !x.ouvert))
}

/// Position in `view.legal_actions` of holding or bidding at most the Null
/// value with a hand that could carry Null, else `None`.
fn null_bid_choice(view: &PlayerView) -> Option<usize> {
    if skat_analysis::hand::null_risks(view.hand) > 1 {
        return None;
    }
    view.legal_actions.iter().position(|&a| match a {
        Action::Bid(v) => v <= NULL_VALUE,
        Action::Hold => view.bid <= NULL_VALUE,
        _ => false,
    })
}

/// The extra Null anchor of one learner decision (see
/// [`WholeHyper::null_anchor`]): a declaration where [`null_choice`] finds a
/// Null, or a card of a Null game (teacher: Classic Strong).
/// Marks the teacher's choice in `anchor` (a row weighted by the Null anchor
/// only) and returns the weight, 0 if the row is not one.
fn null_teacher_weight(
    view: &PlayerView,
    kind: usize,
    [null_bid_anchor, null_anchor, null_card_anchor]: [f32; 3],
    strong_seed: u64,
    anchor: &mut Option<usize>,
) -> f32 {
    if view.phase == Phase::Reizen && null_bid_anchor > 0.0 {
        if let Some(i) = null_bid_choice(view) {
            *anchor = Some(i);
            return null_bid_anchor;
        }
    } else if kind == KIND_ANSAGE && null_anchor > 0.0 {
        if let Some(i) = null_choice(view) {
            *anchor = Some(i);
            return null_anchor;
        }
    } else if kind == KIND_CARD
        && null_card_anchor > 0.0
        && view.contract.is_some_and(|c| c.game == GameType::Null)
        && let Some(i) = (Opponent {
            profile: Level::Strong.profile().without_plan(),
            seed: strong_seed,
        })
        .decide(view, None)
        .and_then(|d| view.legal_actions.iter().position(|&l| l == d.action))
    {
        *anchor = Some(i);
        return null_card_anchor;
    }
    0.0
}

/// Game value of a plain Null, the highest bid a Null hand may hold.
const NULL_VALUE: u16 = 23;

/// Drops the Null announcements from `view.legal_actions` of an announcing
/// seat whose ten cards hold more than one risky suit
/// ([`WholeHyper::null_filter`]).
fn restrict_null(view: &mut PlayerView) {
    if view.phase == Phase::Ansage && skat_analysis::hand::null_risks(view.hand) > 1 {
        view.legal_actions
            .retain(|a| !matches!(a, Action::Announce(x) if x.game == GameType::Null));
    }
}

/// A Null-game card row trained by the Null card anchor (see
/// [`WholeHyper::null_card_protect`]).
fn null_card_row(s: &WholeStep) -> bool {
    s.kind == KIND_CARD && s.null_weight > 0.0 && s.anchor.is_some()
}

/// How one game is set up: who sits where and which streams drive it.
struct Table {
    deal_seed: u64,
    sparse: bool,
    kind: PoolKind,
    learner: [bool; 3],
    flip: usize,
    snapshot: usize,
    opponent_key: u64,
    sample_key: u64,
    anchored: bool,
    referenced: bool,
    /// Weights of the Null anchors: bidding, declaration, cards.
    null_anchors: [f32; 3],
    /// The opponents pass at the bidding.
    free_bid: bool,
    /// The Null declaration is planned where the rules of thumb choose it.
    plan: bool,
    /// Null announcements are illegal for the learner outside the filter.
    null_filter: bool,
}

/// Plays game `game` of iteration `iteration` (from 0) of a run with
/// `hyper` and returns it from the learner's side.
fn play_game(
    hyper: &WholeHyper,
    models: &Models,
    iteration: usize,
    game: usize,
) -> io::Result<WholePlayed> {
    play_game_as(hyper, models, iteration, game, false)
}

/// [`play_game`]; a `warm` game is a Null warm-up game: a Null-risk deal,
/// the opponents pass, the declaration is planned (see
/// [`WholeHyper::null_warm_games`]).
fn play_game_as(
    hyper: &WholeHyper,
    models: &Models,
    iteration: usize,
    game: usize,
    warm: bool,
) -> io::Result<WholePlayed> {
    let key = |k: u64| mix(mix(mix(hyper.seed ^ k, iteration as u64), game as u64), 0);
    let learner = learner_seats(game);
    let mut free_bid = false;
    let unit = |k: u64| (key(k) >> 11) as f64 / (1u64 << 53) as f64;
    let (deal_seed, sparse) = if warm
        || (hyper.null_deal_share > 0.0 && unit(NULL_DEAL_KEY) <= f64::from(hyper.null_deal_share))
    {
        let (seed, found) = sparse_deal(key(DEAL_KEY), learner, Sparse::NullRisk);
        free_bid = found && (warm || hyper.null_free_bid);
        (seed, found)
    } else if hyper.sparse_share > 0.0
        && (key(SPARSE_KEY) >> 11) as f64 / (1u64 << 53) as f64 <= f64::from(hyper.sparse_share)
    {
        let kind = Sparse::ALL[(key(SPARSE_KEY) % Sparse::ALL.len() as u64) as usize];
        sparse_deal(key(DEAL_KEY), learner, kind)
    } else {
        (key(DEAL_KEY), false)
    };
    play_table(
        models,
        Table {
            deal_seed,
            sparse,
            kind: draw(hyper, key(POOL_KEY)),
            learner,
            flip: (key(MIXED_KEY) & 1) as usize,
            snapshot: (key(POOL_KEY) >> 32) as usize,
            opponent_key: key(OPPONENT_KEY),
            sample_key: key(SAMPLE_KEY),
            anchored: hyper.anchor_at(iteration) > 0.0,
            referenced: hyper.reference_weight > 0.0,
            null_anchors: [
                hyper.null_bid_anchor,
                hyper.null_anchor,
                hyper.null_card_anchor,
            ],
            free_bid,
            plan: free_bid && (warm || hyper.null_plan),
            null_filter: hyper.null_filter,
        },
    )
}

/// Game `game` of the gauntlet: Strong on both other seats, the same deals
/// and streams at every gauntlet whatever the iteration. A run with
/// [`WholeHyper::null_filter`] plays its gauntlets with the filter too.
fn play_gauntlet_game(hyper: &WholeHyper, models: &Models, game: usize) -> io::Result<WholePlayed> {
    let key = |k: u64| mix(mix(hyper.seed ^ GAUNTLET_KEY ^ k, game as u64), 0);
    play_table(
        models,
        Table {
            deal_seed: key(DEAL_KEY),
            sparse: false,
            kind: PoolKind::Strong,
            learner: learner_seats(game),
            flip: (key(MIXED_KEY) & 1) as usize,
            snapshot: 0,
            opponent_key: key(OPPONENT_KEY),
            sample_key: key(SAMPLE_KEY),
            anchored: false,
            referenced: false,
            null_anchors: [0.0; 3],
            free_bid: false,
            plan: false,
            null_filter: hyper.null_filter,
        },
    )
}

fn play_table(models: &Models, t: Table) -> io::Result<WholePlayed> {
    let Table {
        deal_seed,
        sparse,
        kind,
        learner,
        flip,
        snapshot,
        opponent_key,
        sample_key,
        anchored,
        referenced,
        null_anchors,
        free_bid,
        plan,
        null_filter,
    } = t;
    let opponents = seat_kinds([kind, kind], learner, flip);
    let seed_of = |seat: Seat| mix(opponent_key, seat.index() as u64);
    let players: Vec<Option<Box<dyn Player + Send + Sync>>> = Seat::ALL
        .into_iter()
        .map(|s| opponents[s.index()].map(|kind| pool_player(kind, models, snapshot, seed_of(s))))
        .collect();
    let mut rngs = Seat::ALL.map(|s| SplitMix(mix(sample_key, s.index() as u64)));
    let mut game = Game::new(deal_seed, RULES);
    let mut steps: Vec<WholeStep> = Vec::new();
    let mut actions = Vec::new();
    let mut ansage_risks = [None; 3];
    while let Some(seat) = game.current_seat() {
        let mut view = game.view(seat);
        if view.phase == Phase::Ansage {
            ansage_risks[seat.index()] = Some(skat_analysis::hand::null_risks(view.hand));
        }
        if null_filter && players[seat.index()].is_none() {
            restrict_null(&mut view);
        }
        let action = match &players[seat.index()] {
            None => {
                let u = rngs[seat.index()].unit();
                let forced = (plan && view.phase == Phase::Ansage)
                    .then(|| null_choice(&view).map(|i| view.legal_actions[i]))
                    .flatten();
                let step = whole_step_forced(
                    &view,
                    &models.learner,
                    referenced.then_some(&*models.reference),
                    anchored,
                    u,
                    forced,
                )?;
                let mut step = step;
                step.null_weight = null_teacher_weight(
                    &view,
                    step.kind,
                    null_anchors,
                    mix(opponent_key, 99),
                    &mut step.anchor,
                );
                let action = step.action;
                steps.push(step);
                action
            }
            Some(_) if free_bid && view.phase == Phase::Reizen => Action::Pass,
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
        declarer_null_risks: declarer.and_then(|d| ansage_risks[d.index()]),
        sparse,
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
    play_many(hyper.games, limits, |g| {
        play_game(hyper, models, iteration, g)
    })
}

/// The gauntlet of the learner in `models` against Strong.
fn gauntlet(hyper: &WholeHyper, models: &Models, limits: &RlLimits) -> io::Result<Gauntlet> {
    let games = play_many(hyper.gauntlet_games, limits, |g| {
        play_gauntlet_game(hyper, models, g)
    })?;
    let mut out = Gauntlet {
        games: games.len(),
        ..Gauntlet::default()
    };
    let (mut opponent_seats, mut opponent_points) = (0usize, 0i64);
    for g in &games {
        out.thrown_in += usize::from(g.thrown_in);
        for seat in 0..3 {
            if g.learner[seat] {
                out.seat_games += 1;
                out.points += i64::from(g.points[seat]);
                if g.declarer.is_some_and(|d| d.index() == seat) {
                    count_contract(&mut out.contracts, g);
                }
            } else {
                opponent_seats += 1;
                opponent_points += i64::from(g.points[seat]);
            }
        }
    }
    out.mean_points = out.points as f64 / out.seat_games.max(1) as f64;
    out.opponent_mean_points = opponent_points as f64 / opponent_seats.max(1) as f64;
    Ok(out)
}

/// The Strong gauntlet of the model file `model` on `games` deals (the
/// deals of run seed `seed`, as in a run's own gauntlets: the first games
/// are the same whatever `games`). Inspection of finished models, e.g. a
/// larger gauntlet than a run logs. `null_filter` plays it with the Null
/// filter of [`WholeHyper::null_filter`].
///
/// # Errors
///
/// If the model is unusable or a game cannot be played.
pub fn gauntlet_model(
    model: &[u8],
    games: usize,
    seed: u64,
    null_filter: bool,
    limits: &RlLimits,
) -> io::Result<Gauntlet> {
    let hyper = WholeHyper {
        seed,
        null_filter,
        gauntlet_games: games,
        ..WholeHyper::default()
    };
    let learner = load_model(model)?;
    let models = Models {
        learner: learner.clone(),
        reference: learner,
        snapshots: Vec::new(),
    };
    gauntlet(&hyper, &models, limits)
}

fn count_contract(contracts: &mut ContractMix, g: &WholePlayed) {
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
        if c.game == GameType::Null {
            contracts.null_won += usize::from(g.declarer_won);
            if g.declarer_null_risks.is_some_and(|r| r <= 1) {
                contracts.null_safe += 1;
                contracts.null_safe_won += usize::from(g.declarer_won);
            }
        }
    }
}

/// Plays games `0..games` with `play` on the worker threads and returns them
/// in game order.
fn play_many(
    games: usize,
    limits: &RlLimits,
    play: impl Fn(usize) -> io::Result<WholePlayed> + Sync,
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
                            if g >= games {
                                break done;
                            }
                            done.push((g, play(g)));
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

/// [`play_one`] for a Null warm-up game (see [`WholeHyper::null_warm_games`]).
///
/// # Errors
///
/// If a model is unusable or the game cannot be played.
pub fn play_warm(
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
    play_game_as(hyper, &models, iteration, game, true)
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
    floor: f64,
    floor_batches: usize,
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
    null_row: Tensor<2>,
    entropy_weight: Tensor<2>,
    /// 1 for Hand/pick-up and declaration rows, else 0.
    floor_row: Tensor<2>,
    log_prob: Tensor<2>,
    advantage: Tensor<2>,
    reward: Tensor<2>,
    won: Tensor<2>,
    anchor_rows: usize,
    reference_rows: usize,
    floor_rows: usize,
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
    let mut null_row = vec![0.0f32; n];
    let mut entropy_weight = Vec::with_capacity(n);
    let mut floor_row = vec![0.0f32; n];
    for (b, s) in steps.iter().enumerate() {
        features.extend_from_slice(&s.features);
        for &a in &s.legal {
            mask[b * ACTIONS + a as usize] = 0.0;
        }
        taken[b * ACTIONS + s.legal[s.taken] as usize] = 1.0;
        let protect = hyper.null_card_protect && null_card_row(s);
        if !s.reference.is_empty() && !protect {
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
            if s.null_weight > 0.0 {
                null_row[b] = s.null_weight;
            } else {
                anchor_row[b] = 1.0;
            }
            anchor[b * ACTIONS + s.legal[position] as usize] = 1.0;
        }
        floor_row[b] = f32::from(u8::from(s.kind == KIND_SKAT || s.kind == KIND_ANSAGE));
        entropy_weight.push(if protect {
            0.0
        } else if s.kind < KIND_CARD {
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
        floor_rows: floor_row.iter().filter(|&&x| x > 0.0).count(),
        floor_row: column(floor_row),
        anchor_rows: anchor_row.iter().filter(|&&x| x > 0.0).count(),
        reference_rows: reference_row.iter().filter(|&&x| x > 0.0).count(),
        reference_row: column(reference_row),
        anchor: tensor(anchor, [n, ACTIONS], device),
        anchor_row: column(anchor_row),
        null_row: column(null_row),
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
) -> (Tensor<1>, [f64; 5], [usize; 3]) {
    let counts = [b.anchor_rows, b.reference_rows, b.floor_rows];
    let o = net.forward_all(b.features);
    let log_p = log_softmax(o.policy + b.mask, 1);
    let taken_log_p = (log_p.clone() * b.taken.clone()).sum_dim(1);
    let ratio = (taken_log_p - b.log_prob).exp();
    let unclipped = ratio.clone() * b.advantage.clone();
    let clipped = ratio.clone().clamp(1.0 - hyper.clip, 1.0 + hyper.clip) * b.advantage;
    let surrogate = unclipped.min_pair(clipped).mean().neg();
    let entropy = (log_p.clone().exp() * log_p.clone()).sum_dim(1).neg();
    let floor = ((entropy.clone().neg() + hyper.declaration_entropy_floor).clamp_min(0.0)
        * b.floor_row)
        .sum()
        / b.floor_rows.max(1) as f32;
    let entropy_bonus = (entropy * b.entropy_weight).mean();
    let row_ce = (b.anchor * log_p.clone()).sum_dim(1).neg();
    let null_ce = row_ce.clone() * b.null_row;
    let anchor_ce = row_ce * b.anchor_row;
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
        scalar(floor.clone()),
    ];
    let total = surrogate
        + value * hyper.value_weight
        + score * hyper.score_weight
        + win * hyper.win_weight
        - entropy_bonus
        + floor * hyper.declaration_floor_weight
        + anchor_ce.mean() * anchor_weight
        + null_ce.mean()
        + (cross * b.reference_row).mean() * hyper.reference_weight;
    (total, stats, counts)
}

/// Contract group of a Hand/pick-up or declaration decision for the
/// per-contract advantage normalisation: 0 pick up, 1 Hand, 2 Null, 3
/// Ouvert, 4 any other game; `None` for the other decisions.
fn contract_group(s: &WholeStep) -> Option<usize> {
    match (s.kind, s.action) {
        (KIND_SKAT, Action::Hand) => Some(1),
        (KIND_SKAT, _) => Some(0),
        (KIND_ANSAGE, Action::Announce(a)) if a.ouvert => Some(3),
        (KIND_ANSAGE, Action::Announce(a)) if a.game == GameType::Null => Some(2),
        (KIND_ANSAGE, _) => Some(4),
        _ => None,
    }
}

/// Groups smaller than this use the statistics of the whole iteration.
const MIN_GROUP: usize = 4;

/// Normalises `raw` advantages over the iteration; with `per_contract` the
/// Hand/pick-up and declaration decisions are normalised within their
/// contract group instead (small groups fall back to the whole iteration).
fn normalise(steps: &[WholeStep], raw: &[f32], per_contract: bool) -> Vec<f32> {
    fn moments(v: impl Iterator<Item = f32> + Clone) -> (usize, f32, f32) {
        let n = v.clone().count();
        let nf = n.max(1) as f32;
        let mean = v.clone().sum::<f32>() / nf;
        let std = (v.map(|a| (a - mean).powi(2)).sum::<f32>() / nf).sqrt();
        (n, mean, std)
    }
    let (_, mean, std) = moments(raw.iter().copied());
    let mut groups = [(0usize, 0.0f32, 0.0f32); 5];
    if per_contract {
        for (g, slot) in groups.iter_mut().enumerate() {
            *slot = moments(
                steps
                    .iter()
                    .zip(raw)
                    .filter(|(s, _)| contract_group(s) == Some(g))
                    .map(|(_, &a)| a),
            );
        }
    }
    steps
        .iter()
        .zip(raw)
        .map(|(s, &a)| {
            let (m, sd) = match contract_group(s).map(|g| groups[g]) {
                Some((n, m, sd)) if per_contract && n >= MIN_GROUP => (m, sd),
                _ => (mean, std),
            };
            (a - m) / (sd + 1e-6)
        })
        .collect()
}

/// One PPO update over `steps`. Advantages: reward minus the acting value,
/// normalised over the iteration.
fn update(
    mut net: PolicyValueNet,
    optim: &mut ModuleOptimizer,
    steps: &[WholeStep],
    warm: &[WholeStep],
    hyper: &WholeHyper,
    iteration: usize,
    device: &Device,
) -> (PolicyValueNet, UpdateStats) {
    let raw: Vec<f32> = steps
        .iter()
        .map(|s| (s.reward - s.value) / VALUE_SCALE)
        .collect();
    let mut advantages = normalise(steps, &raw, hyper.contract_norm);
    for (a, s) in advantages.iter_mut().zip(steps) {
        if s.planned || (hyper.null_card_protect && null_card_row(s)) {
            *a = 0.0;
        }
    }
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
            let (
                total,
                [policy, clipped, anchor_ce, kl, floor],
                [anchor_rows, kl_rows, floor_rows],
            ) = loss(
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
            stats.floor += floor;
            stats.floor_batches += usize::from(floor_rows > 0);
            stats.steps += 1;
            let grads = GradientsParams::from_grads(total.backward(), &net);
            net = optim.step(hyper.learning_rate, net, grads);
        }
    }
    let null_tower = net.has_null_tower();
    let null_rows: Vec<&WholeStep> = steps
        .iter()
        .chain(warm)
        .filter(|s| null_card_row(s))
        .collect();
    for epoch in 0..hyper.null_card_epochs {
        if null_rows.is_empty() {
            break;
        }
        let mut rng = SplitMix(mix(
            mix(hyper.seed ^ ORDER_KEY ^ NULL_DEAL_KEY, iteration as u64),
            epoch as u64,
        ));
        let mut order: Vec<usize> = (0..null_rows.len()).collect();
        for i in (1..order.len()).rev() {
            let j = (rng.next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        for chunk in order.chunks(hyper.batch.max(1)) {
            let rows: Vec<&WholeStep> = chunk.iter().map(|&i| null_rows[i]).collect();
            let b = batch(&rows, &vec![0.0; rows.len()], hyper, device);
            // With a Null tower only its weights get a gradient, so
            // these epochs cannot move the ordinary card play.
            let logits = if null_tower {
                net.null_logits(b.features)
            } else {
                net.forward_all(b.features).policy
            };
            let log_p = log_softmax(logits + b.mask, 1);
            let ce = (b.anchor * log_p).sum_dim(1).neg().mean();
            let grads = GradientsParams::from_grads(ce.backward(), &net);
            let scale = if hyper.null_card_lr_scale > 0.0 {
                hyper.null_card_lr_scale
            } else {
                1.0
            };
            net = optim.step(hyper.learning_rate * scale, net, grads);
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
        &[],
        hyper,
        iteration,
        device,
    );
    whole_model_file(net.valid(), &header)
}

/// The model file `model` with a copy of the network `expert` as its Null
/// tower ([`PolicyValueNet::set_null_tower`]): from then on `model` plays the
/// cards of Null and Null Ouvert games with `expert`'s weights and everything
/// else as before.
///
/// # Errors
///
/// If either file is unusable, their encoder versions or layer counts
/// differ, `expert` has a tower of its own or the result would reach
/// [`MAX_MODEL_BYTES`].
pub fn graft_null(model: &[u8], expert: &[u8]) -> io::Result<Vec<u8>> {
    let header = read_header(model).map_err(|e| io::Error::other(format!("{e:?}")))?;
    let other = read_header(expert).map_err(|e| io::Error::other(format!("{e:?}")))?;
    if header.encoder_version != other.encoder_version
        || header.shape.layers != other.shape.layers
        || other.shape.null_width != 0
    {
        return Err(io::Error::other(
            "the Null expert needs the model's encoder and layer count and no tower of its own",
        ));
    }
    let device = Device::flex();
    let mut net = load_net(model, &device)?;
    net.set_null_tower(&load_net(expert, &device)?);
    let header = ModelHeader {
        shape: header.shape.with_null(other.shape.hidden),
        ..header
    };
    // The phases stay as they are: a card-play model must not start to bid
    // with its untrained heads.
    let bytes = write_model(&header, net).map_err(|e| io::Error::other(format!("{e:?}")))?;
    check_size(bytes.len())?;
    Ok(bytes)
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
                    count_contract(&mut contracts, g);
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
        sparse_games: games.iter().filter(|g| g.sparse).count(),
        gauntlet: None,
        kontra_decisions,
        kontra_said,
        null_planned: steps.iter().filter(|s| s.planned).count(),
        null_teacher_rows: steps
            .iter()
            .filter(|s| s.kind == KIND_ANSAGE && s.null_weight > 0.0)
            .count(),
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
        floor_penalty: 0.0,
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
        let warm: Vec<WholeStep> = if hyper.null_warm_games > 0 {
            play_many(hyper.null_warm_games, &limits, |g| {
                play_game_as(hyper, &models, iteration, hyper.games + g, true)
            })?
            .into_iter()
            .flat_map(|g| g.steps)
            .filter(|s| s.kind == KIND_CARD && s.null_weight > 0.0)
            .collect()
        } else {
            Vec::new()
        };
        let (next, stats) = update(net, &mut optim, &steps, &warm, hyper, iteration, device);
        net = next;
        let per = stats.steps.max(1) as f64;
        log.policy_loss = stats.policy / per;
        log.clipped = stats.clipped / per;
        log.anchor_ce = stats.anchor_ce / stats.anchor_rows.max(1) as f64;
        log.reference_kl = stats.kl / stats.kl_rows.max(1) as f64;
        log.floor_penalty = stats.floor / stats.floor_batches.max(1) as f64;
        log.play_seconds = play_seconds;
        log.update_seconds = updated_at.elapsed().as_secs_f64();
        if hyper.gauntlet_every > 0
            && hyper.gauntlet_games > 0
            && (iteration + 1).is_multiple_of(hyper.gauntlet_every)
        {
            let frozen = Models {
                learner: load_model(&whole_model_file(net.valid(), &header)?)?,
                reference: reference.clone(),
                snapshots: Vec::new(),
            };
            log.gauntlet = Some(gauntlet(hyper, &frozen, &limits)?);
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use skat_core::Announcement;

    fn step(kind: usize, action: Action) -> WholeStep {
        WholeStep {
            seat: Seat::ALL[0],
            kind,
            action,
            features: Vec::new(),
            legal: Vec::new(),
            taken: 0,
            log_prob: 0.0,
            entropy: 0.0,
            value: 0.0,
            reference: Vec::new(),
            anchor: None,
            planned: false,
            null_weight: 0.0,
            reward: 0.0,
            won: false,
        }
    }

    #[test]
    fn contract_groups_are_normalised_apart_and_small_groups_fall_back() {
        let null = Action::Announce(Announcement::plain(GameType::Null));
        let grand = Action::Announce(Announcement::plain(GameType::Grand));
        let mut steps = Vec::new();
        let mut raw = Vec::new();
        // Many Grand declarations with high advantages, four Null ones low.
        for i in 0..8 {
            steps.push(step(KIND_ANSAGE, grand));
            raw.push(2.0 + i as f32 * 0.1);
        }
        for i in 0..4 {
            steps.push(step(KIND_ANSAGE, null));
            raw.push(-3.0 + i as f32 * 0.1);
        }
        steps.push(step(KIND_CARD, Action::Pass));
        raw.push(0.5);
        let global = normalise(&steps, &raw, false);
        let grouped = normalise(&steps, &raw, true);
        // Globally every Null decision looks bad; per group it is judged
        // against the other Null decisions.
        assert!(global[8..12].iter().all(|&a| a < -0.5));
        let mean_null = grouped[8..12].iter().sum::<f32>() / 4.0;
        assert!(mean_null.abs() < 1e-4, "{mean_null}");
        assert!(grouped[8] < 0.0 && grouped[11] > 0.0);
        // Rows outside the two kinds keep the iteration's statistics.
        assert_eq!(global[12], grouped[12]);
        // A group of fewer than MIN_GROUP rows uses the iteration's.
        let few = normalise(&steps[7..11], &raw[7..11], true);
        let all = normalise(&steps[7..11], &raw[7..11], false);
        assert_eq!(few, all);
    }

    #[test]
    fn protected_null_card_rows_get_no_ppo_entropy_or_kl_terms() {
        let mut null_row = step(KIND_CARD, Action::Pass);
        null_row.features = vec![0.5; 4];
        null_row.legal = vec![0, 1];
        null_row.anchor = Some(1);
        null_row.null_weight = 3.0;
        null_row.reference = vec![0.5, 0.5];
        let mut plain = null_row.clone();
        plain.null_weight = 0.0;
        plain.anchor = None;
        assert!(null_card_row(&null_row) && !null_card_row(&plain));
        let device = Device::default();
        let mut hyper = WholeHyper {
            entropy_weight: 0.5,
            ..WholeHyper::default()
        };
        let rows = [&null_row, &plain];
        let open = batch(&rows, &[1.0, 1.0], &hyper, &device);
        let ev = |t: Tensor<2>| t.into_data().try_to_vec::<f32>().expect("f32");
        assert_eq!(ev(open.entropy_weight.clone()), vec![0.5, 0.5]);
        assert_eq!(ev(open.reference_row.clone()), vec![1.0, 1.0]);
        hyper.null_card_protect = true;
        let closed = batch(&rows, &[1.0, 1.0], &hyper, &device);
        assert_eq!(ev(closed.entropy_weight), vec![0.0, 0.5]);
        assert_eq!(ev(closed.reference_row), vec![0.0, 1.0]);
        // The anchor row itself stays: the Null weight still trains it.
        assert_eq!(ev(closed.null_row), vec![3.0, 0.0]);
    }

    #[test]
    fn null_filter_drops_null_only_on_risky_hands() {
        let (mut risky, mut safe) = (0, 0);
        for seed in 0..200u64 {
            let mut game = Game::new(seed, RULES);
            let mut view = None;
            let mut bid = false;
            while let Some(seat) = game.current_seat() {
                let v = game.view(seat);
                if v.phase == Phase::Ansage {
                    view = Some(v);
                    break;
                }
                let legal = v.legal_actions.clone();
                // The first bid stands at 18 (Null is legal); all others pass.
                let a = if v.phase == Phase::Reizen && !bid {
                    let bid_action = legal.iter().copied().find(|a| *a != Action::Pass);
                    bid = bid_action.is_some();
                    bid_action
                } else if v.phase == Phase::Reizen {
                    legal.iter().copied().find(|a| *a == Action::Pass)
                } else {
                    None
                };
                game.apply(a.unwrap_or(legal[0])).expect("legal");
            }
            let Some(mut v) = view else { continue };
            let before = v.legal_actions.clone();
            if !before
                .iter()
                .any(|a| matches!(a, Action::Announce(x) if x.game == GameType::Null))
            {
                continue;
            }
            let is_risky = skat_analysis::hand::null_risks(v.hand) > 1;
            restrict_null(&mut v);
            let has_null = v
                .legal_actions
                .iter()
                .any(|a| matches!(a, Action::Announce(x) if x.game == GameType::Null));
            assert_eq!(has_null, !is_risky);
            let others = |l: &[Action]| {
                l.iter()
                    .filter(|a| !matches!(a, Action::Announce(x) if x.game == GameType::Null))
                    .count()
            };
            assert!(others(&before) > 0 && others(&v.legal_actions) == others(&before));
            if is_risky {
                risky += 1;
            } else {
                safe += 1;
            }
        }
        assert!(risky > 0 && safe > 0, "{risky} risky, {safe} safe");
    }

    #[test]
    fn null_wins_are_split_by_the_risk_of_the_declarers_hand() {
        let mut mix = ContractMix::default();
        let game = |risks: usize, won: bool| WholePlayed {
            deal_seed: 0,
            actions: Vec::new(),
            table: [PoolKind::Strong; 2],
            opponents: [None; 3],
            declarer: Some(Seat::ALL[0]),
            learner: [true, false, false],
            points: [0; 3],
            thrown_in: false,
            contract: Some(Contract {
                game: GameType::Null,
                hand: false,
                schneider: false,
                schwarz: false,
                ouvert: false,
            }),
            kontra: KontraLevel::default(),
            declarer_won: won,
            declarer_null_risks: Some(risks),
            sparse: false,
            steps: Vec::new(),
        };
        for (risks, won) in [(0, true), (1, false), (2, false), (3, true), (2, false)] {
            count_contract(&mut mix, &game(risks, won));
        }
        assert_eq!((mix.null, mix.null_won), (5, 2));
        assert_eq!((mix.null_safe, mix.null_safe_won), (2, 1));
    }

    #[test]
    fn hand_kinds_match_the_hand_but_not_the_other_way() {
        use skat_core::Card;
        let low = CardSet::from_bits(
            [0u8, 1, 2, 3, 8, 9, 10, 16, 17, 24]
                .iter()
                .fold(0, |b, &i| b | 1 << i),
        );
        assert!(Sparse::Null.suits(low) && Sparse::Ouvert.suits(low));
        assert!(!Sparse::Hand.suits(low));
        let strong: CardSet = [
            Card::bube(Suit::Kreuz),
            Card::bube(Suit::Pik),
            Card::bube(Suit::Herz),
            Card::new(Suit::Kreuz, Rank::Ass),
            Card::new(Suit::Pik, Rank::Ass),
        ]
        .into_iter()
        .collect();
        assert!(Sparse::Hand.suits(strong) && !Sparse::Null.suits(strong));
    }
}
