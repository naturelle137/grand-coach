// SPDX-License-Identifier: EUPL-1.2

//! Whole-game self-play (#723): the learner decides every phase from its own
//! view with legal masks, rewards are final points, runs are reproducible,
//! independent of the worker count, resumable, refuse another recipe, export
//! an arena engine below the size limit and log the contract mix.

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::time::Duration;

use burn::tensor::Device;
use nn_train::rl::{PoolKind, RlLimits, RlStop, parse_pool};
use nn_train::selfplay::RULES;
use nn_train::whole::{
    KINDS, MAX_MODEL_BYTES, WholeHyper, WholeLog, decision_kind, play_one, recipe, run,
    update_model,
};
use skat_ai::arena::play_with;
use skat_ai::{Level, NeuralOpponent, Opponent, Player, Profile};
use skat_core::Game;
use skat_nn::{NeuralModel, Phases, fixture_model, sha256};

fn learner() -> Vec<u8> {
    fixture_model(1, Phases::ALL)
}

fn reference() -> Vec<u8> {
    fixture_model(2, Phases::SPIEL)
}

fn hyper() -> WholeHyper {
    WholeHyper {
        games: 6,
        batch: 32,
        passes: 2,
        learning_rate: 1e-2,
        snapshot_every: 1,
        pool_snapshots: 2,
        pool: parse_pool("easy=1,ref=1,snap=1").expect("pool"),
        seed: 723,
        ..WholeHyper::default()
    }
}

fn limits(iterations: usize, workers: usize) -> RlLimits {
    RlLimits {
        wall_time: Duration::from_secs(3600),
        iterations,
        cpus: NonZeroUsize::new(workers).expect("> 0"),
        workers: NonZeroUsize::new(workers).expect("> 0"),
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("whole-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn untimed(logs: &[WholeLog]) -> Vec<WholeLog> {
    logs.iter()
        .map(|l| WholeLog {
            play_seconds: 0.0,
            update_seconds: 0.0,
            ..l.clone()
        })
        .collect()
}

#[test]
fn every_phase_is_decided_legally_with_the_final_points_as_reward() {
    let mut seen = [0usize; 6];
    for g in 0..24 {
        let played = play_one(&hyper(), &learner(), &reference(), 0, g).expect("game");
        let mut game = Game::new(played.deal_seed, RULES);
        let mut steps = played.steps.iter();
        for &action in &played.actions {
            let seat = game.current_seat().expect("seat");
            let view = game.view(seat);
            assert!(view.legal_actions.contains(&action), "legal {action:?}");
            if played.learner[seat.index()] {
                let step = steps.next().expect("a step per learner decision");
                assert_eq!((step.seat, step.action), (seat, action));
                assert_eq!(step.kind, decision_kind(&view));
                assert_eq!(view.legal_actions[step.taken], action);
                seen[step.kind] += 1;
            }
            game.apply(action).expect("legal");
        }
        assert!(steps.next().is_none());
        for s in &played.steps {
            assert_eq!(s.reward, played.points[s.seat.index()] as f32);
        }
        assert_eq!(played.thrown_in, played.contract.is_none());
    }
    for (k, n) in seen.iter().enumerate() {
        assert!(*n > 0, "no {} decision in 24 games", KINDS[k]);
    }
}

#[test]
fn games_are_reproducible_from_seeds() {
    let a = play_one(&hyper(), &learner(), &reference(), 2, 3).expect("game");
    assert_eq!(
        a,
        play_one(&hyper(), &learner(), &reference(), 2, 3).expect("game")
    );
}

#[test]
fn the_anchor_marks_the_rules_choice_in_pre_play_only() {
    let played = play_one(&hyper(), &learner(), &reference(), 0, 0).expect("game");
    assert!(
        played
            .steps
            .iter()
            .any(|s| s.kind < 4 && s.anchor.is_some())
    );
    assert!(
        played
            .steps
            .iter()
            .all(|s| s.kind >= 4 || s.anchor.is_some())
    );
    assert!(
        played
            .steps
            .iter()
            .all(|s| s.kind < 4 || s.anchor.is_none())
    );
    assert!(
        played
            .steps
            .iter()
            .all(|s| (s.kind == 4) == !s.reference.is_empty())
    );
    let h = WholeHyper {
        anchor_weight: 0.0,
        ..hyper()
    };
    let off = play_one(&h, &learner(), &reference(), 0, 0).expect("game");
    assert!(off.steps.iter().all(|s| s.anchor.is_none()));
    let d = WholeHyper {
        anchor_weight: 1.0,
        anchor_decay: 4,
        ..hyper()
    };
    assert_eq!(d.anchor_at(0), 1.0);
    assert_eq!(d.anchor_at(2), 0.5);
    assert_eq!(d.anchor_at(9), 0.0);
}

#[test]
fn a_run_resumes_identically_and_is_independent_of_workers() {
    let r = recipe(&reference(), hyper()).expect("recipe");
    let device = Device::flex().autodiff();
    let full = scratch("full");
    let a = run(&full, &r, &reference(), &device, limits(3, 1), |_| true).expect("run");
    assert_eq!(a.stop, RlStop::Iterations);
    let split = scratch("split");
    run(&split, &r, &reference(), &device, limits(1, 2), |_| true).expect("first");
    let b = run(&split, &r, &reference(), &device, limits(3, 2), |_| true).expect("resume");
    assert_eq!(untimed(&a.state.logs), untimed(&b.state.logs));
    assert_eq!(a.model, b.model);
    assert_eq!(std::fs::read(full.join("model.gcnn")).unwrap(), a.model);
    // Another recipe is refused.
    let other = recipe(&reference(), WholeHyper { seed: 1, ..hyper() }).expect("recipe");
    assert!(
        run(&split, &other, &reference(), &device, limits(4, 1), |_| {
            true
        })
        .is_err()
    );
}

#[test]
fn logs_carry_the_requested_statistics_and_the_checkpoint_is_an_arena_engine() {
    let out = scratch("log");
    let r = recipe(&reference(), hyper()).expect("recipe");
    let result = run(
        &out,
        &r,
        &reference(),
        &Device::flex().autodiff(),
        limits(2, 2),
        |_| true,
    )
    .expect("run");
    let log = &result.state.logs[1];
    assert_eq!(log.kinds.len(), KINDS.len());
    assert!(log.bid_decisions > 0 && log.passes <= log.bid_decisions);
    assert!(
        log.contracts.null + log.contracts.farbe + log.contracts.grand == log.contracts.declared
    );
    assert!(
        log.kinds
            .iter()
            .filter(|k| k.decisions > 0)
            .all(|k| k.entropy.is_finite())
    );
    assert!(log.mean_points.is_finite());
    assert!(!log.pool.is_empty() && log.pool.iter().any(|(k, _)| *k != PoolKind::Strong));
    assert!(result.model.len() < MAX_MODEL_BYTES);
    // The exported file covers every phase and plays complete seeded games.
    let bytes = std::fs::read(out.join("model.gcnn")).expect("model");
    let model = NeuralModel::load(&bytes, &sha256(&bytes)).expect("loads");
    assert_eq!(model.header().phases, Phases::ALL);
    let model = std::sync::Arc::new(model);
    let engine = |seed| {
        NeuralOpponent::new(
            Ok(model.clone()),
            Opponent {
                profile: Profile {
                    search_kontra: true,
                    ..Level::Easy.profile()
                },
                seed,
            },
        )
    };
    let seats = [engine(1), engine(2), engine(3)];
    for deal in 0..6 {
        let players: [&dyn Player; 3] = [&seats[0], &seats[1], &seats[2]];
        let game = play_with(deal, RULES, players);
        assert!(game.current_seat().is_none());
    }
}

#[test]
fn an_update_changes_the_model_and_keeps_the_size_limit() {
    let played = play_one(&hyper(), &reference(), &reference(), 0, 0).expect("game");
    let next = update_model(
        &reference(),
        &played.steps,
        &hyper(),
        0,
        &Device::flex().autodiff(),
    )
    .expect("update");
    assert_ne!(next, reference());
    assert!(next.len() < MAX_MODEL_BYTES);
    let model = NeuralModel::load(&next, &sha256(&next)).expect("loads");
    assert_eq!(model.header().phases, Phases::ALL);
}
