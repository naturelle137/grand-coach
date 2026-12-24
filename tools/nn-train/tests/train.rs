// SPDX-License-Identifier: EUPL-1.2

//! Training of the card-play network (#73) on the fixture dataset: only
//! card-play decisions become examples, targets follow the recipe, and a
//! run is reproducible from its recipe, also when it is interrupted and
//! resumed, and a plateau schedule lowers the learning rate from the best
//! weights before it stops the run.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use burn::tensor::Device;
use nn_train::selfplay::{DecisionKind, Split};
use nn_train::shards::read_shard;
use nn_train::train::{
    Hyper, PHASES, Plateau, Recipe, TRAIN_FORMAT, TrainLimits, TrainStop, Trained, load, train,
};
use skat_ai::{KontraRule, kontra_by_rules, kontra_rule};
use skat_core::Phase;
use skat_nn::{ENCODER_VERSION, NeuralModel, sha256};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/selfplay")
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nn-train-train-{name}"));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn hyper() -> Hyper {
    Hyper {
        hidden: 16,
        batch: 32,
        epochs: 6,
        learning_rate: 1e-2,
        ..Hyper::default()
    }
}

fn recipe(hyper: &Hyper) -> (Recipe, nn_train::train::Data) {
    let data = load(&[fixture()], hyper).unwrap();
    let recipe = Recipe {
        train_format: TRAIN_FORMAT,
        encoder_version: ENCODER_VERSION,
        phases: PHASES.bits(),
        data: data.sources.clone(),
        hyper: hyper.clone(),
    };
    (recipe, data)
}

const NO_CAP: TrainLimits = TrainLimits {
    wall_time: Duration::from_secs(3600),
};

fn run(dir: &Path, stop_after: Option<usize>) -> Trained {
    let (recipe, data) = recipe(&hyper());
    train(
        dir,
        &recipe,
        &data,
        &Device::flex().autodiff(),
        NO_CAP,
        |log| Some(log.epoch) != stop_after,
    )
    .unwrap()
}

#[test]
fn examples_are_the_card_play_decisions_with_their_targets() {
    let h = Hyper {
        value_mix: 0.0,
        ..hyper()
    };
    let data = load(&[fixture()], &h).unwrap();
    let records: Vec<_> = (0..2)
        .flat_map(|i| read_shard(&fixture(), i).unwrap())
        .collect();
    // Kontra follows the rules of thumb (#108): a decision where they say
    // Kontra is left out, otherwise its Kontra actions go and a Kontra
    // label of the analysed-Kontra teacher becomes its best card.
    let mut relabelled = 0;
    let spiel: Vec<_> = records
        .iter()
        .filter(|r| r.view.phase == Phase::Spiel)
        .filter_map(|r| match kontra_rule(&r.view) {
            KontraRule::Free => Some((r, r.view.legal_actions.clone(), r.action)),
            KontraRule::Rules(_) => None,
            KontraRule::Without(v) => {
                let action = if v.legal_actions.contains(&r.action) {
                    r.action
                } else {
                    relabelled += 1;
                    kontra_by_rules(&r.view, &r.teacher.options).expect("complete analysis")
                };
                Some((r, v.legal_actions, action))
            }
        })
        .collect();
    assert!(relabelled > 0, "the fixture has teacher Kontras");
    let rows = data.train.rows() + data.validation.rows() + data.test.rows();
    assert_eq!(data.sources[0].manifest.encoder_version, ENCODER_VERSION);
    assert_eq!(rows, spiel.len());
    assert!(data.train.rows() > 0);
    for c in &data.coverage {
        assert!(matches!(
            c.kind,
            DecisionKind::Spiel | DecisionKind::KontraRe
        ));
    }
    // With `value_mix` 0 the value target is the seat's final points; the
    // policy target is the teacher's action.
    let train: Vec<_> = spiel
        .iter()
        .filter(|(r, _, _)| r.split == Split::Train)
        .collect();
    for (row, (r, legal_actions, action)) in train.iter().enumerate() {
        let e = &data.train;
        // The compact feature storage is lossless: bit-identical values.
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&e.features.row(row)), bits(&skat_nn::encode(&r.view)));
        assert_eq!(e.value[row], r.final_points as f32);
        let legal = &e.target[e.offsets[row]..e.offsets[row + 1]];
        assert_eq!(legal.len(), legal_actions.len());
        let chosen = e.chosen[row] as usize;
        assert_eq!(legal_actions[chosen], *action);
        assert_eq!(legal[chosen], 1.0);
    }

    // Soft targets spread probability over the teacher's options but
    // still sum to one; the value mixes in the teacher's option value.
    let soft = load(
        &[fixture()],
        &Hyper {
            soft_weight: 0.5,
            value_mix: 1.0,
            ..hyper()
        },
    )
    .unwrap();
    let e = &soft.train;
    let mut spread = false;
    for row in 0..e.rows() {
        let t = &e.target[e.offsets[row]..e.offsets[row + 1]];
        assert!((t.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        spread |= t.len() > 1 && t.iter().all(|&p| p > 0.0);
    }
    assert!(spread, "complete analyses give soft targets");
    // Option targets: the teacher's expected points and win chance per
    // legal action; with `value_mix` 1 the value is the chosen option's.
    let mut with_options = 0;
    for row in 0..e.rows() {
        let range = e.offsets[row]..e.offsets[row + 1];
        assert!(
            e.option_win[range.clone()]
                .iter()
                .all(|w| (0.0..=1.0).contains(w))
        );
        if e.has_options[row] {
            with_options += 1;
            let chosen = range.start + e.chosen[row] as usize;
            assert_eq!(e.value[row], e.option_score[chosen]);
        }
    }
    assert!(with_options > 0);
    assert_ne!(e.value, data.train.value);
}

#[test]
fn training_is_reproducible_and_resumes_exactly() {
    let a = run(&scratch("a"), None);
    let b = run(&scratch("b"), None);
    assert_eq!(a.stop, TrainStop::Finished);
    assert_eq!(a.state.logs.len(), 6);
    assert_eq!(a.model, b.model, "same recipe, same model");
    let first = a.state.logs.first().unwrap().train_loss;
    let last = a.state.logs.last().unwrap().train_loss;
    assert!(last < first, "{first} -> {last}");

    // Interrupted after the first epoch, then resumed from the checkpoint.
    let dir = scratch("resumed");
    let part = run(&dir, Some(1));
    assert_eq!(part.stop, TrainStop::Stopped);
    assert_eq!(part.state.logs.len(), 1);
    let resumed = run(&dir, None);
    assert_eq!(resumed.state.logs.len(), 6);
    assert_eq!(resumed.model, a.model, "resuming changes nothing");
    let losses = |t: &Trained| -> Vec<f64> { t.state.logs.iter().map(|l| l.train_loss).collect() };
    assert_eq!(losses(&resumed), losses(&a));

    // The model file loads into the CPU runtime and covers card play only.
    let model = NeuralModel::load(&a.model, &sha256(&a.model)).unwrap();
    assert_eq!(model.header().phases, PHASES);
    assert!(!model.header().phases.contains(Phase::Reizen));
}

#[test]
fn a_run_directory_refuses_another_recipe_and_a_corrupt_checkpoint() {
    let dir = scratch("refuse");
    run(&dir, Some(1));
    let (mut other, data) = recipe(&hyper());
    other.hyper.seed += 1;
    let refused = train(
        &dir,
        &other,
        &data,
        &Device::flex().autodiff(),
        NO_CAP,
        |_| true,
    );
    assert!(refused.is_err());

    let checkpoint = fs::read_dir(dir.join("checkpoint"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.is_dir())
        .unwrap();
    fs::write(checkpoint.join("weights.bpk"), b"garbage").unwrap();
    let (recipe, data) = recipe(&hyper());
    let corrupt = train(
        &dir,
        &recipe,
        &data,
        &Device::flex().autodiff(),
        NO_CAP,
        |_| true,
    );
    assert!(corrupt.unwrap_err().to_string().contains("corrupt"));
}

#[test]
fn no_epoch_starts_after_the_wall_time_cap() {
    let (recipe, data) = recipe(&hyper());
    let t = train(
        &scratch("cap"),
        &recipe,
        &data,
        &Device::flex().autodiff(),
        TrainLimits {
            wall_time: Duration::ZERO,
        },
        |_| true,
    )
    .unwrap();
    assert_eq!(t.stop, TrainStop::WallTime);
    assert!(t.state.logs.is_empty());
}

#[test]
fn deeper_networks_train_and_recipes_of_two_layers_read_as_before() {
    let h = Hyper {
        layers: 3,
        epochs: 2,
        ..hyper()
    };
    let (recipe, data) = recipe(&h);
    let dir = scratch("deep");
    let t = train(
        &dir,
        &recipe,
        &data,
        &Device::flex().autodiff(),
        NO_CAP,
        |_| true,
    )
    .unwrap();
    let model = NeuralModel::load(&t.model, &sha256(&t.model)).unwrap();
    assert_eq!(model.header().shape.layers, 3);
    let json = serde_json::to_value(&h).unwrap();
    assert_eq!(json["layers"], 3);

    // Two layers are not written, and a recipe without the field reads as
    // two layers, so earlier runs resume and compare unchanged.
    let two = hyper();
    let mut json = serde_json::to_value(&two).unwrap();
    assert!(json.get("layers").is_none());
    json.as_object_mut().unwrap().remove("layers");
    assert_eq!(serde_json::from_value::<Hyper>(json).unwrap(), two);
}

#[test]
fn belief_targets_locate_every_hidden_card() {
    use nn_train::shards::{read_manifest, replay_deal};
    use nn_train::train::{NOT_HIDDEN, belief_target, belief_targets};
    let dir = fixture();
    let manifest = read_manifest(&dir).unwrap();
    let records = read_shard(&dir, 0).unwrap();
    let targets = belief_targets(&manifest, &records).unwrap();
    assert_eq!(targets.len(), records.len());
    let mut checked = 0;
    replay_deal(&manifest, records[0].deal, &records, |r, game| {
        let all = game.omniscient_view();
        let target = belief_target(&r.view, &all);
        let hidden = skat_nn::unseen_cards(&r.view);
        for card in skat_core::CardSet::ALL {
            let place = target[usize::from(card.index())];
            if !hidden.contains(card) {
                assert_eq!(place, NOT_HIDDEN);
                continue;
            }
            // Relative seats 1 and 2 map to places 0 and 1, the Skat to 2.
            let holder = match place {
                2 => all.skat,
                p => all.hands[(r.view.seat.index() + usize::from(p) + 1) % 3],
            };
            assert!(holder.contains(card), "{card:?} in deal {}", r.deal);
            checked += 1;
        }
        Ok(())
    })
    .unwrap();
    assert!(checked > 100);
}

#[test]
fn a_belief_head_trains_resumes_and_stays_out_of_the_model_file() {
    let h = Hyper {
        belief_weight: 0.5,
        epochs: 3,
        ..hyper()
    };
    let (recipe, data) = recipe(&h);
    assert_eq!(data.train.belief.len(), 32 * data.train.rows());
    let go = |dir: &Path, stop_after: Option<usize>| {
        train(
            dir,
            &recipe,
            &data,
            &Device::flex().autodiff(),
            NO_CAP,
            |log| Some(log.epoch) != stop_after,
        )
        .unwrap()
    };
    let a = go(&scratch("belief-a"), None);
    // The fixture's two deals are both training deals: measure there.
    use nn_train::train::{evaluate_with, initial, initial_belief, read_model};
    let (net, head) = read_model(&a.model, a.belief.as_deref()).unwrap();
    let trained = evaluate_with(&net, head.as_ref(), &data.train, &h);
    let shape = skat_nn::NetShape::current(16);
    let start = evaluate_with(
        &initial(shape, h.seed),
        Some(&initial_belief(16, h.seed, &Device::flex())),
        &data.train,
        &h,
    );
    assert!(start.belief_bits > 0.0 && trained.belief_bits > 0.0);
    assert!(
        trained.belief_bits < start.belief_bits,
        "{start:?} {trained:?}"
    );
    // Without a head no belief is reported.
    assert_eq!(evaluate_with(&net, None, &data.train, &h).belief_bits, 0.0);
    let dir = scratch("belief-resumed");
    go(&dir, Some(1));
    let resumed = go(&dir, None);
    assert_eq!(resumed.model, a.model);
    assert_eq!(resumed.belief, a.belief);

    // The model file is a plain network of the usual shape.
    let model = NeuralModel::load(&a.model, &sha256(&a.model)).unwrap();
    assert_eq!(model.header().shape.hidden, 16);

    // Without the weight nothing changes in the recipe.
    let json = serde_json::to_value(hyper()).unwrap();
    assert!(json.get("belief_weight").is_none());
    assert_eq!(serde_json::to_value(&h).unwrap()["belief_weight"], 0.5);
}

/// Hashes of the last checkpoint's weights and best weights.
fn checkpoint_hashes(dir: &Path) -> (String, String) {
    let state: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("checkpoint/state.json")).unwrap()).unwrap();
    let hash = |i: usize| {
        state["checkpoint"]["sha256"][i]
            .as_str()
            .unwrap()
            .to_string()
    };
    (hash(0), hash(2))
}

#[test]
fn a_plateau_lowers_the_rate_from_the_best_weights_then_stops() {
    // The fixture's deals are all training deals, so the validation loss
    // never improves after the first epoch: every later epoch is stale.
    let h = Hyper {
        plateau: Some(Plateau {
            patience: 1,
            decay: 0.5,
            decays: 2,
        }),
        ..hyper()
    };
    let (scheduled, data) = recipe(&h);
    let go = |dir: &Path, stop_after: Option<usize>| {
        train(
            dir,
            &scheduled,
            &data,
            &Device::flex().autodiff(),
            NO_CAP,
            |log| Some(log.epoch) != stop_after,
        )
        .unwrap()
    };
    let a = go(&scratch("plateau-a"), None);
    assert_eq!(a.stop, TrainStop::Plateau);
    assert_eq!(a.state.best_epoch, 1);
    assert_eq!(a.state.decays, [2, 3]);
    let rates: Vec<f64> = a.state.logs.iter().map(|l| l.learning_rate).collect();
    let lr = h.learning_rate;
    assert_eq!(
        rates,
        [lr, lr, lr / 2.0, lr / 4.0],
        "stops after the last rate's plateau"
    );
    // The model is the best epoch's: the same as a one-epoch run.
    let (one, one_data) = recipe(&Hyper {
        epochs: 1,
        ..hyper()
    });
    let first = train(
        &scratch("plateau-one"),
        &one,
        &one_data,
        &Device::flex().autodiff(),
        NO_CAP,
        |_| true,
    )
    .unwrap();
    assert_eq!(a.model, first.model);

    // A decay continues from the best weights: the checkpoint after epoch
    // 2 holds them as its current weights, unlike a run without schedule.
    let dir = scratch("plateau-resumed");
    let part = go(&dir, Some(2));
    assert_eq!(part.state.decays, [2]);
    let (weights, best) = checkpoint_hashes(&dir);
    assert_eq!(weights, best);
    let plain = scratch("plateau-plain");
    run(&plain, Some(2));
    let (weights, best) = checkpoint_hashes(&plain);
    assert_ne!(weights, best);

    // Resuming across a decay gives the uninterrupted run; a stopped run
    // starts no further epoch.
    let resumed = go(&dir, None);
    assert_eq!(resumed.model, a.model);
    let logs = |t: &Trained| -> Vec<_> {
        t.state
            .logs
            .iter()
            .map(|l| (l.train_loss, l.learning_rate, l.validation))
            .collect()
    };
    assert_eq!(logs(&resumed), logs(&a));
    assert_eq!(resumed.state.decays, a.state.decays);
    let again = go(&dir, None);
    assert_eq!(again.stop, TrainStop::Plateau);
    assert_eq!(again.state.logs.len(), 4);

    // Without a schedule the recipe is unchanged; a schedule is recorded.
    assert!(
        serde_json::to_value(hyper())
            .unwrap()
            .get("plateau")
            .is_none()
    );
    assert_eq!(serde_json::to_value(&h).unwrap()["plateau"]["patience"], 1);
    // A patience of 0 is refused.
    let (bad, data) = recipe(&Hyper {
        plateau: Some(Plateau {
            patience: 0,
            decay: 0.5,
            decays: 1,
        }),
        ..hyper()
    });
    let refused = train(
        &scratch("plateau-bad"),
        &bad,
        &data,
        &Device::flex().autodiff(),
        NO_CAP,
        |_| true,
    );
    assert!(refused.is_err());
}

#[test]
fn all_phase_imitation_keeps_joint_actions_and_teacher_labels() {
    use skat_core::Action;
    use skat_nn::{Phases, action_at, encode};

    let h = Hyper {
        all_phases: true,
        value_mix: 0.0,
        ..hyper()
    };
    let data = load(&[fixture()], &h).unwrap();
    let records: Vec<_> = (0..2)
        .flat_map(|i| read_shard(&fixture(), i).unwrap())
        .collect();
    assert_eq!(data.train.rows(), records.len());
    assert_eq!(data.validation.rows() + data.test.rows(), 0);
    for kind in DecisionKind::ALL {
        assert!(data.coverage.iter().any(|c| c.kind == kind));
    }
    let e = &data.train;
    let mut discards = 0;
    let mut kontras = 0;
    for (row, record) in records.iter().enumerate() {
        assert_eq!(e.features.row(row), encode(&record.view));
        assert_eq!(e.value[row], record.final_points as f32);
        let range = e.offsets[row]..e.offsets[row + 1];
        let actions: Vec<_> = e.legal[range.clone()]
            .iter()
            .map(|&i| action_at(i as usize).unwrap())
            .collect();
        assert_eq!(actions, record.view.legal_actions);
        assert_eq!(actions[e.chosen[row] as usize], record.action);
        let target = &e.target[range];
        assert_eq!(target[e.chosen[row] as usize], 1.0);
        assert_eq!(target.iter().sum::<f32>(), 1.0);
        if record.view.phase == Phase::Druecken {
            discards += 1;
            assert_eq!(actions.len(), 66);
            assert!(actions.iter().all(|a| matches!(a, Action::Discard(p) if p.len() == 2 && (*p - record.view.hand).is_empty())));
        }
        if record.action == Action::Kontra {
            kontras += 1;
        }
    }
    assert!(discards > 0 && kontras > 0);

    // Opt-in changes data/cache identity; old recipes still read as before.
    let old = hyper();
    let json = serde_json::to_value(&old).unwrap();
    assert!(json.get("all_phases").is_none());
    assert_eq!(serde_json::from_value::<Hyper>(json).unwrap(), old);
    assert_ne!(
        nn_train::cache::key(
            &data.sources,
            &Hyper {
                all_phases: false,
                ..h.clone()
            },
            false,
        ),
        nn_train::cache::key(&data.sources, &h, false)
    );
    assert_eq!(h.phases(), Phases::ALL);
}

#[test]
fn all_phase_fixture_training_records_coverage_and_refuses_mismatched_recipe() {
    use skat_nn::Phases;
    let h = Hyper {
        all_phases: true,
        epochs: 1,
        ..hyper()
    };
    let data = load(&[fixture()], &h).unwrap();
    let mut recipe = Recipe {
        train_format: TRAIN_FORMAT,
        encoder_version: ENCODER_VERSION,
        phases: h.phases().bits(),
        data: data.sources.clone(),
        hyper: h,
    };
    let dir = scratch("all-phases");
    let go = |recipe: &Recipe| {
        train(
            &dir,
            recipe,
            &data,
            &Device::flex().autodiff(),
            NO_CAP,
            |_| true,
        )
    };
    let trained = go(&recipe).unwrap();
    let model = NeuralModel::load(&trained.model, &sha256(&trained.model)).unwrap();
    assert_eq!(model.header().phases, Phases::ALL);
    // The trained fixture can infer in every recorded phase with a legal
    // action. This is plumbing coverage, not a playing-strength result.
    for record in (0..2).flat_map(|i| read_shard(&fixture(), i).unwrap()) {
        let result = model.evaluate(&record.view).unwrap();
        assert!(record.view.legal_actions.contains(&result.action));
    }
    assert_eq!(go(&recipe).unwrap().model, trained.model);
    recipe.phases = PHASES.bits();
    assert!(
        go(&recipe)
            .unwrap_err()
            .to_string()
            .contains("recipe phases")
    );
}

#[test]
fn a_start_model_replaces_the_random_initial_weights() {
    // A frozen run (learning rate 0) from a trained model returns its
    // weights; from random weights it does not. A model of another shape
    // is refused.
    let base = run(&scratch("start-base"), None);
    let frozen = |start: Option<&[u8]>, name: &str, hidden: usize| {
        let h = Hyper {
            hidden,
            epochs: 1,
            learning_rate: 0.0,
            start: start.map(|b| nn_train::train::StartModel::new(b.to_vec())),
            ..hyper()
        };
        let (recipe, data) = recipe(&h);
        train(
            &scratch(name),
            &recipe,
            &data,
            &Device::flex().autodiff(),
            NO_CAP,
            |_| true,
        )
    };
    let weights = |m: &[u8]| m[skat_nn::HEADER_BYTES..].to_vec();
    let from_start = frozen(Some(&base.model), "start-frozen", 16).unwrap();
    assert_eq!(weights(&from_start.model), weights(&base.model));
    let random = frozen(None, "start-random", 16).unwrap();
    assert_ne!(weights(&random.model), weights(&base.model));
    assert!(frozen(Some(&base.model), "start-shape", 24).is_err());
}
