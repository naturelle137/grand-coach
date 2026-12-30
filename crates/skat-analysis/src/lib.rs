// SPDX-License-Identifier: EUPL-1.2

//! Shared analysis for opponents and coach (architecture: "coach and AI do
//! not compute separately").
//!
//! - card counting: what one seat knows from its
//!   [`PlayerView`](skat_core::PlayerView) ([`Knowledge`]) and the trick in
//!   progress ([`TrickState`]),
//! - opponent model: hidden-card distributions under hard constraints
//!   ([`sampling`]) weighted by bidding evidence ([`evidence`]),
//! - option evaluation for every decision ([`analyze`]): Monte Carlo over
//!   those distributions, double-dummy card play ([`double_dummy`]) and a
//!   shared continuation policy ([`policy`]), within a deterministic
//!   [`Budget`],
//! - the exact counting aid and counting questions ([`counting`]),
//! - simple hand measures ([`hand`]) and the bidding-phase evaluation of the
//!   own ten cards ([`hand_plan`], #731),
//! - the evidence contract for coach lessons ([`lesson`]) and the exact
//!   card-play mechanisms they may cite ([`mechanism`]), and the exact
//!   pre-play hand structure and game values ([`preplay`]),
//! - the card and reason of a Null defender ([`null_defence`], #864),
//! - the card and reason of a Null declarer ([`null_declarer`], #865),
//! - an opt-in experimental two-stage card-play analysis and a paired
//!   comparison with the single-stage reference ([`two_stage`], #104).
//!
//! Semantics, budgets and measured latency: `docs/analysis.md`.

mod analysis;
pub mod augen_target;
pub mod baseline;
pub mod bid_value;
mod budget;
pub mod counting;
pub mod debrief;
pub mod declaration_plan;
pub mod declarer;
pub mod discard_advice;
pub mod double_dummy;
pub mod equal_order;
pub mod evidence;
pub mod following;
pub mod game_plan;
pub mod hand;
pub mod hand_plan;
pub mod hybrid;
mod knowledge;
pub mod lesson;
pub mod mechanism;
pub mod null_declarer;
pub mod null_defence;
pub mod null_exposure;
pub mod partner_takes;
pub mod partner_trumpf;
pub mod play;
mod playout;
pub mod policy;
pub mod preplay;
pub mod prompt;
pub mod public_reading;
pub mod reading;
pub mod sampling;
mod series_model_data;
pub mod series_odds;
pub mod standing;
mod trick;
pub mod trick_augen;
pub mod trick_news;
pub mod trick_safety;
pub mod trump_standing;
pub mod two_stage;

pub use analysis::{
    Analysis, Assumption, CardClass, Effort, Estimate, Inference, Observation, OptionValue, Status,
    analyze, analyze_bidding_evidence, analyze_experimental, analyze_experimental_opponent,
    analyze_forgetful, analyze_known, analyze_modelled, utility,
};
pub use budget::{Budget, Cancel, Interrupted, Meter, max_threads, with_max_threads};
pub use knowledge::{Knowledge, TrumpfSets};
pub use trick::TrickState;
pub use two_stage::{
    Agreement, Kernel, OptionStage, SkipReason, StageOutcome, StageReport, TwoStage,
    TwoStageAnalysis, agreement, analyze_two_stage, best_option,
};
