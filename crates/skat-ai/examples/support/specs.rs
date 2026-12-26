// SPDX-License-Identifier: EUPL-1.2

//! Engine specs shared by the `calibrate` and `ladder` examples: parsing
//! (`Side::parse`), seating (`Side::seat`) and description.

#![allow(dead_code)]

use std::sync::Arc;

use skat_ai::{
    Budget, Cancel, Decision, HybridOpponent, LearnedKontra, Level, NeuralOpponent, Opponent,
    Player, Profile,
};
use skat_analysis::declarer::HiddenModel;
use skat_core::PlayerView;
use skat_nn::{Choice, NeuralModel, Phases, PolicyLevel};

/// Key of the deal seeds of each suite; tuning and validation never share
/// deals.
pub const TUNING: u64 = 0x7475_6e69_6e67;
pub const VALIDATION: u64 = 0x7661_6c69_6461;
/// Key of the opponents' seeds, unrelated to the deal seeds.
pub const AI_KEY: u64 = 0x6f70_706f_6e65;

pub fn profile(spec: &str) -> Profile {
    match spec {
        "rookie" => Level::Rookie.profile(),
        "easy" => Level::Easy.profile(),
        "goldfish" => Profile::GOLDFISH,
        "medium" => Level::Medium.profile(),
        "strong" => Level::Strong.profile(),
        // The levels as before #777: Hand, pickup and announcement by the
        // rules of thumb instead of the shared hand evaluation.
        "easy-rules" | "medium-rules" | "strong-rules" => {
            profile(spec.trim_end_matches("-rules")).without_plan()
        }
        // The levels as before #804: bidding by the points formula.
        "easy-points" | "medium-points" | "strong-points" => Profile {
            bidding: None,
            ..profile(spec.trim_end_matches("-points"))
        },
        // A level with another lowest expected value per bid (tuning).
        custom if custom.contains("-floor") => {
            let (level, floor) = custom.split_once("-floor").expect("checked");
            Profile {
                bidding: Some(floor.parse().expect("floor")),
                ..profile(level)
            }
        }
        custom => {
            // Suffix `p`: analysis in card play only; `d`: also Hand or
            // pickup, Drücken and announcement; none: every phase.
            let (custom, bidding, declaring) = if let Some(rest) = custom.strip_suffix('p') {
                (rest, false, false)
            } else if let Some(rest) = custom.strip_suffix('d') {
                (rest, false, true)
            } else {
                (custom, true, true)
            };
            let (samples, temperature) = custom
                .strip_prefix('s')
                .and_then(|r| r.split_once('t'))
                .expect("profile: easy, medium, strong or s<samples>t<temperature>");
            Profile {
                budget: Some(Budget {
                    samples: samples.parse().expect("samples"),
                    nodes_per_task: Budget::INTERACTIVE.nodes_per_task,
                }),
                temperature: temperature.parse().expect("temperature"),
                search_bidding: bidding,
                search_declaring: declaring,
                ..Profile::RULES
            }
        }
    }
}

/// One side of the comparison: a Classic profile, or a learned model with
/// a Classic fallback profile.
#[derive(Clone)]
pub enum Side {
    Split(Box<Side>, Box<Side>),
    TwoStage,
    Experimental,
    Classic(Profile),
    Neural(Arc<NeuralModel>, Profile, Choice, Phases),
    Hybrid(Arc<NeuralModel>),
    Kontra(Arc<NeuralModel>, Profile),
}

pub enum Seated {
    Split(Box<Seated>, Box<Seated>),
    TwoStage(Opponent),
    Experimental(skat_ai::ExperimentalOpponent),
    Classic(Opponent),
    Neural(NeuralOpponent),
    Hybrid(HybridOpponent),
    Kontra(LearnedKontra),
}

impl Player for Seated {
    fn decide(&self, view: &PlayerView, cancel: Option<&Cancel>) -> Option<Decision> {
        match self {
            Seated::Split(pre, spiel) => if view.phase == skat_core::Phase::Spiel {
                spiel
            } else {
                pre
            }
            .decide(view, cancel),
            Seated::TwoStage(o) => o
                .decide_two_stage(view, cancel, skat_analysis::TwoStage::PROPOSAL)
                .map(|(decision, _, _)| decision),
            Seated::Hybrid(o) => Player::decide(o, view, cancel),
            Seated::Kontra(o) => Player::decide(o, view, cancel),
            Seated::Experimental(o) => o.decide(view, cancel),
            Seated::Classic(o) => Player::decide(o, view, cancel),
            Seated::Neural(o) => Player::decide(o, view, cancel),
        }
    }
}

impl Side {
    pub fn parse(spec: &str) -> Side {
        if let Some(rest) = spec.strip_prefix("split:") {
            let (pre, spiel) = rest
                .split_once('|')
                .expect("split:<pre-play spec>|<Spiel spec>");
            assert!(
                !pre.starts_with("split:") && !spiel.starts_with("split:") && !spiel.contains('|'),
                "nested split profiles are unsupported"
            );
            return Side::Split(Box::new(Side::parse(pre)), Box::new(Side::parse(spiel)));
        }
        if let Some(path) = spec.strip_prefix("hybrid:") {
            let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let model = NeuralModel::load(&bytes, &skat_nn::sha256(&bytes))
                .unwrap_or_else(|e| panic!("{path}: {e:?}"));
            return Side::Hybrid(Arc::new(model));
        }
        if let Some(rest) = spec.strip_prefix("kontra:") {
            let (path, fallback) = rest.rsplit_once('@').unwrap_or((rest, "strong"));
            let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let model = NeuralModel::load(&bytes, &skat_nn::sha256(&bytes))
                .unwrap_or_else(|e| panic!("{path}: {e:?}"));
            return Side::Kontra(Arc::new(model), profile(fallback));
        }
        if spec == "two-stage" {
            return Side::TwoStage;
        }
        if spec == "experimental" {
            return Side::Experimental;
        }
        // Suffix `+uniform`, `+kontra` or `+play`: the declarer model of an
        // analysed defender (`skat_analysis::declarer`).
        let (spec, declarer_model) = [
            ("+uniform", HiddenModel::Uniform),
            ("+kontra", HiddenModel::Kontra),
            ("+play", HiddenModel::Play),
        ]
        .into_iter()
        .find_map(|(suffix, m)| spec.strip_suffix(suffix).map(|rest| (rest, m)))
        .unwrap_or((spec, HiddenModel::default()));
        let (spec, search_kontra) = match spec.strip_suffix("+ak") {
            Some(rest) => (rest, true),
            None => (spec, false),
        };
        let profile = |spec: &str| Profile {
            search_kontra,
            declarer_model,
            ..profile(spec)
        };
        let learned = ["easy", "medium", "strong"].into_iter().find_map(|name| {
            spec.strip_prefix(&format!("nn-{name}:"))
                .map(|path| (path, name))
        });
        if let Some((path, name)) = learned {
            assert!(!search_kontra, "learned levels retain app Kontra rules");
            let level = match name {
                "easy" => PolicyLevel::Easy,
                "medium" => PolicyLevel::Medium,
                _ => PolicyLevel::Strong,
            };
            let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let model = NeuralModel::load(&bytes, &skat_nn::sha256(&bytes)).unwrap();
            return Side::Neural(
                Arc::new(model),
                profile(name),
                Choice::Level(level),
                Phases::ALL,
            );
        }
        let (rest, choice) = if let Some(rest) = spec.strip_prefix("nnq:") {
            (rest, Choice::Score)
        } else if let Some(rest) = spec.strip_prefix("nn:") {
            (rest, Choice::Policy)
        } else {
            return Side::Classic(profile(spec));
        };
        let (rest, learned) = match rest.rsplit_once('^') {
            Some((rest, bits)) => {
                let bits = bits.parse().unwrap_or_else(|_| panic!("phase bits {bits}"));
                (rest, Phases::from_bits(bits).expect("phase bits 1..=31"))
            }
            None => (rest, Phases::ALL),
        };
        let (path, fallback) = rest.rsplit_once('@').unwrap_or((rest, "easy"));
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let hash = skat_nn::sha256(&bytes);
        let model = NeuralModel::load(&bytes, &hash).unwrap_or_else(|e| panic!("{path}: {e:?}"));
        Side::Neural(Arc::new(model), profile(fallback), choice, learned)
    }

    pub fn seat(&self, seed: u64) -> Seated {
        match self {
            Side::Split(pre, spiel) => {
                Seated::Split(Box::new(pre.seat(seed)), Box::new(spiel.seat(seed)))
            }
            Side::TwoStage => Seated::TwoStage(Opponent::new(Level::Strong, seed)),
            Side::Hybrid(model) => Seated::Hybrid(HybridOpponent::new(Ok(model.clone()), seed)),
            Side::Kontra(model, p) => Seated::Kontra(LearnedKontra::new(
                Ok(model.clone()),
                Opponent { profile: *p, seed },
            )),
            Side::Experimental => Seated::Experimental(skat_ai::ExperimentalOpponent {
                seed,
                samples: skat_ai::ExperimentalOpponent::SAMPLES,
            }),
            Side::Classic(p) => Seated::Classic(Opponent { profile: *p, seed }),
            Side::Neural(model, p, choice, learned) => Seated::Neural(
                NeuralOpponent::new(Ok(model.clone()), Opponent { profile: *p, seed })
                    .with_choice(*choice)
                    .with_learned_phases(*learned),
            ),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Side::Split(pre, spiel) => format!(
                "pre-play: {}; Spiel (including Kontra/Re): {}",
                pre.describe(),
                spiel.describe()
            ),
            Side::TwoStage => "experimental two-stage Strong proposal".into(),
            Side::Hybrid(model) => {
                let hash: String = model.sha256().iter().map(|b| format!("{b:02x}")).collect();
                format!(
                    "experimental hybrid proposals top-2 + rule, model {hash}, encoder {}, Strong budget/fallback",
                    model.header().encoder_version
                )
            }
            Side::Kontra(model, p) => {
                let hash: String = model.sha256().iter().map(|b| format!("{b:02x}")).collect();
                format!(
                    "learned Kontra/Re only, model {hash}, call above 0.5, everything else and fallback {}",
                    describe(p)
                )
            }
            Side::Experimental => format!(
                "experimental, {} samples",
                skat_ai::ExperimentalOpponent::SAMPLES
            ),
            Side::Classic(p) => describe(p),
            Side::Neural(model, p, choice, learned) => {
                let hash: String = model.sha256().iter().map(|b| format!("{b:02x}")).collect();
                let policy = match choice {
                    Choice::Level(level) => format!(
                        "{}, temperature {}",
                        PolicyLevel::REVISION,
                        level.temperature()
                    ),
                    _ => "greedy-policy-1".into(),
                };
                let phases = if *learned == Phases::ALL {
                    String::new()
                } else {
                    format!(", learned phase bits {}", learned.bits())
                };
                format!(
                    "learned model {hash}, encoder {}, {policy}, {} hidden layers of width {}, choice {choice:?}{phases}, fallback {}",
                    model.header().encoder_version,
                    model.header().shape.layers,
                    model.header().shape.hidden,
                    describe(p)
                )
            }
        }
    }
}

pub fn mix(hash: u64, value: u64) -> u64 {
    let mut z = hash ^ value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn describe(p: &Profile) -> String {
    match p.budget {
        None if !p.mistakes.is_none() => format!("rules of thumb with mistakes {:?}", p.mistakes),
        None => "rules of thumb".to_string(),
        Some(b) => {
            format!(
                "{} samples, {} nodes/task, temperature {}, forget {}, {}",
                b.samples,
                b.nodes_per_task,
                p.temperature,
                p.forget,
                match (p.search_bidding, p.search_declaring) {
                    (true, _) => "analysis in every phase",
                    (false, true) => "analysis in every phase but bidding",
                    (false, false) => "analysis in card play and Re only",
                },
            ) + if p.search_kontra {
                ", analysed Kontra"
            } else {
                ""
            }
        }
    }
}
