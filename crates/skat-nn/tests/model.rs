// SPDX-License-Identifier: EUPL-1.2

//! Model loading and inference safety (#69): hash, version and shape
//! checks, corrupt weights, the legal mask, non-finite outputs, uncovered
//! phases and reproducibility.

use burn::tensor::Device;
use skat_core::{Action, Game, GameType, Phase, PlayerView, RuleConfig, Seat};
use skat_nn::{
    ACTIONS, Choice, ENCODER_VERSION, FEATURES, FIXTURE_HIDDEN, FORMAT_VERSION, Fallback,
    MAX_LAYERS, MIN_LAYERS, ModelError, ModelHeader, NULL_FORMAT_VERSION, NetShape, NeuralModel,
    Phases, PolicyValueNet, action_index, fixture_model, read_header, sha256, write_model,
};

const RULES: RuleConfig = RuleConfig { kontra_re: true };

fn load(bytes: &[u8]) -> Result<NeuralModel, ModelError> {
    NeuralModel::load(bytes, &sha256(bytes))
}

/// A model whose parameters are given by their position in
/// [`PolicyValueNet::from_weights`] order.
fn model_with(phases: Phases, weight: impl Fn(usize) -> f32) -> NeuralModel {
    let shape = NetShape::current(FIXTURE_HIDDEN);
    let mut k = 0;
    let net = PolicyValueNet::from_weights(shape, &Device::flex(), || {
        k += 1;
        weight(k - 1)
    });
    let header = ModelHeader {
        encoder_version: ENCODER_VERSION,
        shape,
        phases,
    };
    load(&write_model(&header, net).unwrap()).unwrap()
}

/// Offset of the policy bias in [`PolicyValueNet::from_weights`] order.
fn policy_bias() -> usize {
    let h = FIXTURE_HIDDEN;
    FEATURES * h + h + h * h + h + h * ACTIONS
}

/// Views of every seat to move along seeded games: bidding up to 24, then
/// the last legal action (a Hand game, the highest announcement, the last
/// card, Kontra and Re where offered).
fn decision_views(games: u64) -> Vec<PlayerView> {
    let mut out = Vec::new();
    for seed in 0..games {
        let mut game = Game::new(seed, RULES);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let legal = &view.legal_actions;
            let action = match view.phase {
                Phase::Reizen => legal
                    .iter()
                    .copied()
                    .find(|a| matches!(a, Action::Bid(v) if *v <= 24) || *a == Action::Hold)
                    .unwrap_or(Action::Pass),
                _ => *legal.last().unwrap(),
            };
            out.push(view);
            game.apply(action).unwrap();
        }
    }
    out
}

#[test]
fn fixture_loads_and_reports_its_header() {
    let bytes = fixture_model(1, Phases::ALL);
    let model = load(&bytes).unwrap();
    assert_eq!(model.sha256(), sha256(&bytes));
    assert_eq!(model.header().encoder_version, ENCODER_VERSION);
    assert_eq!(model.header().shape, NetShape::current(FIXTURE_HIDDEN));
    assert_eq!(model.header().phases, Phases::ALL);
    assert_eq!(read_header(&bytes).unwrap(), *model.header());
}

#[test]
fn fixture_bytes_are_reproducible() {
    assert_eq!(fixture_model(3, Phases::ALL), fixture_model(3, Phases::ALL));
    assert_ne!(fixture_model(3, Phases::ALL), fixture_model(4, Phases::ALL));
}

#[test]
fn wrong_hash_is_rejected() {
    let bytes = fixture_model(1, Phases::ALL);
    let mut other = sha256(&bytes);
    other[0] ^= 1;
    assert_eq!(
        NeuralModel::load(&bytes, &other).unwrap_err(),
        ModelError::HashMismatch
    );
    let mut flipped = bytes.clone();
    let last = flipped.len() - 1;
    flipped[last] ^= 0xff;
    assert_eq!(
        NeuralModel::load(&flipped, &sha256(&bytes)).unwrap_err(),
        ModelError::HashMismatch
    );
}

#[test]
fn incompatible_headers_are_rejected() {
    let bytes = fixture_model(1, Phases::ALL);
    let patched = |at: usize, value: &[u8]| {
        let mut b = bytes.clone();
        b[at..at + value.len()].copy_from_slice(value);
        load(&b).unwrap_err()
    };
    assert_eq!(load(&bytes[..10]).unwrap_err(), ModelError::Truncated);
    assert_eq!(patched(0, b"XXXX"), ModelError::Magic);
    // Version 1 (no option heads) and unknown later versions.
    for found in [1, NULL_FORMAT_VERSION + 1] {
        assert_eq!(
            patched(4, &found.to_le_bytes()),
            ModelError::Format { found }
        );
    }
    assert!(matches!(
        patched(6, &1u16.to_le_bytes()),
        ModelError::Shape { .. }
    ));
    assert!(matches!(
        patched(8, &294u32.to_le_bytes()),
        ModelError::Shape { .. }
    ));
    let next = ENCODER_VERSION + 1;
    assert_eq!(
        patched(6, &next.to_le_bytes()),
        ModelError::Encoder { found: next }
    );
    assert!(matches!(
        patched(8, &(FEATURES as u32 + 1).to_le_bytes()),
        ModelError::Shape { .. }
    ));
    assert!(matches!(
        patched(12, &0u32.to_le_bytes()),
        ModelError::Shape { hidden: 0, .. }
    ));
    assert!(matches!(
        patched(16, &1u32.to_le_bytes()),
        ModelError::Shape { actions: 1, .. }
    ));
    assert_eq!(patched(20, &[0]), ModelError::Phases { bits: 0 });
    assert_eq!(patched(20, &[0x40]), ModelError::Phases { bits: 0x40 });
    for found in [1, 2, MAX_LAYERS as u8 + 1, u8::MAX] {
        assert_eq!(patched(21, &[found]), ModelError::Layers { found });
    }
}

/// A seeded network with `layers` hidden layers as a model file.
fn deep_file(layers: usize) -> Vec<u8> {
    let shape = NetShape::current(FIXTURE_HIDDEN).with_layers(layers);
    let mut k = 0u32;
    let net = PolicyValueNet::from_weights(shape, &Device::flex(), || {
        k = k.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (k >> 16) as f32 / 65_536.0 - 0.5
    });
    let header = ModelHeader {
        encoder_version: ENCODER_VERSION,
        shape,
        phases: Phases::ALL,
    };
    write_model(&header, net).unwrap()
}

#[test]
fn two_layer_files_keep_the_layer_byte_zero() {
    // Files written before the layer count was recorded stay valid and
    // byte-identical.
    let bytes = fixture_model(1, Phases::ALL);
    assert_eq!(bytes[21..24], [0, 0, 0]);
    assert_eq!(deep_file(MIN_LAYERS)[21], 0);
    assert_eq!(read_header(&bytes).unwrap().shape.layers, MIN_LAYERS);
}

#[test]
fn deeper_networks_round_trip_and_decide() {
    for layers in [3, MAX_LAYERS] {
        let bytes = deep_file(layers);
        assert_eq!(usize::from(bytes[21]), layers);
        let model = load(&bytes).unwrap();
        assert_eq!(model.header().shape.layers, layers);
        let view = &decision_views(1)[0];
        let eval = model.evaluate(view).unwrap();
        assert!(view.legal_actions.contains(&eval.action));
        assert!(eval.value.is_finite());
    }
    // A deeper network computes something else than its first layers alone.
    let two = load(&deep_file(MIN_LAYERS)).unwrap();
    let three = load(&deep_file(3)).unwrap();
    let view = &decision_views(1)[0];
    assert_ne!(
        two.evaluate(view).unwrap().value,
        three.evaluate(view).unwrap().value
    );
}

#[test]
fn layer_count_must_match_the_weights() {
    let mut bytes = deep_file(3);
    bytes[21] = 4;
    assert!(matches!(load(&bytes).unwrap_err(), ModelError::Weights(_)));
    let mut bytes = deep_file(3);
    bytes[21] = 0;
    assert!(matches!(load(&bytes).unwrap_err(), ModelError::Weights(_)));
}

#[test]
fn unsupported_layer_counts_are_not_written() {
    for layers in [0, 1, MAX_LAYERS + 1] {
        let shape = NetShape::current(FIXTURE_HIDDEN).with_layers(layers);
        let header = ModelHeader {
            encoder_version: ENCODER_VERSION,
            shape,
            phases: Phases::ALL,
        };
        let net = PolicyValueNet::from_weights(
            NetShape::current(FIXTURE_HIDDEN),
            &Device::flex(),
            || 0.0,
        );
        assert!(matches!(
            write_model(&header, net).unwrap_err(),
            ModelError::Layers { .. }
        ));
    }
}

#[test]
fn corrupt_or_mismatched_weights_are_rejected() {
    let bytes = fixture_model(1, Phases::ALL);
    // Weights cut short.
    let cut = &bytes[..bytes.len() - 100];
    assert!(matches!(load(cut), Err(ModelError::Weights(_))));
    // No weights at all.
    assert!(matches!(load(&bytes[..24]), Err(ModelError::Weights(_))));
    // Header claims another hidden width than the weights have.
    let mut wide = bytes.clone();
    wide[12..16].copy_from_slice(&(FIXTURE_HIDDEN as u32 * 2).to_le_bytes());
    assert!(matches!(load(&wide), Err(ModelError::Weights(_))));
}

#[test]
fn chosen_actions_are_legal_and_the_policy_is_normalised() {
    let model = load(&fixture_model(2, Phases::ALL)).unwrap();
    let views = decision_views(30);
    let mut phases = std::collections::BTreeSet::new();
    for view in &views {
        let e = model.evaluate(view).unwrap();
        assert!(view.legal_actions.contains(&e.action));
        assert_eq!(e.policy.len(), view.legal_actions.len());
        let total: f32 = e.policy.iter().map(|&(_, p)| p).sum();
        assert!((total - 1.0).abs() < 1e-4, "{total}");
        assert!(e.value.is_finite());
        phases.insert(format!("{:?}", view.phase));
    }
    assert_eq!(phases.len(), 5, "{phases:?}");
}

#[test]
fn illegal_actions_are_masked_before_normalisation() {
    // Huge logits for every card and zero elsewhere: outside card play all
    // cards are illegal and must get no probability.
    let start = policy_bias();
    let card = action_index(Action::Play(skat_core::Card::from_index(0).unwrap())).unwrap();
    let model = model_with(Phases::ALL, |k| {
        if (start + card..start + card + 32).contains(&k) {
            1000.0
        } else {
            0.0
        }
    });
    for view in decision_views(10) {
        let e = model.evaluate(&view).unwrap();
        assert!(view.legal_actions.contains(&e.action), "{e:?}");
        let total: f32 = e.policy.iter().map(|&(_, p)| p).sum();
        assert!((total - 1.0).abs() < 1e-4);
        if view.phase != Phase::Spiel {
            // Uniform over the legal actions: ties go to the first one.
            assert_eq!(e.action, view.legal_actions[0]);
        }
    }
}

#[test]
fn illegal_doubling_logits_cannot_override_legal_kontra_or_re_choices() {
    let mut seen = [false; 2];
    let mut game = Game::new(0, RULES);
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let kind = if view.legal_actions.contains(&Action::Kontra) {
            Some((0, [Action::Re, Action::KeinRe]))
        } else if view.legal_actions.contains(&Action::Re) {
            Some((1, [Action::Kontra, Action::KeinKontra]))
        } else {
            None
        };
        if let Some((kind, illegal)) = kind {
            for action in illegal {
                assert!(!view.legal_actions.contains(&action));
                let bias = policy_bias() + action_index(action).unwrap();
                let model = model_with(Phases::ALL, |k| if k == bias { 1000.0 } else { 0.0 });
                let evaluation = model.evaluate(&view).unwrap();
                assert_eq!(evaluation.action, view.legal_actions[0]);
                assert_eq!(evaluation.policy.len(), view.legal_actions.len());
                for (action, probability) in evaluation.policy {
                    assert!(view.legal_actions.contains(&action));
                    assert!((probability - 1.0 / view.legal_actions.len() as f32).abs() < 1e-5);
                }
            }
            seen[kind] = true;
        }
        let action = if view.legal_actions.contains(&Action::Kontra) {
            Action::Kontra
        } else if view.phase == Phase::Reizen {
            view.legal_actions
                .iter()
                .copied()
                .find(|a| matches!(a, Action::Bid(v) if *v <= 24) || *a == Action::Hold)
                .unwrap_or(Action::Pass)
        } else {
            *view.legal_actions.last().unwrap()
        };
        game.apply(action).unwrap();
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn non_finite_outputs_fall_back() {
    let view = decision_views(1).remove(0);
    for bad in [f32::NAN, f32::INFINITY] {
        let model = model_with(Phases::ALL, |_| bad);
        assert_eq!(model.evaluate(&view).unwrap_err(), Fallback::NonFinite);
    }
    // Only the value head broken.
    let model = model_with(Phases::ALL, |k| {
        if k >= policy_bias() + ACTIONS {
            f32::NAN
        } else {
            0.0
        }
    });
    assert_eq!(model.evaluate(&view).unwrap_err(), Fallback::NonFinite);
}

#[test]
fn uncovered_phases_and_other_seats_fall_back() {
    let model = load(&fixture_model(1, Phases::SPIEL)).unwrap();
    let game = Game::new(5, RULES);
    let seat = game.current_seat().unwrap();
    assert_eq!(
        model.evaluate(&game.view(seat)).unwrap_err(),
        Fallback::UnsupportedPhase(Phase::Reizen)
    );
    let other = Seat::ALL.into_iter().find(|&s| s != seat).unwrap();
    assert_eq!(
        model.evaluate(&game.view(other)).unwrap_err(),
        Fallback::NoDecision
    );
    let spiel = decision_views(3)
        .into_iter()
        .find(|v| v.phase == Phase::Spiel)
        .unwrap();
    assert!(model.evaluate(&spiel).is_ok());
}

#[test]
fn fixed_model_and_input_reproduce_the_decision() {
    let bytes = fixture_model(7, Phases::ALL);
    let (a, b) = (load(&bytes).unwrap(), load(&bytes).unwrap());
    for view in decision_views(5) {
        let first = a.evaluate(&view).unwrap();
        for e in [a.evaluate(&view).unwrap(), b.evaluate(&view).unwrap()] {
            assert_eq!(e.action, first.action);
            assert_eq!(e.value.to_bits(), first.value.to_bits());
            let bits = |p: &[(Action, f32)]| p.iter().map(|x| x.1.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&e.policy), bits(&first.policy));
        }
    }
}

#[test]
fn option_heads_estimate_every_legal_action_and_can_choose() {
    let model = load(&fixture_model(5, Phases::ALL)).unwrap();
    for view in decision_views(6) {
        let by_policy = model.evaluate(&view).unwrap();
        let by_score = model.evaluate_with(&view, Choice::Score).unwrap();
        assert_eq!(
            by_policy,
            model.evaluate_with(&view, Choice::Policy).unwrap()
        );
        let actions: Vec<Action> = by_score.options.iter().map(|o| o.action).collect();
        assert_eq!(actions, view.legal_actions);
        assert!(
            by_score
                .options
                .iter()
                .all(|o| o.score.is_finite() && o.win_chance > 0.0 && o.win_chance < 1.0)
        );
        // The highest expected points, ties to the first legal action.
        let best = by_score
            .options
            .iter()
            .fold(None::<&skat_nn::OptionEstimate>, |b, o| match b {
                Some(b) if b.score >= o.score => Some(b),
                _ => Some(o),
            })
            .unwrap();
        assert_eq!(by_score.action, best.action);
        assert_eq!(by_score.options, by_policy.options);
        assert_eq!(by_score.policy, by_policy.policy);
    }
}

#[test]
fn review_priorities_are_only_finite_opportunity_cost_estimates() {
    let model = load(&fixture_model(4, Phases::ALL)).unwrap();
    let view = &decision_views(1)[0];
    let evaluation = model.evaluate_with(view, Choice::Score).unwrap();
    assert_eq!(model.review_priority(view, evaluation.action), Ok(0.0));
    for &action in &view.legal_actions {
        let priority = model.review_priority(view, action).unwrap();
        assert!(priority.is_finite() && priority >= 0.0);
        assert_eq!(model.review_priority(view, action), Ok(priority));
    }
    let unsupported = load(&fixture_model(4, Phases::SPIEL)).unwrap();
    assert_eq!(
        unsupported.review_priority(view, view.legal_actions[0]),
        Err(Fallback::UnsupportedPhase(view.phase))
    );
    assert_eq!(
        model.review_priority(view, Action::TakeSkat),
        Err(Fallback::IllegalChoice(Action::TakeSkat))
    );
    let invalid = model_with(Phases::ALL, |_| f32::NAN);
    assert_eq!(
        invalid.review_priority(view, view.legal_actions[0]),
        Err(Fallback::NonFinite)
    );
}

#[test]
fn seeded_temperature_profiles_are_legal_repeatable_and_keep_greedy_ties() {
    use skat_nn::PolicyLevel;
    let model = model_with(Phases::ALL, |_| 0.0);
    let view = decision_views(1)
        .into_iter()
        .find(|v| v.legal_actions.len() >= 3)
        .unwrap();
    let greedy = model.evaluate(&view).unwrap();
    assert_eq!(greedy.action, view.legal_actions[0]);
    for level in [PolicyLevel::Easy, PolicyLevel::Medium, PolicyLevel::Strong] {
        let actions: Vec<_> = (0..32)
            .map(|seed| {
                let a = model
                    .evaluate_seeded(&view, Choice::Level(level), seed)
                    .unwrap();
                assert_eq!(
                    a,
                    model
                        .evaluate_seeded(&view, Choice::Level(level), seed)
                        .unwrap()
                );
                assert!(view.legal_actions.contains(&a.action));
                if level == PolicyLevel::Strong {
                    assert_eq!(a, greedy);
                }
                a.action
            })
            .collect();
        if level != PolicyLevel::Strong {
            assert!(actions.iter().any(|a| *a != actions[0]));
        }
    }
}

/// A small seeded network of `shape`; `salt` picks its weights.
fn seeded(shape: NetShape, salt: u32) -> PolicyValueNet {
    let mut k = salt;
    PolicyValueNet::from_weights(shape, &Device::flex(), || {
        k = k.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (k >> 16) as f32 / 65_536.0 - 0.5
    })
}

fn file(shape: NetShape, net: PolicyValueNet) -> Vec<u8> {
    let header = ModelHeader {
        encoder_version: ENCODER_VERSION,
        shape,
        phases: Phases::ALL,
    };
    write_model(&header, net).unwrap()
}

/// Views along games in which the first announcing seat declares Null where
/// `null` is set, else Grand.
fn declared_views(null: bool) -> Vec<PlayerView> {
    let mut out = Vec::new();
    for seed in 0..6 {
        let mut game = Game::new(seed, RULES);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let legal = &view.legal_actions;
            let action = match view.phase {
                Phase::Reizen => legal
                    .iter()
                    .copied()
                    .find(|a| matches!(a, Action::Bid(18)) || *a == Action::Hold)
                    .unwrap_or(Action::Pass),
                Phase::Ansage => *legal
                    .iter()
                    .find(|a| {
                        matches!(a, Action::Announce(x) if x.game == if null {
                            GameType::Null
                        } else {
                            GameType::Grand
                        })
                    })
                    .unwrap(),
                Phase::Spiel if legal.contains(&Action::Kontra) => Action::Kontra,
                _ => *legal.last().unwrap(),
            };
            out.push(view);
            game.apply(action).unwrap();
        }
    }
    out
}

#[test]
fn the_null_tower_gives_only_the_card_logits_of_null_games() {
    let shape = NetShape::current(FIXTURE_HIDDEN);
    let expert = load(&file(shape, seeded(shape, 9))).unwrap();
    let main = load(&file(shape, seeded(shape, 1))).unwrap();
    let mut net = seeded(shape, 1);
    net.set_null_tower(&seeded(shape, 9));
    let grafted = load(&file(shape.with_null(FIXTURE_HIDDEN), net)).unwrap();

    let card = action_index(Action::Play(skat_core::Card::from_index(0).unwrap())).unwrap();
    let cards = card..card + 32;
    let (mut null_cards, mut others) = (0, 0);
    for view in declared_views(true)
        .into_iter()
        .chain(declared_views(false))
    {
        let in_null =
            view.phase == Phase::Spiel && view.contract.is_some_and(|c| c.game == GameType::Null);
        let [g, m, e] = [&grafted, &main, &expert].map(|n| n.forward_all(n.features(&view)));
        // Value and option heads never come from the tower.
        assert_eq!(g.value, m.value);
        assert_eq!(g.score, m.score);
        assert_eq!(g.win, m.win);
        for a in 0..ACTIONS {
            let from = if in_null && cards.contains(&a) {
                &e
            } else {
                &m
            };
            assert!(
                (g.logits[a] - from.logits[a]).abs() < 1e-4,
                "action {a}, phase {:?}",
                view.phase
            );
        }
        if in_null {
            null_cards += 1;
            assert!(
                cards
                    .clone()
                    .any(|a| (e.logits[a] - m.logits[a]).abs() > 1e-2)
            );
        } else {
            others += 1;
        }
    }
    assert!(null_cards > 20 && others > 100, "{null_cards} {others}");
}

#[test]
fn null_tower_files_are_version_3_and_others_stay_version_2() {
    let shape = NetShape::current(FIXTURE_HIDDEN);
    let plain = file(shape, seeded(shape, 1));
    assert_eq!(plain[4..6], FORMAT_VERSION.to_le_bytes());
    assert_eq!(plain[22..24], [0, 0]);

    let mut net = seeded(shape, 1);
    let wide = NetShape::current(FIXTURE_HIDDEN * 2);
    net.set_null_tower(&seeded(wide, 9));
    let shape = shape.with_null(FIXTURE_HIDDEN * 2);
    let bytes = file(shape, net);
    assert_eq!(bytes[4..6], NULL_FORMAT_VERSION.to_le_bytes());
    assert_eq!(load(&bytes).unwrap().header().shape, shape);
    // The same weights give the same bytes.
    let mut again = seeded(NetShape::current(FIXTURE_HIDDEN), 1);
    again.set_null_tower(&seeded(wide, 9));
    assert_eq!(file(shape, again), bytes);

    // A header that disagrees with the weights is refused.
    for width in [0u16, 1, 5000] {
        let mut bad = bytes.clone();
        bad[22..24].copy_from_slice(&width.to_le_bytes());
        assert!(load(&bad).is_err(), "width {width}");
    }
    let mut as_old = bytes.clone();
    as_old[4..6].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
    as_old[22..24].copy_from_slice(&[0, 0]);
    assert!(
        load(&as_old).is_err(),
        "a tower is never silently dropped on load"
    );
}
