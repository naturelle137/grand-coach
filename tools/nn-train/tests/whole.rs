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
    KINDS, MAX_MODEL_BYTES, SPARSE_TRIES, Sparse, WholeHyper, WholeLog, decision_kind,
    gauntlet_model, graft_null, play_one, play_warm, recipe, run, sparse_deal, update_model,
};
use skat_ai::arena::play_with;
use skat_ai::{Level, NeuralOpponent, Opponent, Player, Profile};
use skat_core::{Action, Game, GameType, Phase, Seat};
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
                    ..Level::Easy.profile().without_plan()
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

fn curriculum() -> WholeHyper {
    WholeHyper {
        sparse_share: 1.0,
        contract_norm: true,
        declaration_entropy_floor: 0.5,
        declaration_floor_weight: 1.0,
        gauntlet_every: 2,
        gauntlet_games: 6,
        ..hyper()
    }
}

#[test]
fn the_sparse_filter_deals_a_suiting_hand_to_a_learner_seat_and_is_off_by_default() {
    for kind in Sparse::ALL {
        let mut found = 0;
        for seed in 0..8u64 {
            for learner in [[true, false, false], [false, true, true]] {
                let (deal, ok) = sparse_deal(seed, learner, kind);
                assert_eq!(
                    sparse_deal(seed, learner, kind),
                    (deal, ok),
                    "deterministic"
                );
                if ok {
                    found += 1;
                    let game = Game::new(deal, RULES);
                    assert!(
                        Seat::ALL
                            .into_iter()
                            .any(|s| learner[s.index()] && kind.suits(game.view(s).hand)),
                        "{kind:?} seed {seed}"
                    );
                } else {
                    assert_eq!(deal, seed, "falls back to the plain deal");
                }
            }
        }
        assert!(
            found > 0,
            "{kind:?} never found within {SPARSE_TRIES} tries"
        );
    }
    // A random hand is rarely a Null hand: the filter really selects.
    let plain = (0..200u64)
        .filter(|&s| {
            let g = Game::new(s, RULES);
            Seat::ALL
                .into_iter()
                .any(|x| Sparse::Null.suits(g.view(x).hand))
        })
        .count();
    assert!(plain < 100, "{plain} of 200 plain deals are Null hands");
    // Off by default: no game is a curriculum game and the plain deals stay.
    assert_eq!(WholeHyper::default().sparse_share, 0.0);
    for g in 0..6 {
        let off = play_one(&hyper(), &learner(), &reference(), 0, g).expect("game");
        assert!(!off.sparse);
        let on = play_one(&curriculum(), &learner(), &reference(), 0, g).expect("game");
        assert!(on.sparse || on.deal_seed == off.deal_seed);
    }
    let any = (0..12)
        .filter(|&g| {
            play_one(&curriculum(), &learner(), &reference(), 0, g)
                .expect("game")
                .sparse
        })
        .count();
    assert!(any > 0);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_gauntlet_is_logged_every_k_iterations_on_the_same_deals_and_not_in_the_loss() {
    let r = recipe(&reference(), curriculum()).expect("recipe");
    let device = Device::flex().autodiff();
    let out = scratch("gauntlet");
    let run4 = run(&out, &r, &reference(), &device, limits(4, 2), |_| true).expect("run");
    for (i, log) in run4.state.logs.iter().enumerate() {
        assert_eq!(
            log.gauntlet.is_some(),
            (i + 1) % 2 == 0,
            "iteration {}",
            i + 1
        );
        assert!(log.sparse_games > 0);
        assert!(log.floor_penalty.is_finite());
    }
    let g = run4.state.logs[1].gauntlet.as_ref().expect("gauntlet");
    assert_eq!(g.games, 6);
    assert_eq!(g.seat_games, 9, "three seatings alone, three as a pair");
    assert!((g.mean_points - g.points as f64 / 9.0).abs() < 1e-9);
    assert!(g.opponent_mean_points.is_finite());
    assert!(g.contracts.declared <= g.games);
    // The log reaches whole.json's logs unchanged (serde round trip).
    let json = serde_json::to_string(&run4.state.logs).expect("json");
    let back: Vec<WholeLog> = serde_json::from_str(&json).expect("parse");
    assert_eq!(back, run4.state.logs);
    // Gauntlet and curriculum do not change an earlier iteration's training:
    // a gauntlet-free run with the same curriculum trains the same model.
    let quiet = WholeHyper {
        gauntlet_every: 0,
        gauntlet_games: 0,
        ..curriculum()
    };
    let q = recipe(&reference(), quiet).expect("recipe");
    let b = run(
        &scratch("gauntlet-off"),
        &q,
        &reference(),
        &device,
        limits(4, 1),
        |_| true,
    )
    .expect("run");
    assert_eq!(run4.model, b.model);
    assert!(b.state.logs.iter().all(|l| l.gauntlet.is_none()));
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_curriculum_run_resumes_identically() {
    let r = recipe(&reference(), curriculum()).expect("recipe");
    let device = Device::flex().autodiff();
    let a = run(
        &scratch("c-full"),
        &r,
        &reference(),
        &device,
        limits(4, 1),
        |_| true,
    )
    .expect("run");
    let split = scratch("c-split");
    run(&split, &r, &reference(), &device, limits(3, 2), |_| true).expect("first");
    let b = run(&split, &r, &reference(), &device, limits(4, 2), |_| true).expect("resume");
    assert_eq!(untimed(&a.state.logs), untimed(&b.state.logs));
    assert_eq!(a.model, b.model);
}

#[test]
fn old_recipes_without_the_curriculum_fields_still_parse_as_off() {
    let json = serde_json::to_value(hyper()).expect("json");
    let mut old = json.as_object().expect("object").clone();
    for k in [
        "sparse_share",
        "contract_norm",
        "declaration_entropy_floor",
        "declaration_floor_weight",
        "gauntlet_every",
        "gauntlet_games",
        "null_anchor",
        "null_card_anchor",
        "null_deal_share",
        "null_free_bid",
        "null_plan",
        "null_card_epochs",
        "null_warm_games",
        "null_card_lr_scale",
    ] {
        old.remove(k);
    }
    let parsed: WholeHyper = serde_json::from_value(old.into()).expect("old recipe");
    assert_eq!(parsed, hyper());
}

fn null_curriculum() -> WholeHyper {
    WholeHyper {
        null_deal_share: 1.0,
        null_free_bid: true,
        null_plan: true,
        null_anchor: 1.0,
        null_card_anchor: 1.0,
        ..hyper()
    }
}

#[test]
fn null_risk_deals_hold_a_hand_the_rules_of_thumb_play_null_with() {
    let (mut yes, mut no) = (0, 0);
    for seed in 0..300 {
        let hand = Game::new(seed, RULES).view(Seat::Vorhand).hand;
        let risks = skat_analysis::hand::null_risks(hand);
        assert_eq!(Sparse::NullRisk.suits(hand), risks <= 1, "seed {seed}");
        if risks <= 1 {
            yes += 1;
        } else {
            no += 1;
        }
    }
    assert!(yes > 0 && no > 0, "{yes} {no}");
}

#[test]
fn the_null_curriculum_frees_the_bid_plans_the_declaration_and_marks_the_teacher_rows() {
    let (mut planned, mut card_rows) = (0, 0);
    for g in 0..40 {
        let played = play_one(&null_curriculum(), &learner(), &reference(), 0, g).expect("game");
        let mut game = Game::new(played.deal_seed, RULES);
        for &action in &played.actions {
            let seat = game.current_seat().expect("seat");
            let view = game.view(seat);
            if view.phase == Phase::Reizen && !played.learner[seat.index()] && played.sparse {
                assert_eq!(action, Action::Pass, "opponents pass in a Null deal");
            }
            game.apply(action).expect("legal");
        }
        for s in &played.steps {
            if s.planned {
                planned += 1;
                assert_eq!(s.kind, 3, "only declarations are planned");
                assert!(matches!(s.action, Action::Announce(a)
                    if a.game == GameType::Null && !a.ouvert));
                assert_eq!(s.anchor, Some(s.taken));
                assert_eq!(s.null_weight, 1.0);
            }
            if s.kind == 4 && s.null_weight > 0.0 {
                card_rows += 1;
                assert!(s.anchor.is_some());
            }
        }
    }
    assert!(planned > 0 && card_rows > 0, "{planned} {card_rows}");
    // Off by default: no planned row, no Null weight, ordinary bidding.
    for g in 0..12 {
        let played = play_one(&hyper(), &learner(), &reference(), 0, g).expect("game");
        assert!(
            played
                .steps
                .iter()
                .all(|s| !s.planned && s.null_weight == 0.0)
        );
    }
}

/// A model that has only the surrogate to learn from.
fn surrogate_only() -> WholeHyper {
    WholeHyper {
        value_weight: 0.0,
        score_weight: 0.0,
        win_weight: 0.0,
        entropy_weight: 0.0,
        preplay_entropy_weight: 0.0,
        anchor_weight: 0.0,
        reference_weight: 0.0,
        ..hyper()
    }
}

#[test]
fn a_planned_row_gets_no_policy_gradient_but_a_sampled_one_does() {
    let played = (0..40)
        .map(|g| play_one(&null_curriculum(), &learner(), &reference(), 0, g).expect("game"))
        .find(|p| p.steps.iter().any(|s| s.planned))
        .expect("a planned declaration");
    let mut a = played
        .steps
        .iter()
        .find(|s| s.planned)
        .expect("row")
        .clone();
    let mut b = played.steps[0].clone();
    for s in [&mut a, &mut b] {
        s.null_weight = 0.0;
        s.anchor = None;
    }
    assert_ne!(a.features, b.features);
    a.reward = 30.0;
    b.reward = -30.0;
    let update = |planned: bool| {
        let rows: Vec<_> = [&a, &b]
            .into_iter()
            .map(|s| {
                let mut s = s.clone();
                s.planned = planned;
                s
            })
            .collect();
        update_model(
            &learner(),
            &rows,
            &surrogate_only(),
            0,
            &Device::flex().autodiff(),
        )
        .expect("update")
    };
    assert_eq!(
        update(true),
        learner(),
        "a planned row only trains by its anchor"
    );
    assert_ne!(
        update(false),
        learner(),
        "a sampled row trains by its advantage"
    );
}

#[test]
fn the_null_card_epochs_raise_the_probability_of_strongs_card_in_null_games() {
    let rows: Vec<_> = (0..40)
        .flat_map(|g| {
            play_warm(&null_curriculum(), &learner(), &reference(), 0, g)
                .expect("game")
                .steps
        })
        .filter(|s| s.kind == 4 && s.null_weight > 0.0)
        .collect();
    assert!(rows.len() > 5, "{} Null card rows", rows.len());
    let teacher_probability = |model: &[u8]| {
        let model = NeuralModel::load(model, &sha256(model)).expect("loads");
        rows.iter()
            .map(|s| {
                let logits = model.forward_all(s.features.clone()).logits;
                let legal: Vec<usize> = s.legal.iter().map(|&a| usize::from(a)).collect();
                let p = skat_nn::masked_softmax(&logits, &legal).expect("policy");
                f64::from(p[s.anchor.expect("teacher")])
            })
            .sum::<f64>()
            / rows.len() as f64
    };
    let before = teacher_probability(&learner());
    let teach = WholeHyper {
        null_card_epochs: 30,
        ..surrogate_only()
    };
    let after = teacher_probability(
        &update_model(&learner(), &rows, &teach, 0, &Device::flex().autodiff()).expect("update"),
    );
    assert!(after > before + 0.05, "{before} -> {after}");
    let without = update_model(
        &learner(),
        &rows,
        &WholeHyper {
            null_card_epochs: 0,
            ..teach
        },
        0,
        &Device::flex().autodiff(),
    )
    .expect("update");
    assert!(
        teacher_probability(&without) < after,
        "the epochs, not the surrogate, move the policy"
    );
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_finished_model_gets_the_same_strong_gauntlet_on_any_number_of_deals() {
    let m = reference();
    let l = limits(1, 2);
    let g = gauntlet_model(&m, 6, 753, false, &l).expect("gauntlet");
    assert_eq!(g.games, 6);
    assert_eq!(g.seat_games, 9, "three seatings alone, three as a pair");
    assert!((g.mean_points - g.points as f64 / 9.0).abs() < 1e-9);
    // Reproducible, and independent of the worker count.
    assert_eq!(
        g,
        gauntlet_model(&m, 6, 753, false, &limits(1, 1)).expect("again")
    );
    // More deals extend the same deals: the first six games are unchanged.
    let more = gauntlet_model(&m, 12, 753, false, &l).expect("more");
    assert_eq!(more.games, 12);
    assert_eq!(more.seat_games, 18);
    assert!(more.contracts.declared >= g.contracts.declared);
}

#[test]
fn null_card_epochs_train_only_the_grafted_null_tower() {
    let grafted = graft_null(&learner(), &fixture_model(3, Phases::ALL)).expect("graft");
    let rows: Vec<_> = (0..40)
        .flat_map(|g| {
            play_warm(&null_curriculum(), &grafted, &reference(), 0, g)
                .expect("game")
                .steps
        })
        .collect();
    let (null_rows, others): (Vec<_>, Vec<_>) = rows
        .iter()
        .cloned()
        .partition(|s| s.kind == 4 && s.null_weight > 0.0);
    assert!(null_rows.len() > 5 && !others.is_empty());
    let hyper = WholeHyper {
        passes: 0,
        null_card_epochs: 30,
        ..surrogate_only()
    };
    let trained =
        update_model(&grafted, &rows, &hyper, 0, &Device::flex().autodiff()).expect("update");

    let load = |m: &[u8]| NeuralModel::load(m, &sha256(m)).expect("loads");
    let (before, after) = (load(&grafted), load(&trained));
    // Bidding, discard, declaration, value: bit for bit the same.
    for s in &others {
        let [a, b] = [&before, &after].map(|m| m.forward_all(s.features.clone()));
        assert_eq!(a.logits, b.logits);
        assert_eq!(a.value, b.value);
    }
    let mut moved = 0;
    for s in &null_rows {
        let [a, b] = [&before, &after].map(|m| m.forward_all(s.features.clone()));
        assert_eq!(a.value, b.value, "the shared layers are untouched");
        moved += usize::from(a.logits != b.logits);
    }
    assert_eq!(moved, null_rows.len());
}

#[test]
fn a_null_expert_must_fit_the_model_it_is_grafted_into() {
    let grafted = graft_null(&learner(), &fixture_model(3, Phases::ALL)).expect("graft");
    assert!(grafted.len() < MAX_MODEL_BYTES);
    let card_only = graft_null(&reference(), &learner()).expect("graft");
    let header = skat_nn::read_header(&card_only).expect("header");
    assert_eq!(header.phases, Phases::SPIEL, "grafting adds no phases");
    assert!(
        graft_null(&learner(), &grafted).is_err(),
        "expert with a tower"
    );
    assert!(graft_null(&learner(), b"no model").is_err());
}

#[test]
fn the_null_bid_anchor_marks_only_low_bids_on_null_hands() {
    let hyper = WholeHyper {
        null_bid_anchor: 0.2,
        ..null_curriculum()
    };
    // A Null warm-up deal gives a learner seat a Null hand; without the
    // frozen bidding of the opponents the learner is asked to bid.
    let mut marked = 0;
    for g in 0..60 {
        let played = play_warm(&hyper, &learner(), &reference(), 0, g).expect("game");
        let plain = play_warm(&null_curriculum(), &learner(), &reference(), 0, g).expect("game");
        assert_eq!(played.actions, plain.actions, "the anchor only trains");
        for s in played
            .steps
            .iter()
            .filter(|s| s.kind == 0 && s.null_weight > 0.0)
        {
            assert_eq!(s.null_weight, 0.2);
            let taught = skat_nn::action_at(usize::from(s.legal[s.anchor.expect("teacher")]));
            assert!(
                matches!(taught, Some(Action::Hold) | Some(Action::Bid(0..=23))),
                "{taught:?}"
            );
            marked += 1;
        }
        assert!(
            plain
                .steps
                .iter()
                .all(|s| s.kind != 0 || s.null_weight == 0.0)
        );
    }
    assert!(marked > 10, "{marked}");
}
