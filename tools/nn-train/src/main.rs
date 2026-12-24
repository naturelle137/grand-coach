// SPDX-License-Identifier: EUPL-1.2

//! Training tool for the learned engines (D-07, D-11). Not part of the
//! app; it trains the network definition of `skat-nn` with Burn's autodiff
//! on the CPU (Flex) or, with the feature `vulkan`, on a GPU via
//! wgpu/Vulkan.
//!
//! ```sh
//! cargo run --locked --release -p nn-train -- smoke cpu [GAMES] [STEPS] [OUT_DIR]
//! cargo run --locked --release -p nn-train --features vulkan -- smoke vulkan [GAMES] [STEPS] [OUT_DIR]
//! cargo run --locked --release -p nn-train -- fixture SEED OUT_FILE
//! cargo run --locked --release -p nn-train -- generate OUT_DIR [--deals N]
//!     [--shard-deals N] [--seed N] [--minutes N] [--max-mb N] [--cpus N]
//!     [--workers N] [--search-backend cpu|profile|cpu-endgame|vulkan] [--rest-tricks 2|3|4]
//!     [--teacher-samples 96|384] [--teacher-kontra]
//!     [--table teacher|easy-mix|rookie-mix|medium-mix|level-mix]
//! cargo run --locked --release -p nn-train -- outcome-druecken OUT.jsonl
//!     [--deals N] [--first-deal N] [--samples N] [--seed N] [--model FILE]
//! cargo run --locked --release -p nn-train -- verify DIR
//! cargo run --locked --release -p nn-train -- validate-labels DIR
//! cargo run --locked --release -p nn-train -- train OUT_DIR DATA_DIR...
//!     [--hidden N] [--batch N] [--lr X] [--epochs N] [--value-weight X]
//!     [--value-mix X] [--soft-weight X] [--soft-temperature X]
//!     [--score-weight X] [--win-weight X] [--seed N] [--minutes N]
//!     [--device cpu|vulkan[:discrete|:integrated[:N]]]
//!     [--patience N [--lr-decay X] [--lr-decays N]]
//!     [--cache DIR] [--data-on-device GB] [--all-phases [--preplay-weight X] [--rare-weight X] [--discard-weight X] [--hand-weight X] [--announcement-weight X] [--schneider-weight X] [--schwarz-weight X] [--ouvert-weight X]]
//!     [--hand-opportunity-weight X] [--announcement-opportunity-weight X]
//!     [--hand-declaration-weight X] [--null-weight X] [--hand-null-weight X] [--kontra-weight X] [--re-weight X] [--hand-announcement-weight X] [--hand-kontra-weight X] [--null-kontra-weight X]
//!     [--queue LxH,LxH... [--workers once:cpu,last:vulkan:discrete]]
//! cargo run --locked --release -p nn-train -- evaluate MODEL DATA_DIR...
//! cargo run --locked --release -p nn-train -- whole OUT_DIR [--start MODEL] [--games N]
//!     [--anchor-weight X] [--pool easy=W,...] [--minutes N] [--cpus N] [--workers N]
//!     [--sparse-share X] [--contract-norm] [--declaration-entropy-floor X [--declaration-floor-weight X]] [--null-anchor X] [--null-bid-anchor X] [--null-card-anchor X] [--null-deal-share X] [--null-free-bid] [--null-plan] [--null-card-epochs N] [--null-warm-games N] [--null-card-lr-scale X] [--null-card-protect] [--null-filter]
//!     [--gauntlet-every K [--gauntlet-games N]]
//! cargo run --locked --release -p nn-train -- graft-null MODEL NULL_MODEL OUT
//! cargo run --locked --release -p nn-train -- rl OUT_DIR [--start MODEL]
//!     [--games N] [--pool easy=W,medium=W,strong=W,ref=W,snap=W]
//!     [--mixed KIND+KIND=W,...] [--seed N]
//!     [--minutes N] [--iterations N] [--cpus N] [--workers N] (more: usage)
//! ```
//!
//! `graft-null` writes MODEL with a copy of NULL_MODEL (a network trained on
//! Null card play, same layer count) as its separate Null tower
//! ([`nn_train::whole::graft_null`]).
//! `smoke` is the stack smoke test of #69: it encodes the decisions of
//! `GAMES` seeded games of the Classic level Easy (policy target: Easy's
//! action; value target: the acting seat's Seeger-Fabian points), trains a
//! small network for `STEPS` full-batch Adam steps, and checks the
//! checkpoint round trip: the model file loads into the CPU runtime with
//! the same outputs, and a restored optimizer continues exactly like the
//! original. With `OUT_DIR` it writes `model.gcnn` and `optimizer.bpk`
//! there. `fixture` writes a tiny random-weight model for trying the
//! arena (`calibrate -- nn:<file>`). `generate` plays Strong self-play
//! and writes raw decision records into shards (#70,
//! [`nn_train::shards`]); it resumes an interrupted run in the same
//! directory and stops at its wall-time and disk caps. `verify` checks
//! every shard of a run and reports incomplete ones. `train` trains the
//! card-play network on the card-play decisions of one or more runs (#73,
//! [`nn_train::train`]); it resumes from `OUT_DIR/checkpoint`, stops at
//! its wall-time cap and writes `model.gcnn` (the epoch with the lowest
//! validation loss) and `train.json` (recipe with data hashes, coverage,
//! epoch logs, metrics per split, model hash). With `--patience N`, N
//! epochs without a lower validation loss continue from the best weights
//! with the learning rate times `--lr-decay` (default 0.1), at most
//! `--lr-decays` times (default 1); the next such plateau stops the run.
//! Examples are held with one byte per feature ([`nn_train::features`]).
//! `--cache DIR` keeps the loaded data in a binary file per data set and
//! target settings ([`nn_train::cache`]) and reads it back on the next run.
//! `--data-on-device GB` keeps the training rows in device memory if they
//! fit in GB ([`nn_train::resident`]; for `--device vulkan`), otherwise
//! batches come from RAM as without it. `--queue 2x512,4x512` trains
//! several networks (layers x hidden width) on the data loaded once: one
//! thread per `--workers` device takes the next network when it is free
//! and trains it into `OUT_DIR/<L>x<H>` (log in `train.log` there;
//! a worker written `last:DEVICE` takes from the end of the queue,
//! `once:DEVICE` trains one network and stops); a
//! restarted queue skips finished networks and resumes interrupted ones;
//! a repeated shape trains again into `OUT_DIR/<L>x<H>-2` and so on.
//! `evaluate` reports a
//! model file's metrics on every split of the given runs, so models
//! trained on different data compare on the same examples. `rl` refines
//! a model by self-play against a frozen opponent pool (#75,
//! [`nn_train::rl`]): it resumes from `OUT_DIR/checkpoint`, keeps learner
//! snapshots in `OUT_DIR/snapshots`, stops at its wall-time or iteration
//! cap or after the iteration during which `OUT_DIR/STOP` appeared, and
//! writes the current learner `model.gcnn` and `rl.json` (recipe, logs,
//! snapshots).

#[cfg(feature = "vulkan-search")]
mod endgame;

use std::time::Instant;

use burn::module::Module;
use burn::optim::{AdamConfig, GradientsParams, ModuleOptimizer};
use burn::store::ModuleRecord;
use burn::tensor::activation::log_softmax;
use burn::tensor::{Bytes, Device, Tensor, TensorData};
use skat_ai::{Level, Opponent};
use skat_core::{Game, RuleConfig};
use skat_nn::{
    ACTIONS, ENCODER_VERSION, FEATURES, ModelHeader, NetShape, NeuralModel, Phases, PolicyValueNet,
    action_index, encode, sha256, write_model,
};

/// Hidden width of the smoke-test network.
const HIDDEN: usize = 64;
/// Scale of the value target in the loss (points per unit).
const VALUE_SCALE: f32 = 60.0;
/// Learning rate of the smoke test.
const LEARNING_RATE: f64 = 1e-3;

/// Training examples: features, legal-action mask (0 legal, -1e9 illegal),
/// one-hot policy target and value target, each row-major.
struct Batch {
    rows: usize,
    features: Vec<f32>,
    mask: Vec<f32>,
    policy: Vec<f32>,
    value: Vec<f32>,
}

/// Encodes every decision of `games` seeded games of the Easy level.
fn dataset(games: u64) -> Batch {
    let rules = RuleConfig { kontra_re: true };
    let mut batch = Batch {
        rows: 0,
        features: Vec::new(),
        mask: Vec::new(),
        policy: Vec::new(),
        value: Vec::new(),
    };
    for deal in 0..games {
        let players = [0, 1, 2].map(|s| Opponent::rules_declaring(Level::Easy, s));
        let mut game = Game::new(deal, rules);
        let mut rows = Vec::new();
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let action = players[seat.index()]
                .decide(&view, None)
                .expect("the seat to move decides")
                .action;
            let mut mask = vec![-1e9f32; ACTIONS];
            for &a in &view.legal_actions {
                mask[action_index(a).expect("legal actions have an index")] = 0.0;
            }
            let mut policy = vec![0.0f32; ACTIONS];
            policy[action_index(action).expect("legal actions have an index")] = 1.0;
            rows.push((seat, encode(&view), mask, policy));
            game.apply(action).expect("legal action");
        }
        let points = game.result().map(|r| r.seeger_fabian());
        for (seat, features, mask, policy) in rows {
            batch.rows += 1;
            batch.features.extend(features);
            batch.mask.extend(mask);
            batch.policy.extend(policy);
            batch
                .value
                .push(points.map_or(0.0, |p| p[seat.index()] as f32));
        }
    }
    batch
}

fn tensor(values: &[f32], shape: [usize; 2], device: &Device) -> Tensor<2> {
    Tensor::from_data(TensorData::new(values.to_vec(), shape), device)
}

/// Masked cross-entropy of the policy plus the scaled squared value error.
fn loss(net: &PolicyValueNet, batch: &Batch, device: &Device) -> Tensor<1> {
    let n = batch.rows;
    let (logits, value) = net.forward(tensor(&batch.features, [n, FEATURES], device));
    let logits = logits + tensor(&batch.mask, [n, ACTIONS], device);
    let policy_loss = (log_softmax(logits, 1) * tensor(&batch.policy, [n, ACTIONS], device))
        .sum_dim(1)
        .mean()
        .neg();
    let value_loss = ((value - tensor(&batch.value, [n, 1], device)) / VALUE_SCALE)
        .powi_scalar(2)
        .mean();
    policy_loss + value_loss
}

fn scalar(t: Tensor<1>) -> f32 {
    t.into_scalar::<f32>()
}

/// One Adam step; returns the loss before it.
fn step(
    net: PolicyValueNet,
    optim: &mut ModuleOptimizer,
    batch: &Batch,
    device: &Device,
) -> (PolicyValueNet, f32) {
    let l = loss(&net, batch, device);
    let value = scalar(l.clone());
    let grads = GradientsParams::from_grads(l.backward(), &net);
    (optim.step(LEARNING_RATE, net, grads), value)
}

/// Outputs of a CPU network on the first `rows` examples.
fn outputs(net: &PolicyValueNet, batch: &Batch, rows: usize) -> Vec<f32> {
    let cpu = Device::flex();
    let net = net.clone().to_device(&cpu);
    let (logits, value) = net.forward(tensor(
        &batch.features[..rows * FEATURES],
        [rows, FEATURES],
        &cpu,
    ));
    let mut out = logits.into_data().try_to_vec::<f32>().expect("f32");
    out.extend(value.into_data().try_to_vec::<f32>().expect("f32"));
    out
}

/// What the smoke test measured.
struct Report {
    examples: usize,
    first_loss: f32,
    last_loss: f32,
    model_bytes: Vec<u8>,
    optimizer_bytes: Vec<u8>,
}

/// Trains on `device`, then checks the model file and optimizer checkpoint
/// round trips.
fn smoke(device: &Device, games: u64, steps: usize) -> Report {
    let batch = dataset(games);
    device.seed(69);
    let shape = NetShape::current(HIDDEN);
    let mut net = PolicyValueNet::new(shape, device);
    let mut optim = AdamConfig::new().init();
    let (mut first_loss, mut last_loss) = (f32::NAN, f32::NAN);
    for i in 0..steps {
        let (next, l) = step(net, &mut optim, &batch, device);
        net = next;
        if i == 0 {
            first_loss = l;
        }
        last_loss = l;
    }

    // Model file round trip: written from the training device, loaded by
    // the CPU runtime of the app.
    let header = ModelHeader {
        encoder_version: ENCODER_VERSION,
        shape,
        phases: Phases::ALL,
    };
    let model_bytes = write_model(&header, net.valid()).expect("model serialises");
    let model = NeuralModel::load(&model_bytes, &sha256(&model_bytes)).expect("model loads");
    let rows = batch.rows.min(8);
    let reloaded = PolicyValueNet::new(shape, &Device::flex()).load_record(
        ModuleRecord::from_bytes(Bytes::from_bytes_vec(
            net.clone()
                .into_record()
                .into_bytes()
                .expect("record")
                .to_vec(),
        ))
        .expect("record"),
    );
    let expected = outputs(&reloaded, &batch, rows);
    for r in 0..rows {
        let (logits, value) = model.forward(batch.features[r * FEATURES..][..FEATURES].to_vec());
        let row = &expected[r * ACTIONS..][..ACTIONS];
        assert!(
            logits.iter().zip(row).all(|(a, b)| (a - b).abs() <= 1e-4),
            "logits of example {r} differ after the round trip"
        );
        assert!((value - expected[rows * ACTIONS + r]).abs() <= 1e-3);
    }

    // Optimizer checkpoint round trip: a restored optimizer and model take
    // the same next step as the originals.
    let optimizer_bytes = optim.into_bytes().expect("optimizer serialises");
    let restored_optim = AdamConfig::new()
        .init()
        .from_bytes(optimizer_bytes.clone())
        .expect("optimizer loads");
    let restored_net = PolicyValueNet::new(shape, device).load_record(
        ModuleRecord::from_bytes(Bytes::from_bytes_vec(
            net.clone()
                .into_record()
                .into_bytes()
                .expect("record")
                .to_vec(),
        ))
        .expect("record"),
    );
    let (mut optim_a, mut optim_b) = (optim, restored_optim);
    let (a, _) = step(net, &mut optim_a, &batch, device);
    let (b, _) = step(restored_net, &mut optim_b, &batch, device);
    let (a, b) = (
        outputs(&a.valid(), &batch, rows),
        outputs(&b.valid(), &batch, rows),
    );
    assert!(
        a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= 1e-5),
        "restored optimizer takes another step"
    );

    Report {
        examples: batch.rows,
        first_loss,
        last_loss,
        model_bytes,
        optimizer_bytes: optimizer_bytes.to_vec(),
    }
}

fn arg<T: std::str::FromStr>(args: &[String], i: usize, default: T) -> T {
    args.get(i).and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// The engine commit for the manifest: `git describe`, `unknown` without
/// git.
fn engine_commit() -> String {
    std::process::Command::new("git")
        .args(["describe", "--always", "--dirty", "--abbrev=12"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map_or_else(|| "unknown".to_string(), |s| s.trim().to_string())
}

/// Value of `--name` in `args`, or `default`.
fn flag<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> T {
    match args.iter().position(|a| a == name) {
        Some(i) => args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("{name} needs a number")),
        None => default,
    }
}

fn generate(args: &[String]) {
    use nn_train::selfplay::{DecisionKind, Table, TeacherProfile};
    use nn_train::shards::{Limits, Manifest, generate};
    use std::num::NonZeroUsize;

    let dir = std::path::Path::new(args.first().expect("generate OUT_DIR [flags]"));
    let deals: u64 = flag(args, "--deals", 100);
    let shard_deals: u64 = flag(args, "--shard-deals", 10);
    let seed: u64 = flag(args, "--seed", 0);
    let minutes: f64 = flag(args, "--minutes", 30.0);
    let max_mb: u64 = flag(args, "--max-mb", 1024);
    let all = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let cpus = NonZeroUsize::new(flag(args, "--cpus", all)).expect("--cpus > 0");
    let workers =
        NonZeroUsize::new(flag(args, "--workers", cpus.get().min(4))).expect("--workers > 0");
    assert!(minutes > 0.0 && max_mb > 0, "caps must be positive");
    let limits = Limits {
        wall_time: std::time::Duration::from_secs_f64(minutes * 60.0),
        disk_bytes: max_mb * 1024 * 1024,
        cpus,
        workers,
    };
    let backend = text_flag(args, "--search-backend", "cpu");
    let depth = flag(args, "--rest-tricks", 3u8);
    assert!((2..=4).contains(&depth), "--rest-tricks needs 2, 3 or 4");
    #[cfg(feature = "vulkan-search")]
    let experiment = (backend != "cpu").then(|| endgame::Run::start(backend, depth, cpus.get()));
    #[cfg(not(feature = "vulkan-search"))]
    assert_eq!(
        backend, "cpu",
        "enable vulkan-search for an endgame backend"
    );
    let teacher = TeacherProfile {
        name: match (backend, depth) {
            ("cpu" | "profile", _) => "strong",
            ("vulkan" | "cpu-endgame", 2) => "strong-endgame-2",
            ("vulkan" | "cpu-endgame", 3) => "strong-endgame-3",
            ("vulkan" | "cpu-endgame", 4) => "strong-endgame-4",
            _ => panic!("invalid search backend or rest-tricks"),
        },
        ..TeacherProfile::STRONG
    };
    let teacher = match flag(args, "--teacher-samples", 0u32) {
        0 => teacher,
        n => {
            assert!(
                teacher.name == "strong",
                "--teacher-samples needs the cpu backend"
            );
            TeacherProfile::high_budget(n).expect("--teacher-samples needs 96 or 384")
        }
    };
    let teacher = if args.iter().any(|a| a == "--teacher-kontra") {
        assert!(
            teacher.name == "strong",
            "--teacher-kontra needs the default teacher and the cpu backend"
        );
        TeacherProfile::STRONG_KONTRA
    } else {
        teacher
    };
    let table_name = text_flag(args, "--table", "teacher");
    let table = Table::parse(table_name).unwrap_or_else(|| {
        panic!("unknown table {table_name}: teacher, easy-mix, rookie-mix, medium-mix, level-mix or null-teacher")
    });
    let manifest = Manifest::new(&engine_commit(), teacher, table, seed, deals, shard_deals);
    println!(
        "run: {} deals in {} shards, seed {seed}, profile {}, table {}, commit {}",
        deals,
        manifest.shards(),
        teacher.name,
        table.name(),
        manifest.engine_commit
    );
    println!(
        "budget: {} CPUs = {} workers x {} analysis threads (max), caps {minutes} min, {max_mb} MiB",
        cpus,
        workers,
        limits.threads()
    );
    let report = generate(dir, &manifest, teacher, limits).expect("generate");
    #[cfg(feature = "vulkan-search")]
    if let Some(experiment) = experiment {
        experiment.report();
    }
    let secs = report.elapsed.as_secs_f64();
    println!(
        "shards: {} skipped, {} written; stop: {:?}",
        report.skipped, report.written, report.stop
    );
    println!(
        "written: {} games, {} records, {} bytes, {:.0} s",
        report.deals, report.records, report.bytes, secs
    );
    if report.deals > 0 {
        let games_per_hour = report.deals as f64 / secs * 3600.0;
        let bytes_per_game = report.bytes as f64 / report.deals as f64;
        println!("games/hour: {games_per_hour:.0}");
        println!("bytes/game: {bytes_per_game:.0}");
        for kind in DecisionKind::ALL {
            let n = report.kinds.get(&kind).copied().unwrap_or(0);
            println!(
                "decisions {kind:?}: {n} ({:.2} per game)",
                n as f64 / report.deals as f64
            );
        }
        println!("incomplete teacher analyses: {}", report.incomplete);
        if table != Table::Teacher {
            for (roles, n) in &report.roles {
                println!(
                    "card-play roles {} (declarer|defenders, T teacher, R Rookie, E Easy, M Medium): {n} deals",
                    roles.label()
                );
            }
            println!(
                "weaker players' actions that differ from the teacher's label: {}",
                report.overruled
            );
        }
        println!(
            "projection for 10,000 games: {:.1} h, {:.0} MB",
            10_000.0 / games_per_hour,
            bytes_per_game * 10_000.0 / 1e6
        );
    }
}

/// Value of the text flag `--name` in `args`, or `default`.
fn text_flag<'a>(args: &'a [String], name: &str, default: &'a str) -> &'a str {
    match args.iter().position(|a| a == name) {
        Some(i) => args
            .get(i + 1)
            .unwrap_or_else(|| panic!("{name} needs a value")),
        None => default,
    }
}

/// The GPU a `--device` value names: `vulkan` (the default adapter),
/// `vulkan:discrete[:N]` or `vulkan:integrated[:N]` (the N-th adapter of
/// that kind, from 0), so parallel runs can use different GPUs; `None` for
/// `cpu`.
fn gpu_kind(kind: &str) -> Result<Option<burn::tensor::DeviceKind>, String> {
    use burn::tensor::DeviceKind;
    let mut parts = kind.split(':');
    let (api, class, index) = (parts.next(), parts.next(), parts.next());
    if parts.next().is_some() {
        return Err(format!("unknown device {kind}"));
    }
    let index = match index {
        None => 0,
        Some(i) => i
            .parse::<usize>()
            .map_err(|_| format!("bad adapter index in {kind}"))?,
    };
    match (api, class) {
        (Some("cpu"), None) => Ok(None),
        (Some("vulkan"), None) => Ok(Some(DeviceKind::DefaultDevice)),
        (Some("vulkan"), Some("discrete")) => Ok(Some(DeviceKind::DiscreteGpu(index))),
        (Some("vulkan"), Some("integrated")) => Ok(Some(DeviceKind::IntegratedGpu(index))),
        _ => Err(format!(
            "unknown device {kind}: cpu, vulkan, vulkan:discrete[:N] or vulkan:integrated[:N]"
        )),
    }
}

fn device(kind: &str) -> Device {
    match gpu_kind(kind) {
        Err(e) => panic!("{e}"),
        Ok(None) => Device::flex(),
        #[cfg(feature = "vulkan")]
        Ok(Some(gpu)) => Device::vulkan(gpu),
        #[cfg(not(feature = "vulkan"))]
        Ok(Some(_)) => panic!("{kind} needs a build with --features vulkan"),
    }
}

/// The adapter name of `device` (the `--device` value without a GPU
/// backend).
fn device_name(device: &Device, kind: &str) -> String {
    #[cfg(feature = "vulkan")]
    return device
        .identity()
        .map_or_else(|| kind.to_string(), |i| i.name);
    #[cfg(not(feature = "vulkan"))]
    {
        let _ = device;
        kind.to_string()
    }
}

/// The networks of a training queue (`--queue 2x512,4x512`): layers,
/// hidden width and output directory name, `<L>x<H>`, with `-2`, `-3`...
/// for a repeated shape.
fn queue_jobs(spec: &str) -> Vec<(usize, usize, String)> {
    let mut seen = std::collections::HashMap::<&str, usize>::new();
    spec.split(',')
        .map(|job| {
            let (layers, hidden) = job
                .split_once('x')
                .and_then(|(l, h)| Some((l.parse().ok()?, h.parse().ok()?)))
                .unwrap_or_else(|| panic!("--queue needs LAYERSxHIDDEN items, got {job}"));
            let n = seen.entry(job).or_insert(0);
            *n += 1;
            let name = if *n == 1 {
                format!("{layers}x{hidden}")
            } else {
                format!("{layers}x{hidden}-{n}")
            };
            (layers, hidden, name)
        })
        .collect()
}

fn train(args: &[String]) {
    use nn_train::train::{Hyper, Plateau, load_with};
    let out = std::path::PathBuf::from(args.first().expect("train OUT_DIR DATA_DIR..."));
    let dirs: Vec<std::path::PathBuf> = args[1..]
        .iter()
        .take_while(|a| !a.starts_with("--"))
        .map(std::path::PathBuf::from)
        .collect();
    assert!(!dirs.is_empty(), "train needs at least one DATA_DIR");
    let d = Hyper::default();
    let hyper = Hyper {
        all_phases: args.iter().any(|a| a == "--all-phases"),
        preplay_weight: flag(args, "--preplay-weight", d.preplay_weight),
        rare_weight: flag(args, "--rare-weight", d.rare_weight),
        discard_weight: flag(args, "--discard-weight", d.discard_weight),
        hand_opportunity_weight: flag(args, "--hand-opportunity-weight", d.hand_opportunity_weight),
        announcement_opportunity_weight: flag(
            args,
            "--announcement-opportunity-weight",
            d.announcement_opportunity_weight,
        ),
        hand_weight: flag(args, "--hand-weight", d.hand_weight),
        hand_declaration_weight: flag(args, "--hand-declaration-weight", d.hand_declaration_weight),
        null_weight: flag(args, "--null-weight", d.null_weight),
        hand_null_weight: flag(args, "--hand-null-weight", d.hand_null_weight),
        kontra_weight: flag(args, "--kontra-weight", d.kontra_weight),
        re_weight: flag(args, "--re-weight", d.re_weight),
        announcement_weight: flag(args, "--announcement-weight", d.announcement_weight),
        hand_kontra_weight: flag(args, "--hand-kontra-weight", d.hand_kontra_weight),
        null_kontra_weight: flag(args, "--null-kontra-weight", d.null_kontra_weight),
        hand_announcement_weight: flag(
            args,
            "--hand-announcement-weight",
            d.hand_announcement_weight,
        ),
        schneider_weight: flag(args, "--schneider-weight", d.schneider_weight),
        schwarz_weight: flag(args, "--schwarz-weight", d.schwarz_weight),
        ouvert_weight: flag(args, "--ouvert-weight", d.ouvert_weight),
        hidden: flag(args, "--hidden", d.hidden),
        layers: flag(args, "--layers", d.layers),
        batch: flag(args, "--batch", d.batch),
        learning_rate: flag(args, "--lr", d.learning_rate),
        epochs: flag(args, "--epochs", d.epochs),
        value_weight: flag(args, "--value-weight", d.value_weight),
        value_mix: flag(args, "--value-mix", d.value_mix),
        soft_weight: flag(args, "--soft-weight", d.soft_weight),
        soft_temperature: flag(args, "--soft-temperature", d.soft_temperature),
        score_weight: flag(args, "--score-weight", d.score_weight),
        win_weight: flag(args, "--win-weight", d.win_weight),
        belief_weight: flag(args, "--belief-weight", d.belief_weight),
        seed: flag(args, "--seed", d.seed),
        start: match text_flag(args, "--start", "") {
            "" => None,
            path => Some(nn_train::train::StartModel::new(
                std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}")),
            )),
        },
        self_label: match text_flag(args, "--self-label", "") {
            "" => None,
            dir => Some(dir.to_string()),
        },
        plateau: args.iter().any(|a| a == "--patience").then(|| Plateau {
            patience: flag(args, "--patience", 2),
            decay: flag(args, "--lr-decay", 0.1),
            decays: flag(args, "--lr-decays", 1),
        }),
    };
    let queue = text_flag(args, "--queue", "");
    let options = TrainOptions {
        minutes: flag(args, "--minutes", 60.0),
        budget: flag(args, "--data-on-device", 0.0),
        // Read now: the tree may change while a long run trains.
        commit: engine_commit(),
    };
    let start = Instant::now();
    let beliefs = hyper.belief_weight > 0.0;
    let cache = text_flag(args, "--cache", "");
    let (data, from) = if cache.is_empty() {
        let data = load_with(&dirs, &hyper, beliefs).expect("load training data");
        (data, "runs")
    } else {
        use nn_train::cache::{CacheUse, load_cached};
        let (data, used) = load_cached(&dirs, &hyper, beliefs, std::path::Path::new(cache))
            .expect("load training data");
        (
            data,
            match used {
                CacheUse::Hit => "cache",
                CacheUse::Written => "runs, cache written",
            },
        )
    };
    println!(
        "examples: {} train, {} validation, {} test ({:.0} s to load from {from})",
        data.train.rows(),
        data.validation.rows(),
        data.test.rows(),
        start.elapsed().as_secs_f64()
    );
    if queue.is_empty() {
        let kind = text_flag(args, "--device", "cpu");
        train_one(&out, hyper, &data, kind, &options, &mut std::io::stdout());
        return;
    }
    // Queue: the data is loaded once and shared by one thread per device
    // (`--workers cpu,vulkan:discrete`); each takes the next network when
    // it is free (several `cpu` workers use several cores). A network
    // trains in OUT_DIR/<L>x<H> (-2, -3... when repeated) with its log in
    // train.log there; finished ones (model.gcnn present) are skipped,
    // interrupted ones resume from their checkpoint.
    let jobs: std::collections::VecDeque<_> = queue_jobs(queue).into();
    let jobs = std::sync::Mutex::new(jobs);
    let workers = text_flag(args, "--workers", "cpu");
    std::thread::scope(|scope| {
        for kind in workers.split(',') {
            let (jobs, data, options, out, hyper) = (&jobs, &data, &options, &out, &hyper);
            scope.spawn(move || {
                let (spec, kind) = worker_spec(kind);
                loop {
                    let mut queue = jobs.lock().expect("queue lock");
                    let next = if spec.last {
                        queue.pop_back()
                    } else {
                        queue.pop_front()
                    };
                    drop(queue);
                    let Some((layers, hidden, name)) = next else {
                        break;
                    };
                    let dir = out.join(&name);
                    if dir.join("model.gcnn").exists() {
                        println!("{kind}: {name} already trained, skipped");
                        continue;
                    }
                    std::fs::create_dir_all(&dir).expect("create job directory");
                    let mut log = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(dir.join("train.log"))
                        .expect("open train.log");
                    println!("{kind}: {name} started ({})", dir.display());
                    let began = Instant::now();
                    let job = nn_train::train::Hyper {
                        layers,
                        hidden,
                        ..hyper.clone()
                    };
                    train_one(&dir, job, data, kind, options, &mut log);
                    println!(
                        "{kind}: {name} finished ({:.1} h)",
                        began.elapsed().as_secs_f64() / 3600.0
                    );
                    if spec.once {
                        break;
                    }
                }
            });
        }
    });
}

/// How a queue worker takes networks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct WorkerSpec {
    /// From the end of the queue (`last:`), so a fast device can work
    /// through the largest networks of a list sorted by cost while the
    /// others start at the front.
    last: bool,
    /// Trains one network, then stops (`once:`), so a slow device does
    /// not pick up a large network late in the queue.
    once: bool,
}

/// The prefixes and device of a `--workers` item, e.g.
/// `once:last:vulkan:discrete`.
fn worker_spec(item: &str) -> (WorkerSpec, &str) {
    let mut spec = WorkerSpec::default();
    let mut rest = item;
    loop {
        if let Some(r) = rest.strip_prefix("last:") {
            spec.last = true;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("once:") {
            spec.once = true;
            rest = r;
        } else {
            return (spec, rest);
        }
    }
}

/// Settings of `train` shared by every network of a queue.
struct TrainOptions {
    /// Wall-time cap per network in minutes.
    minutes: f64,
    /// `--data-on-device` budget in GB (0: batches from RAM).
    budget: f64,
    /// Engine commit for the manifest.
    commit: String,
}

/// Trains one network on `data` on the device `kind` into `out`, writing
/// the progress to `log`.
fn train_one(
    out: &std::path::Path,
    hyper: nn_train::train::Hyper,
    data: &nn_train::train::Data,
    kind: &str,
    options: &TrainOptions,
    log: &mut dyn std::io::Write,
) {
    use nn_train::resident::ResidentRows;
    use nn_train::train::{
        Recipe, TRAIN_FORMAT, TrainLimits, TrainManifest, TrainStop, evaluate_with, hex_hash,
        read_model, train_with,
    };
    // Lines go to stdout or a log file; a full disk must not stop training.
    let mut say = |line: String| {
        let _ = writeln!(log, "{line}");
        let _ = log.flush();
    };
    let start = Instant::now();
    let plain = device(kind);
    say(format!("device: {}", device_name(&plain, kind)));
    let autodiff = plain.autodiff();
    // Optional: the training split's feature rows in device memory, if
    // they fit the budget in GB; otherwise batches come from RAM.
    let budget = options.budget;
    let inputs = NetShape::current(hyper.hidden).inputs;
    let need = ResidentRows::bytes(&data.train.features, inputs);
    let resident = if budget <= 0.0 {
        None
    } else if need as f64 > budget * 1e9 {
        say(format!(
            "data on device: {:.1} GB needed, budget {budget:.1} GB; batches come from RAM",
            need as f64 / 1e9
        ));
        None
    } else {
        let began = Instant::now();
        let r = ResidentRows::upload(&data.train.features, inputs, &autodiff);
        say(format!(
            "data on device: {:.1} GB of training rows uploaded ({:.0} s)",
            need as f64 / 1e9,
            began.elapsed().as_secs_f64()
        ));
        Some(r)
    };
    let recipe = Recipe {
        train_format: TRAIN_FORMAT,
        encoder_version: ENCODER_VERSION,
        phases: hyper.phases().bits(),
        data: data.sources.clone(),
        hyper: hyper.clone(),
    };
    say(format!("hyperparameters: {hyper:?}"));
    let limits = TrainLimits {
        wall_time: std::time::Duration::from_secs_f64(options.minutes * 60.0),
    };
    let trained = train_with(
        out,
        &recipe,
        data,
        resident.as_ref(),
        &autodiff,
        limits,
        |log| {
            say(format!(
                "epoch {:3}: lr {:.1e}, train loss {:.4}, validation loss {:.4}, policy {:.4}, \
                 agreement {:.2} %, value RMSE {:.1}, score RMSE {:.1}, win loss {:.4}, \
                 score agreement {:.2} %, belief {:.3} bits, {:.0} s",
                log.epoch,
                log.learning_rate,
                log.train_loss,
                log.validation.loss,
                log.validation.policy_loss,
                100.0 * log.validation.agreement,
                log.validation.value_rmse,
                log.validation.score_rmse,
                log.validation.win_loss,
                100.0 * log.validation.score_agreement,
                log.validation.belief_bits,
                log.seconds
            ));
            true
        },
    )
    .expect("train");
    drop(resident);
    let (net, head) = read_model(&trained.model, trained.belief.as_deref()).expect("read model");
    let metrics = |examples| evaluate_with(&net, head.as_ref(), examples, &hyper);
    let manifest = TrainManifest {
        recipe,
        engine_commit: options.commit.clone(),
        device: kind.to_string(),
        coverage: data.coverage.clone(),
        logs: trained.state.logs.clone(),
        best_epoch: trained.state.best_epoch,
        train: metrics(&data.train),
        validation: metrics(&data.validation),
        test: metrics(&data.test),
        model_bytes: trained.model.len(),
        model_sha256: hex_hash(&trained.model),
        stop: match trained.stop {
            TrainStop::Finished => "finished",
            TrainStop::WallTime => "wall-time",
            TrainStop::Stopped => "stopped",
            TrainStop::Plateau => "plateau",
        }
        .to_string(),
    };
    if let Some(belief) = &trained.belief {
        std::fs::write(out.join("belief.bpk"), belief).expect("write belief head");
    }
    let mut json = serde_json::to_vec_pretty(&manifest).expect("manifest serialises");
    json.push(b'\n');
    std::fs::write(out.join("train.json"), json).expect("write train.json");
    // Last: a queue treats a directory with model.gcnn as finished.
    std::fs::write(out.join("model.gcnn"), &trained.model).expect("write model");
    say(format!(
        "best epoch {} of {}; stop: {}",
        manifest.best_epoch,
        manifest.logs.len(),
        manifest.stop
    ));
    for (name, m) in [
        ("train", manifest.train),
        ("validation", manifest.validation),
        ("test", manifest.test),
    ] {
        say(format!(
            "{name}: {} examples, loss {:.4}, policy {:.4}, agreement {:.2} %, value RMSE {:.1}, \
             score RMSE {:.1}, win loss {:.4}, score agreement {:.2} %",
            m.examples,
            m.loss,
            m.policy_loss,
            100.0 * m.agreement,
            m.value_rmse,
            m.score_rmse,
            m.win_loss,
            100.0 * m.score_agreement
        ));
    }
    say(format!(
        "wrote {} ({} bytes, sha256 {}), train.json; {:.0} s",
        out.join("model.gcnn").display(),
        manifest.model_bytes,
        manifest.model_sha256,
        start.elapsed().as_secs_f64()
    ));
}

fn evaluate(args: &[String]) {
    use nn_train::train::{Hyper, evaluate_model, load};
    let model = std::fs::read(args.first().expect("evaluate MODEL DATA_DIR...")).expect("model");
    let dirs: Vec<std::path::PathBuf> = args[1..].iter().map(std::path::PathBuf::from).collect();
    assert!(!dirs.is_empty(), "evaluate needs at least one DATA_DIR");
    let header = skat_nn::read_header(&model).expect("model header");
    let hyper = Hyper {
        all_phases: header.phases == skat_nn::Phases::ALL,
        ..Hyper::default()
    };
    let data = load(&dirs, &hyper).expect("load data");
    let report = |name: &str, examples: &nn_train::train::Examples| {
        let m = evaluate_model(&model, examples, &hyper).expect("evaluate");
        println!(
            "{name}: {} examples, policy {:.4}, agreement {:.2} %, value RMSE {:.1}, \
             score RMSE {:.1}, win loss {:.4}, score agreement {:.2} %",
            m.examples,
            m.policy_loss,
            100.0 * m.agreement,
            m.value_rmse,
            m.score_rmse,
            m.win_loss,
            100.0 * m.score_agreement
        );
    };
    for (name, examples) in [
        ("train", &data.train),
        ("validation", &data.validation),
        ("test", &data.test),
    ] {
        report(name, examples);
    }
    if hyper.all_phases {
        use nn_train::train::{DecisionPhase, PREPLAY_CATEGORIES, phase_agreement, read_model};
        let (net, _) = read_model(&model, None).expect("model");
        for (name, examples) in [("validation", &data.validation), ("test", &data.test)] {
            let (phases, categories) = phase_agreement(&net, examples);
            for (phase, (rows, agree)) in DecisionPhase::ALL.iter().zip(phases) {
                println!(
                    "  {name} {}: {agree}/{rows} agree ({:.2} %)",
                    phase.name(),
                    100.0 * agree as f64 / rows.max(1) as f64
                );
            }
            for (category, (teacher, predicted, both, available, exact)) in
                PREPLAY_CATEGORIES.iter().zip(categories)
            {
                println!(
                    "  {name} {category}: teacher {teacher}, model {predicted}, both {both}, available {available}, exact {exact}"
                );
            }
        }
    }
    // Origin of the test examples: who played the acting seat and the
    // card-play roles (labels are always the teacher's).
    let test = &data.test;
    if test.roles.iter().any(|r| r.weak() > 0) {
        use nn_train::selfplay::Player;
        for player in Player::ALL {
            let part = test.select(|r| test.player[r] == player);
            if part.rows() > 0 {
                report(&format!("  test, {player:?} seat"), &part);
            }
        }
        let lineups: std::collections::BTreeSet<_> = test.roles.iter().copied().collect();
        for roles in lineups {
            let part = test.select(|r| test.roles[r] == roles);
            if part.rows() > 0 {
                report(&format!("  test, roles {}", roles.label()), &part);
            }
        }
    }
}

/// Manifest of a self-play run, written as `rl.json`.
#[derive(serde::Serialize)]
struct RlManifest<'a> {
    recipe: &'a nn_train::rl::RlRecipe,
    trainer_commit: String,
    logs: &'a [nn_train::rl::IterationLog],
    snapshots: &'a [nn_train::rl::Snapshot],
    stop: nn_train::rl::RlStop,
    model_bytes: usize,
    model_sha256: String,
}

fn rl(args: &[String]) {
    use nn_train::rl::{RlHyper, RlLimits, parse_mixed, parse_pool, recipe, run};
    use std::num::NonZeroUsize;

    let out = std::path::PathBuf::from(args.first().expect("rl OUT_DIR --start MODEL [flags]"));
    let start_path = text_flag(args, "--start", "assets/models/card-play.gcnn");
    let start = std::fs::read(start_path).unwrap_or_else(|e| panic!("{start_path}: {e}"));
    let d = RlHyper::default();
    let hyper = RlHyper {
        games: flag(args, "--games", d.games),
        batch: flag(args, "--batch", d.batch),
        passes: flag(args, "--passes", d.passes),
        learning_rate: flag(args, "--lr", d.learning_rate),
        clip: flag(args, "--clip", d.clip),
        value_weight: flag(args, "--value-weight", d.value_weight),
        score_weight: flag(args, "--score-weight", d.score_weight),
        win_weight: flag(args, "--win-weight", d.win_weight),
        entropy_weight: flag(args, "--entropy-weight", d.entropy_weight),
        reference_weight: flag(args, "--reference-weight", d.reference_weight),
        snapshot_every: flag(args, "--snapshot-every", d.snapshot_every),
        pool_snapshots: flag(args, "--pool-snapshots", d.pool_snapshots),
        pool: match args.iter().position(|a| a == "--pool") {
            Some(i) => parse_pool(args.get(i + 1).expect("--pool needs a value"))
                .unwrap_or_else(|e| panic!("--pool: {e}")),
            None => d.pool,
        },
        mixed: parse_mixed(text_flag(args, "--mixed", ""))
            .unwrap_or_else(|e| panic!("--mixed: {e}")),
        seed: flag(args, "--seed", d.seed),
    };
    let all = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let cpus = NonZeroUsize::new(flag(args, "--cpus", all)).expect("--cpus > 0");
    let limits = RlLimits {
        wall_time: std::time::Duration::from_secs_f64(flag(args, "--minutes", 30.0) * 60.0),
        iterations: flag(args, "--iterations", usize::MAX),
        cpus,
        workers: NonZeroUsize::new(flag(args, "--workers", cpus.get())).expect("--workers > 0"),
    };
    let recipe = recipe(&start, hyper).expect("start model");
    // Read now: the tree may change while a long run trains.
    let commit = engine_commit();
    let stop_file = out.join("STOP");
    std::fs::create_dir_all(&out).expect("create OUT_DIR");
    let _ = std::fs::remove_file(&stop_file);
    println!("recipe: {recipe:?}");
    println!(
        "budget: {} CPUs, {} parallel games x {} analysis threads; stop with `touch {}`",
        limits.cpus,
        limits.workers,
        (limits.cpus.get() / limits.workers).max(1),
        stop_file.display()
    );
    let result = run(
        &out,
        &recipe,
        &start,
        &Device::flex().autodiff(),
        limits,
        |log| {
            let pool: Vec<String> = log
                .pool
                .iter()
                .map(|(k, l)| (k.name().to_string(), l))
                .chain(log.tables.iter().map(|(n, l)| (n.clone(), l)))
                .map(|(n, l)| format!("{n} {:+.1} ({})", l.difference(), l.games))
                .collect();
            println!(
                "iteration {:5}: {} decisions, reward {:+.1}, vs pool [{}], value RMSE {:.1}, \
                 entropy {:.3}, KL(ref) {:.4}, clipped {:.1} %, play {:.0} s, update {:.0} s",
                log.iteration,
                log.decisions,
                log.mean_reward,
                pool.join(", "),
                log.value_rmse,
                log.entropy,
                log.reference_kl,
                100.0 * log.clipped,
                log.play_seconds,
                log.update_seconds
            );
            !stop_file.exists()
        },
    )
    .expect("self-play run");
    let manifest = RlManifest {
        recipe: &recipe,
        trainer_commit: commit,
        logs: &result.state.logs,
        snapshots: &result.state.snapshots,
        stop: result.stop,
        model_bytes: result.model.len(),
        model_sha256: nn_train::train::hex_hash(&result.model),
    };
    std::fs::write(out.join("model.gcnn"), &result.model).expect("write model");
    let mut json = serde_json::to_vec_pretty(&manifest).expect("manifest");
    json.push(b'\n');
    std::fs::write(out.join("rl.json"), json).expect("write rl.json");
    println!(
        "stopped ({:?}) after {} iterations; wrote {} and rl.json",
        result.stop,
        result.state.logs.len(),
        out.join("model.gcnn").display()
    );
}

/// Manifest of a whole-game run, written as `whole.json`.
#[derive(serde::Serialize)]
struct WholeManifest<'a> {
    recipe: &'a nn_train::whole::WholeRecipe,
    trainer_commit: String,
    logs: &'a [nn_train::whole::WholeLog],
    snapshots: &'a [nn_train::whole::WholeSnapshot],
    stop: nn_train::rl::RlStop,
    model_bytes: usize,
    model_sha256: String,
}

/// Diagnose the whole-game model's Null declarations on suitable deals.
fn null_diagnose(args: &[String]) {
    let path = args
        .first()
        .expect("null-diagnose MODEL [--deals N] [--seed N] [--max-risks N] [--cpus N]");
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let deals = flag(args, "--deals", 200);
    assert!(deals > 0, "--deals must be positive");
    let d = nn_train::null_diag::diagnose_file(
        &bytes,
        deals,
        flag(args, "--seed", 753),
        flag(args, "--max-risks", 1),
        flag(
            args,
            "--cpus",
            std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
        ),
    )
    .expect("diagnosis");
    println!("{d:#?}");
    println!(
        "Null declarations: {}/{} ({:.1} %), Ouvert {}; forced Null won {}/{} ({:.1} %)",
        d.free_null,
        d.declared,
        100.0 * d.null_share(),
        d.free_ouvert,
        d.forced_won,
        d.forced_games,
        100.0 * d.forced_win_rate()
    );
    println!(
        "Null games the model declared itself won {}/{}",
        d.free_null_won, d.free_null
    );
    println!(
        "Forced Null played greedily won {}/{}",
        d.greedy_won, d.forced_games
    );
    println!(
        "Mean Null mass {:.4}; sampled choice {:.4}; best other {:.4}",
        d.mean_null_mass, d.mean_chosen_probability, d.mean_best_other_probability
    );
}

/// Writes MODEL with NULL_MODEL's network as its Null card-play tower.
fn graft_null_cmd(args: &[String]) {
    let [model, expert, out] = args else {
        panic!("graft-null MODEL NULL_MODEL OUT");
    };
    let read = |p: &String| std::fs::read(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let bytes = nn_train::whole::graft_null(&read(model), &read(expert)).expect("graft");
    std::fs::write(out, &bytes).unwrap_or_else(|e| panic!("{out}: {e}"));
    println!(
        "wrote {out} ({} bytes, sha256 {})",
        bytes.len(),
        sha256(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
}

/// A Strong gauntlet of a finished whole-game model on a chosen number of deals.
fn gauntlet_cmd(args: &[String]) {
    use nn_train::rl::RlLimits;
    use std::num::NonZeroUsize;

    let path = args
        .first()
        .expect("gauntlet MODEL [--games N] [--seed N] [--null-filter] [--cpus N]");
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let games = flag(args, "--games", 120);
    assert!(games > 0, "--games must be positive");
    let all = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let cpus = NonZeroUsize::new(flag(args, "--cpus", all)).expect("--cpus > 0");
    let limits = RlLimits {
        wall_time: std::time::Duration::MAX / 2,
        iterations: usize::MAX,
        cpus,
        workers: cpus,
    };
    let g = nn_train::whole::gauntlet_model(
        &bytes,
        games,
        flag(args, "--seed", 7272),
        args.iter().any(|a| a == "--null-filter"),
        &limits,
    )
    .expect("gauntlet");
    println!("{g:#?}");
    println!(
        "gauntlet: {:+.1} points per seat-game over {} seat-games ({} games, Strong {:+.1}), \
         {} thrown in, Null {} Ouvert {} of {} declared",
        g.mean_points,
        g.seat_games,
        g.games,
        g.opponent_mean_points,
        g.thrown_in,
        g.contracts.null,
        g.contracts.ouvert,
        g.contracts.declared
    );
}

fn whole(args: &[String]) {
    use nn_train::rl::{RlLimits, parse_pool};
    use nn_train::whole::{WholeHyper, recipe, run};
    use std::num::NonZeroUsize;

    let out =
        std::path::PathBuf::from(args.first().expect("whole OUT_DIR [--start MODEL] [flags]"));
    let start_path = text_flag(args, "--start", "assets/models/card-play.gcnn");
    let start = std::fs::read(start_path).unwrap_or_else(|e| panic!("{start_path}: {e}"));
    let d = WholeHyper::default();
    let floor = flag(
        args,
        "--declaration-entropy-floor",
        d.declaration_entropy_floor,
    );
    let gauntlet_every = flag(args, "--gauntlet-every", d.gauntlet_every);
    let hyper = WholeHyper {
        games: flag(args, "--games", d.games),
        batch: flag(args, "--batch", d.batch),
        passes: flag(args, "--passes", d.passes),
        learning_rate: flag(args, "--lr", d.learning_rate),
        clip: flag(args, "--clip", d.clip),
        value_weight: flag(args, "--value-weight", d.value_weight),
        score_weight: flag(args, "--score-weight", d.score_weight),
        win_weight: flag(args, "--win-weight", d.win_weight),
        entropy_weight: flag(args, "--entropy-weight", d.entropy_weight),
        preplay_entropy_weight: flag(args, "--preplay-entropy-weight", d.preplay_entropy_weight),
        anchor_weight: flag(args, "--anchor-weight", d.anchor_weight),
        anchor_decay: flag(args, "--anchor-decay", d.anchor_decay),
        reference_weight: flag(args, "--reference-weight", d.reference_weight),
        snapshot_every: flag(args, "--snapshot-every", d.snapshot_every),
        pool_snapshots: flag(args, "--pool-snapshots", d.pool_snapshots),
        pool: match args.iter().position(|a| a == "--pool") {
            Some(i) => parse_pool(args.get(i + 1).expect("--pool needs a value"))
                .unwrap_or_else(|e| panic!("--pool: {e}")),
            None => d.pool,
        },
        sparse_share: flag(args, "--sparse-share", d.sparse_share),
        contract_norm: args.iter().any(|a| a == "--contract-norm"),
        declaration_entropy_floor: floor,
        declaration_floor_weight: flag(
            args,
            "--declaration-floor-weight",
            if floor > 0.0 {
                1.0
            } else {
                d.declaration_floor_weight
            },
        ),
        null_anchor: flag(args, "--null-anchor", d.null_anchor),
        null_card_anchor: flag(args, "--null-card-anchor", d.null_card_anchor),
        null_bid_anchor: flag(args, "--null-bid-anchor", d.null_bid_anchor),
        null_deal_share: flag(args, "--null-deal-share", d.null_deal_share),
        null_free_bid: args.iter().any(|a| a == "--null-free-bid"),
        null_plan: args.iter().any(|a| a == "--null-plan"),
        null_card_epochs: flag(args, "--null-card-epochs", d.null_card_epochs),
        null_warm_games: flag(args, "--null-warm-games", d.null_warm_games),
        null_card_lr_scale: flag(args, "--null-card-lr-scale", d.null_card_lr_scale),
        null_card_protect: args.iter().any(|a| a == "--null-card-protect"),
        null_filter: args.iter().any(|a| a == "--null-filter"),
        gauntlet_every,
        gauntlet_games: flag(
            args,
            "--gauntlet-games",
            if gauntlet_every > 0 {
                12
            } else {
                d.gauntlet_games
            },
        ),
        seed: flag(args, "--seed", d.seed),
    };
    let all = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let cpus = NonZeroUsize::new(flag(args, "--cpus", all)).expect("--cpus > 0");
    let limits = RlLimits {
        wall_time: std::time::Duration::from_secs_f64(flag(args, "--minutes", 30.0) * 60.0),
        iterations: flag(args, "--iterations", usize::MAX),
        cpus,
        workers: NonZeroUsize::new(flag(args, "--workers", cpus.get())).expect("--workers > 0"),
    };
    let recipe = recipe(&start, hyper).expect("start model");
    let commit = engine_commit();
    let stop_file = out.join("STOP");
    std::fs::create_dir_all(&out).expect("create OUT_DIR");
    let _ = std::fs::remove_file(&stop_file);
    println!("recipe: {recipe:?}");
    println!(
        "budget: {} CPUs, {} parallel games x {} analysis threads; stop with `touch {}`",
        limits.cpus,
        limits.workers,
        (limits.cpus.get() / limits.workers).max(1),
        stop_file.display()
    );
    let result = run(
        &out,
        &recipe,
        &start,
        &Device::flex().autodiff(),
        limits,
        |log| {
            let pool: Vec<String> = log
                .pool
                .iter()
                .map(|(k, l)| format!("{} {:+.1} ({})", k.name(), l.difference(), l.games))
                .collect();
            let c = &log.contracts;
            let share = |n: usize| 100.0 * n as f64 / c.declared.max(1) as f64;
            let entropy: Vec<String> = log
                .kinds
                .iter()
                .map(|k| format!("{} {:.2}", k.kind, k.entropy))
                .collect();
            if let Some(g) = &log.gauntlet {
                println!(
                    "gauntlet {:5}: vs Strong {:+.1} points per seat-game ({} games, Strong {:+.1}), \
                     declared {} (null {}, hand {}, ouvert {}, won {})",
                    log.iteration,
                    g.mean_points,
                    g.games,
                    g.opponent_mean_points,
                    g.contracts.declared,
                    g.contracts.null,
                    g.contracts.hand,
                    g.contracts.ouvert,
                    g.contracts.won
                );
            }
            println!(
                "iteration {:5}: {} decisions, {} thrown in, points {:+.1}, pass {:.0} % of {} \
                 bids, declared {} (suit {}, grand {}, null {:.0} %, hand {:.0} %, ouvert {:.0} %, \
                 won {}), kontra {}/{}, vs pool [{}], entropy [{}], value RMSE {:.1}, \
                 anchor CE {:.3}, KL(ref) {:.4}, clipped {:.1} %, play {:.0} s, update {:.0} s",
                log.iteration,
                log.decisions,
                log.thrown_in,
                log.mean_points,
                100.0 * log.pass_rate(),
                log.bid_decisions,
                c.declared,
                c.farbe,
                c.grand,
                share(c.null),
                share(c.hand),
                share(c.ouvert),
                c.won,
                log.kontra_said,
                log.kontra_decisions,
                pool.join(", "),
                entropy.join(", "),
                log.value_rmse,
                log.anchor_ce,
                log.reference_kl,
                100.0 * log.clipped,
                log.play_seconds,
                log.update_seconds
            );
            !stop_file.exists()
        },
    )
    .expect("whole-game run");
    let manifest = WholeManifest {
        recipe: &recipe,
        trainer_commit: commit,
        logs: &result.state.logs,
        snapshots: &result.state.snapshots,
        stop: result.stop,
        model_bytes: result.model.len(),
        model_sha256: nn_train::train::hex_hash(&result.model),
    };
    let mut json = serde_json::to_vec_pretty(&manifest).expect("manifest");
    json.push(b'\n');
    std::fs::write(out.join("whole.json"), json).expect("write whole.json");
    println!(
        "stopped ({:?}) after {} iterations; wrote {} and whole.json",
        result.stop,
        result.state.logs.len(),
        out.join("model.gcnn").display()
    );
}

fn probe(args: &[String]) {
    use nn_train::probe::{ProbeConfig, probe};
    use nn_train::selfplay::Split;
    let model = std::fs::read(args.first().expect("probe MODEL DATA_DIR...")).expect("read model");
    let dirs: Vec<std::path::PathBuf> = args[1..]
        .iter()
        .take_while(|a| !a.starts_with("--"))
        .map(std::path::PathBuf::from)
        .collect();
    assert!(!dirs.is_empty(), "probe needs at least one DATA_DIR");
    let belief = match text_flag(args, "--belief", "") {
        "" => None,
        path => Some(std::fs::read(path).expect("read belief head")),
    };
    let (net, head) =
        nn_train::train::read_model(&model, belief.as_deref()).expect("read model and head");
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let config = ProbeConfig {
        rows: flag(args, "--rows", 20_000),
        samples: flag(args, "--samples", 256),
        seed: flag(args, "--seed", 0),
        threads: flag(args, "--threads", threads),
        split: Split::Validation,
    };
    let start = Instant::now();
    let r = probe(&net, head.as_ref(), &dirs, config).expect("probe");
    println!(
        "{} rows from {} validation deals, {} inputs ({} views the sampler rejects), {:.0} s",
        r.rows,
        r.deals,
        r.inputs,
        r.inconsistent,
        start.elapsed().as_secs_f64()
    );
    println!("value residual ICC (rows, groups, RMSE, ICC, effective rows):");
    for (name, i) in [
        ("final points by (deal, seat)", r.label.final_by_seat),
        ("final points by deal", r.label.final_by_deal),
        ("chosen option by (deal, seat)", r.label.option_by_seat),
    ] {
        println!(
            "  {name:32} {:7} {:6} {:6.1} {:6.3} {:9.0}",
            i.rows, i.groups, i.rmse, i.icc, i.effective_rows
        );
    }
    println!(
        "policy loss {:.4}, agreement {:.2} %; by completed tricks: {}",
        r.base.policy_loss,
        100.0 * r.base.agreement,
        r.base
            .loss_by_trick
            .iter()
            .map(|l| format!("{l:.3}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!("zeroed block: Δ policy loss, Δ agreement (points), Δ loss by completed tricks");
    let mut blocks = r.blocks.clone();
    blocks.sort_by(|a, b| b.policy_loss_delta.total_cmp(&a.policy_loss_delta));
    for b in &blocks {
        println!(
            "  {:16} {:+.4} {:+6.2}  {}",
            b.block,
            b.policy_loss_delta,
            100.0 * b.agreement_delta,
            b.loss_delta_by_trick
                .iter()
                .map(|l| format!("{l:+.3}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    println!("hidden-card bits per card: tricks, cards, constraints, + bidding, head");
    for b in &r.belief {
        let label = if b.tricks == 10 {
            "all".to_string()
        } else {
            b.tricks.to_string()
        };
        println!(
            "  {label:>3} {:7} {:.3} {:.3} {:.3}",
            b.hidden, b.uniform_bits, b.evidence_bits, b.head_bits
        );
    }
    if let Some(path) = args
        .iter()
        .position(|a| a == "--json")
        .and_then(|i| args.get(i + 1))
    {
        let mut json = serde_json::to_vec_pretty(&r).expect("report serialises");
        json.push(b'\n');
        std::fs::write(path, json).expect("write report");
        println!("wrote {path}");
    }
}

/// `outcome-druecken OUT.jsonl [--deals N] [--first-deal N] [--samples N]
/// [--seed N] [--model FILE] [--holdout-seed N]`: labels the declarer's Drücken decisions of
/// Classic Easy table games with outcome means against frozen Easy players
/// (#74 step 2), writes one JSON row per decision and prints how Easy,
/// Strong and the optional model score on those labels.
fn outcome_druecken(args: &[String]) {
    use skat_ai::outcome::compare_discards;
    use skat_ai::{NeuralOpponent, Player};
    let out = args.first().expect("outcome-druecken OUT.jsonl");
    let flag = |name: &str| args.iter().position(|a| a == name).map(|i| i + 1);
    let num = |name: &str, default: u64| flag(name).map_or(default, |i| arg(args, i, default));
    let (deals, first, seed) = (
        num("--deals", 200),
        num("--first-deal", 0),
        num("--seed", 0),
    );
    let samples = u32::try_from(num("--samples", 8)).expect("--samples");
    assert!(samples > 0, "--samples must be positive");
    let easy = [0, 1, 2].map(|s| Opponent::rules_declaring(Level::Easy, s));
    let frozen = [&easy[0] as &dyn Player, &easy[1], &easy[2]];
    let rows = skat_ai::outcome::discard_dataset(&easy[0], frozen, first, deals, samples, seed);
    let fresh = if let Some(i) = flag("--holdout-seed") {
        let holdout_seed = arg(args, i, seed);
        assert_ne!(
            holdout_seed, seed,
            "holdout seed must differ from label seed"
        );
        let fresh = skat_ai::outcome::discard_dataset(
            &easy[0],
            frozen,
            first,
            deals,
            samples,
            holdout_seed,
        );
        match skat_ai::outcome::holdout_best(&rows, &fresh) {
            Some((n, mean)) => println!("selected best, fresh samples: {n} rows mean {mean:.2}"),
            None => println!("selected best, fresh samples: no matching rows"),
        }
        Some(fresh)
    } else {
        None
    };
    let mut text = String::new();
    for row in &rows {
        text += &serde_json::to_string(row).expect("serialise row");
        text.push('\n');
    }
    std::fs::write(out, text).expect("write dataset");
    println!(
        "{} Drücken rows from {deals} deals ({samples} samples each) -> {out}",
        rows.len()
    );
    let strong = Opponent::rules_declaring(Level::Strong, 0);
    let mut players: Vec<(String, Box<dyn Player>)> = vec![
        ("easy".into(), Box::new(easy[0])),
        ("strong".into(), Box::new(strong)),
    ];
    if let Some(path) = flag("--model").and_then(|i| args.get(i)) {
        let bytes = std::fs::read(path).expect("read model");
        let model = skat_nn::NeuralModel::load(&bytes, &skat_nn::sha256(&bytes))
            .unwrap_or_else(|e| panic!("{path}: {e:?}"));
        let neural = NeuralOpponent::new(
            Ok(std::sync::Arc::new(model)),
            Opponent::rules_declaring(Level::Easy, 0),
        );
        players.push(("model".into(), Box::new(neural)));
    }
    // Labels are means of few games: pairs within 0.5 point count as ties.
    for (name, player) in &players {
        let c = compare_discards(&rows, player.as_ref(), 0.5);
        println!(
            "{name}: rows {} chosen {:.2} best {:.2} regret {:.2} within-0.5 {:.3}",
            c.rows,
            c.mean_chosen,
            c.mean_best,
            c.mean_best - c.mean_chosen,
            c.best_share
        );
        if let Some(fresh) = &fresh {
            let c = compare_discards(fresh, player.as_ref(), 0.5);
            println!(
                "{name}, fresh samples: rows {} chosen {:.2}",
                c.rows, c.mean_chosen
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("generate") => generate(&args[1..]),
        Some("train") => train(&args[1..]),
        Some("evaluate") => evaluate(&args[1..]),
        Some("rl") => rl(&args[1..]),
        Some("whole") => whole(&args[1..]),
        Some("null-diagnose") => null_diagnose(&args[1..]),
        Some("gauntlet") => gauntlet_cmd(&args[1..]),
        Some("graft-null") => graft_null_cmd(&args[1..]),
        Some("probe") => probe(&args[1..]),
        Some("verify") => {
            let dir = args.get(1).expect("verify DIR");
            match nn_train::shards::verify(std::path::Path::new(dir)) {
                Ok(v) => println!(
                    "{} complete shards ({} records), {} incomplete",
                    v.complete, v.records, v.incomplete
                ),
                Err(e) => {
                    eprintln!("{dir}: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("outcome-druecken") => outcome_druecken(&args[1..]),
        Some("verify-outcome-druecken") => {
            use std::io::BufRead;
            let path = args.get(1).expect("verify-outcome-druecken FILE");
            let file = std::fs::File::open(path).expect("open dataset");
            let mut deals = std::collections::HashSet::new();
            for (i, line) in std::io::BufReader::new(file).lines().enumerate() {
                let line = line.expect("read dataset");
                let row: skat_ai::outcome::DrueckenRow = serde_json::from_str(&line)
                    .unwrap_or_else(|e| panic!("{path}: line {}: {e}", i + 1));
                assert!(
                    skat_ai::outcome::valid_druecken_row(&row),
                    "{path}: invalid row at line {}",
                    i + 1
                );
                assert!(
                    deals.insert(row.deal),
                    "{path}: duplicate deal at line {}",
                    i + 1
                );
            }
            assert!(!deals.is_empty(), "{path}: empty dataset");
            println!("{} structurally valid Drücken rows", deals.len());
        }
        Some("validate-labels") => {
            let dir = args.get(1).expect("validate-labels DIR");
            match nn_train::shards::validate_labels(std::path::Path::new(dir)) {
                Ok(r) => {
                    println!("incomplete shards left out: {}", r.incomplete_shards);
                    for (kind, (n, same, differ)) in &r.kinds {
                        println!("{kind:?}: {n} labels, {same} equal to the rule, {differ} differ");
                    }
                    for (category, (chosen, available)) in
                        nn_train::train::PREPLAY_CATEGORIES.iter().zip(r.categories)
                    {
                        println!("{category}: teacher {chosen}, available {available}");
                    }
                    for (split, counts) in ["train", "validation", "test"]
                        .into_iter()
                        .zip(r.categories_by_split)
                    {
                        for (category, (chosen, available)) in
                            nn_train::train::PREPLAY_CATEGORIES.iter().zip(counts)
                        {
                            println!("{split} {category}: teacher {chosen}, available {available}");
                        }
                    }
                    for (split, counts) in ["train", "validation", "test"]
                        .into_iter()
                        .zip(r.doubling_by_split)
                    {
                        for (phase, (total, positive, incomplete, fallback, no_options)) in
                            ["Kontra", "Re"].into_iter().zip(counts)
                        {
                            println!(
                                "{split} {phase}: {total} opportunities, {positive} positive, {} negative, {incomplete} incomplete, {fallback} fallback, {no_options} without options",
                                total - positive
                            );
                            if positive == 0 || positive == total {
                                println!(
                                    "{split} {phase}: missing positive or negative label coverage"
                                );
                            }
                        }
                    }
                    for (split, counts) in ["train", "validation", "test"]
                        .into_iter()
                        .zip(r.analysed_doubling_by_split)
                    {
                        for (phase, (positive, negative)) in
                            ["Kontra", "Re"].into_iter().zip(counts)
                        {
                            println!(
                                "{split} {phase}: complete analysed non-fallback labels: {positive} positive, {negative} negative"
                            );
                            if positive == 0 || negative == 0 {
                                println!(
                                    "{split} {phase}: missing complete analysed positive or negative label coverage"
                                );
                            }
                        }
                    }
                    println!("Kontra/Re diagnostics do not validate strategic label quality");
                    let (n, teacher, rules, both) = r.kontra;
                    println!(
                        "Kontra: {n} opportunities, teacher {teacher}, rule {rules}, both {both}"
                    );
                    println!(
                        "view leaks: {}, illegal discard pairs: {}",
                        r.leaks, r.bad_pairs
                    );
                    if r.leaks + r.bad_pairs > 0 {
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{dir}: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("smoke") => {
            let kind = args.get(1).map_or("cpu", String::as_str);
            let device = device(kind);
            let name = device_name(&device, kind);
            let (games, steps) = (arg(&args, 2, 200u64), arg(&args, 3, 300usize));
            let start = Instant::now();
            let report = smoke(&device.autodiff(), games, steps);
            println!("device: {name}");
            println!("examples: {} from {games} games", report.examples);
            println!(
                "loss: {:.4} -> {:.4} after {steps} steps",
                report.first_loss, report.last_loss
            );
            println!(
                "model file: {} bytes, optimizer checkpoint: {} bytes",
                report.model_bytes.len(),
                report.optimizer_bytes.len()
            );
            println!("round trips: model file and optimizer ok");
            println!("time: {:.1} s", start.elapsed().as_secs_f64());
            if let Some(dir) = args.get(4) {
                std::fs::create_dir_all(dir).expect("create output directory");
                let path = std::path::Path::new(dir).join("model.gcnn");
                std::fs::write(&path, &report.model_bytes).expect("write model");
                println!("wrote {}", path.display());
                let path = std::path::Path::new(dir).join("optimizer.bpk");
                std::fs::write(&path, &report.optimizer_bytes).expect("write optimizer");
                println!("wrote {}", path.display());
            }
        }
        Some("fixture") => {
            let seed: u64 = arg(&args, 1, 0);
            let out = args.get(2).expect("fixture SEED OUT_FILE");
            let bytes = skat_nn::fixture_model(seed, Phases::ALL);
            std::fs::write(out, &bytes).expect("write fixture");
            let hash: String = sha256(&bytes).iter().map(|b| format!("{b:02x}")).collect();
            println!("wrote {out} ({} bytes, sha256 {hash})", bytes.len());
        }
        _ => {
            eprintln!(
                "usage: nn-train smoke [cpu|vulkan[:discrete|:integrated[:N]]] [GAMES] [STEPS] \
                 [OUT_DIR]"
            );
            eprintln!("       nn-train fixture SEED OUT_FILE");
            eprintln!(
                "       nn-train generate OUT_DIR [--deals N] [--shard-deals N] [--seed N] \
                 [--minutes N] [--max-mb N] [--cpus N] [--workers N] [--search-backend cpu|profile|cpu-endgame|vulkan] [--rest-tricks 2|3|4] [--teacher-samples 96|384] [--teacher-kontra] \
                 [--table teacher|easy-mix|rookie-mix|medium-mix|level-mix|null-teacher]"
            );
            eprintln!(
                "       nn-train outcome-druecken OUT.jsonl [--deals N] [--first-deal N] \
                 [--samples N] [--seed N] [--model FILE] [--holdout-seed N]"
            );
            eprintln!("       nn-train verify-outcome-druecken FILE");
            eprintln!("       nn-train verify DIR");
            eprintln!("       nn-train validate-labels DIR");
            eprintln!("       nn-train evaluate MODEL DATA_DIR...");
            eprintln!(
                "       nn-train probe MODEL DATA_DIR... [--belief FILE] [--rows N] [--samples N] \
                 [--seed N] [--threads N] [--json FILE]"
            );
            eprintln!(
                "       nn-train rl OUT_DIR [--start MODEL] [--games N] [--batch N] [--passes N] \
                 [--lr X] [--clip X] [--value-weight X] [--score-weight X] [--win-weight X] \
                 [--entropy-weight X] [--reference-weight X] [--snapshot-every N] \
                 [--pool-snapshots N] [--pool easy=W,medium=W,strong=W,ref=W,snap=W] \
                 [--mixed KIND+KIND=W,...] [--seed N] \
                 [--minutes N] [--iterations N] [--cpus N] [--workers N]"
            );
            eprintln!(
                "       nn-train whole OUT_DIR [--start MODEL] [--games N] [--batch N] [--passes N] \
                 [--lr X] [--clip X] [--value-weight X] [--score-weight X] [--win-weight X] \
                 [--entropy-weight X] [--preplay-entropy-weight X] [--anchor-weight X] \
                 [--anchor-decay N] [--reference-weight X] [--snapshot-every N] \
                 [--pool-snapshots N] [--pool easy=W,medium=W,strong=W,ref=W,snap=W] [--seed N] \
                 [--sparse-share X] [--contract-norm] [--declaration-entropy-floor X] \
                 [--declaration-floor-weight X] [--null-anchor X] [--null-bid-anchor X] [--null-card-anchor X] [--null-deal-share X] [--null-free-bid] [--null-plan] [--null-card-epochs N] [--null-warm-games N] [--null-card-lr-scale X] [--null-card-protect] [--null-filter] [--gauntlet-every K] [--gauntlet-games N] \
                 [--minutes N] [--iterations N] [--cpus N] [--workers N]"
            );
            eprintln!(
                "       nn-train null-diagnose MODEL [--deals N] [--seed N] [--max-risks N] [--cpus N]"
            );
            eprintln!(
                "       nn-train gauntlet MODEL [--games N] [--seed N] [--null-filter] [--cpus N]"
            );
            eprintln!(
                "       nn-train train OUT_DIR DATA_DIR... [--hidden N] [--batch N] [--lr X] \
                 [--epochs N] [--value-weight X] [--value-mix X] [--soft-weight X] \
                 [--soft-temperature X] [--score-weight X] [--win-weight X] [--belief-weight X] \
                 [--seed N] [--minutes N] [--device cpu|vulkan[:discrete|:integrated[:N]]] \
                 [--patience N [--lr-decay X] [--lr-decays N]] [--cache DIR] \
                 [--data-on-device GB] [--start MODEL] [--self-label DIR] [--all-phases] [--hand-declaration-weight X] [--null-weight X] [--hand-null-weight X] [--kontra-weight X] [--re-weight X] [--hand-announcement-weight X] [--hand-kontra-weight X] [--null-kontra-weight X]"
            );
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_prefixes_set_direction_and_count() {
        let both = WorkerSpec {
            last: true,
            once: true,
        };
        assert_eq!(worker_spec("cpu"), (WorkerSpec::default(), "cpu"));
        assert_eq!(
            worker_spec("last:vulkan:discrete").0,
            WorkerSpec {
                last: true,
                once: false
            }
        );
        assert_eq!(worker_spec("once:last:vulkan"), (both, "vulkan"));
        assert_eq!(worker_spec("last:once:cpu"), (both, "cpu"));
    }

    #[test]
    fn queue_lists_layers_and_width() {
        let job = |l, h, name: &str| (l, h, name.to_string());
        assert_eq!(queue_jobs("2x512"), vec![job(2, 512, "2x512")]);
        assert_eq!(
            queue_jobs("4x384,8x768,4x384,4x384"),
            vec![
                job(4, 384, "4x384"),
                job(8, 768, "8x768"),
                job(4, 384, "4x384-2"),
                job(4, 384, "4x384-3")
            ]
        );
        for bad in ["512", "2x", "x512", "2x512,", "2*512"] {
            assert!(
                std::panic::catch_unwind(|| queue_jobs(bad)).is_err(),
                "{bad}"
            );
        }
    }

    /// The training stack on the CPU: the loss falls and both checkpoints
    /// round-trip (GPU training is run by hand, `docs/testing.md`).
    #[test]
    fn device_values_name_cpu_and_gpu_kinds() {
        use burn::tensor::DeviceKind;
        assert_eq!(gpu_kind("cpu"), Ok(None));
        assert_eq!(gpu_kind("vulkan"), Ok(Some(DeviceKind::DefaultDevice)));
        assert_eq!(
            gpu_kind("vulkan:discrete"),
            Ok(Some(DeviceKind::DiscreteGpu(0)))
        );
        assert_eq!(
            gpu_kind("vulkan:integrated:1"),
            Ok(Some(DeviceKind::IntegratedGpu(1)))
        );
        for bad in [
            "gpu",
            "vulkan:virtual",
            "vulkan:discrete:x",
            "cpu:1",
            "vulkan:discrete:0:0",
        ] {
            assert!(gpu_kind(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn cpu_smoke_training_round_trips() {
        let report = smoke(&Device::flex().autodiff(), 4, 30);
        assert!(report.examples > 20);
        assert!(
            report.last_loss < report.first_loss,
            "{} {}",
            report.first_loss,
            report.last_loss
        );
        assert!(!report.optimizer_bytes.is_empty());
    }
}
