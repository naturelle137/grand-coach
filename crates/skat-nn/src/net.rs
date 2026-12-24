// SPDX-License-Identifier: EUPL-1.2

//! The network: a small MLP with a policy head (one logit per action of
//! [`crate::actions`]), a value head (expected Seeger-Fabian points of
//! the acting seat) and two option heads (per action: expected
//! Seeger-Fabian points after it, and the logit of the probability that
//! the seat's party wins after it). The same definition is used for CPU
//! inference here and for training in `tools/nn-train` (D-11).

use burn::module::{Module, Param, ParamId};
use burn::nn::{Linear, LinearConfig, Relu};
use burn::tensor::{Device, Tensor, TensorData};

use crate::actions::{ACTIONS, CARD_ACTIONS};
use crate::encoder::{FEATURES, NULL_PLAY_FLAGS};

/// Layer sizes of a [`PolicyValueNet`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NetShape {
    /// Input features ([`FEATURES`] for the current encoder).
    pub inputs: usize,
    /// Width of every hidden layer.
    pub hidden: usize,
    /// Number of hidden layers (at least [`MIN_LAYERS`]).
    pub layers: usize,
    /// Policy outputs ([`ACTIONS`] for the current encoder).
    pub actions: usize,
    /// Width of the separate Null card-play tower, 0 for none. The tower
    /// has `layers` hidden layers of its own.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_zero"))]
    pub null_width: usize,
}

#[cfg(feature = "serde")]
fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// First parameter id of a grafted Null tower, far from the ids of
/// [`PolicyValueNet::from_weights`] and random ones.
const NULL_PARAM_IDS: u64 = 0x6e75_6c6c_0000;

/// `(inputs, outputs)` of the layers of `shape`'s Null tower.
fn null_sizes(shape: NetShape) -> impl Iterator<Item = (usize, usize)> {
    let w = shape.null_width;
    let n = if w == 0 { 0 } else { shape.layers + 1 };
    (0..n).map(move |i| {
        let inputs = if i == 0 { shape.inputs } else { w };
        let outputs = if i + 1 == n { shape.actions } else { w };
        (inputs, outputs)
    })
}

/// Fewest hidden layers of a [`PolicyValueNet`] (the shape of every model
/// file written before the layer count was recorded).
pub const MIN_LAYERS: usize = 2;

/// Most hidden layers a model file may declare.
pub const MAX_LAYERS: usize = 8;

impl NetShape {
    /// The shape for the current encoder with [`MIN_LAYERS`] hidden layers
    /// of `hidden`.
    pub const fn current(hidden: usize) -> NetShape {
        NetShape {
            inputs: FEATURES,
            hidden,
            layers: MIN_LAYERS,
            actions: ACTIONS,
            null_width: 0,
        }
    }

    /// This shape with a Null tower of width `null_width` (0: none).
    pub const fn with_null(self, null_width: usize) -> NetShape {
        NetShape { null_width, ..self }
    }

    /// This shape with `layers` hidden layers.
    pub const fn with_layers(self, layers: usize) -> NetShape {
        NetShape { layers, ..self }
    }

    /// Hidden layers after the second one.
    fn deeper(self) -> usize {
        self.layers.saturating_sub(MIN_LAYERS)
    }
}

/// Outputs of a [`PolicyValueNet`] for a batch.
#[derive(Clone, Debug)]
pub struct Outputs {
    /// Policy logits `[batch, actions]`.
    pub policy: Tensor<2>,
    /// Value `[batch, 1]`: expected Seeger-Fabian points of the seat.
    pub value: Tensor<2>,
    /// Option scores `[batch, actions]`: expected Seeger-Fabian points
    /// after each action.
    pub score: Tensor<2>,
    /// Option win logits `[batch, actions]`: logit of the probability that
    /// the seat's party wins after each action.
    pub win: Tensor<2>,
}

/// Hidden ReLU layers of equal width (`input`, `hidden`, then `deeper`),
/// then a policy, a value and two option heads. Field names are the keys of
/// the weights in a model file; a two-layer network has no `deeper` entry,
/// so files written before deeper networks existed load unchanged.
///
/// An optional Null tower (`null`: its hidden layers, then its policy
/// layer) gives the card logits of Null and Null Ouvert games instead of the
/// policy head. It shares no weights with the rest, so training one of the
/// two cannot change the other's card play. Kontra/Re, value and option
/// heads always come from the shared layers.
#[derive(Module, Debug)]
pub struct PolicyValueNet {
    input: Linear,
    hidden: Linear,
    deeper: Vec<Linear>,
    policy: Linear,
    value: Linear,
    score: Linear,
    win: Linear,
    null: Vec<Linear>,
    activation: Relu,
}

impl PolicyValueNet {
    /// A network of `shape` with Burn's default initialisation on `device`.
    /// Its weights depend on the device's random state; load a record or use
    /// [`PolicyValueNet::from_weights`] for reproducible weights.
    pub fn new(shape: NetShape, device: &Device) -> PolicyValueNet {
        PolicyValueNet {
            input: LinearConfig::new(shape.inputs, shape.hidden).init(device),
            hidden: LinearConfig::new(shape.hidden, shape.hidden).init(device),
            deeper: (0..shape.deeper())
                .map(|_| LinearConfig::new(shape.hidden, shape.hidden).init(device))
                .collect(),
            policy: LinearConfig::new(shape.hidden, shape.actions).init(device),
            value: LinearConfig::new(shape.hidden, 1).init(device),
            score: LinearConfig::new(shape.hidden, shape.actions).init(device),
            win: LinearConfig::new(shape.hidden, shape.actions).init(device),
            null: null_sizes(shape)
                .map(|(i, o)| LinearConfig::new(i, o).init(device))
                .collect(),
            activation: Relu,
        }
    }

    /// A network of `shape` whose parameters are taken in order from
    /// `next`: for each layer (input, the hidden layers, policy, value, score, win) its weight
    /// matrix row by row (`[inputs, outputs]`), then its bias; the layers of
    /// a Null tower follow.
    pub fn from_weights(
        shape: NetShape,
        device: &Device,
        mut next: impl FnMut() -> f32,
    ) -> PolicyValueNet {
        // Fixed parameter ids keep the serialised file reproducible.
        let mut id = 0u64;
        let mut layer = |inputs: usize, outputs: usize| {
            let mut linear = LinearConfig::new(inputs, outputs).init(device);
            let weight: Vec<f32> = (0..inputs * outputs).map(|_| next()).collect();
            let bias: Vec<f32> = (0..outputs).map(|_| next()).collect();
            let weight: Tensor<2> =
                Tensor::from_data(TensorData::new(weight, [inputs, outputs]), device);
            let bias: Tensor<1> = Tensor::from_data(TensorData::new(bias, [outputs]), device);
            linear.weight = Param::initialized(ParamId::from(id + 1), weight);
            linear.bias = Some(Param::initialized(ParamId::from(id + 2), bias));
            id += 2;
            linear
        };
        PolicyValueNet {
            input: layer(shape.inputs, shape.hidden),
            hidden: layer(shape.hidden, shape.hidden),
            deeper: (0..shape.deeper())
                .map(|_| layer(shape.hidden, shape.hidden))
                .collect(),
            policy: layer(shape.hidden, shape.actions),
            value: layer(shape.hidden, 1),
            score: layer(shape.hidden, shape.actions),
            win: layer(shape.hidden, shape.actions),
            null: null_sizes(shape).map(|(i, o)| layer(i, o)).collect(),
            activation: Relu,
        }
    }

    /// Width of the feature rows this network accepts.
    pub fn inputs(&self) -> usize {
        self.input.weight.dims()[0]
    }

    /// Every output for features `[batch, inputs]`.
    pub fn forward_all(&self, features: Tensor<2>) -> Outputs {
        if self.null.is_empty() {
            return self.heads(self.trunk(features));
        }
        let mut out = self.heads(self.trunk(features.clone()));
        let [rows, _] = features.dims();
        let device = features.device();
        let flag = |i: usize| features.clone().slice([0..rows, i..i + 1]);
        // 1 on the card logits of a Null card decision, else 0.
        let [play, null] = NULL_PLAY_FLAGS;
        let cards: Vec<f32> = (0..ACTIONS)
            .map(|a| if CARD_ACTIONS.contains(&a) { 1.0 } else { 0.0 })
            .collect();
        let cards: Tensor<2> = Tensor::from_data(TensorData::new(cards, [1, ACTIONS]), &device);
        let gate = (flag(play) * flag(null)).matmul(cards);
        let tower = self.null_logits(features);
        out.policy = out.policy.clone() + (tower - out.policy) * gate;
        out
    }

    /// `true` if the network has a Null tower.
    pub fn has_null_tower(&self) -> bool {
        !self.null.is_empty()
    }

    /// Policy logits of the Null tower alone. Training on Null card rows
    /// through this leaves every other weight untouched.
    ///
    /// # Panics
    ///
    /// If the network has no Null tower.
    pub fn null_logits(&self, features: Tensor<2>) -> Tensor<2> {
        let (policy, hidden) = self.null.split_last().expect("a Null tower");
        let x = hidden.iter().fold(features, |x, layer| {
            self.activation.forward(layer.forward(x))
        });
        policy.forward(x)
    }

    /// Replaces the Null tower by a copy of `expert`'s shared layers and
    /// policy head (a network trained on Null card play), with fixed
    /// parameter ids of its own, so an optimizer keeps no stale state and a
    /// model file stays reproducible.
    pub fn set_null_tower(&mut self, expert: &PolicyValueNet) {
        let layers = std::iter::once(&expert.input)
            .chain(std::iter::once(&expert.hidden))
            .chain(&expert.deeper)
            .chain(std::iter::once(&expert.policy));
        self.null = layers
            .enumerate()
            .map(|(i, layer)| {
                let id = NULL_PARAM_IDS + 2 * i as u64;
                let mut copy = layer.clone();
                copy.weight = Param::initialized(ParamId::from(id), layer.weight.val());
                copy.bias = layer
                    .bias
                    .as_ref()
                    .map(|b| Param::initialized(ParamId::from(id + 1), b.val()));
                copy
            })
            .collect();
    }

    /// Width of the last hidden layer.
    pub fn hidden_width(&self) -> usize {
        self.hidden.weight.dims()[1]
    }

    /// Activations `[batch, hidden]` of the last hidden layer, the shared
    /// representation that every head reads. Training attaches auxiliary
    /// heads here (`tools/nn-train`); they are not part of a model file.
    pub fn trunk(&self, features: Tensor<2>) -> Tensor<2> {
        let x = self.activation.forward(self.input.forward(features));
        let mut x = self.activation.forward(self.hidden.forward(x));
        for layer in &self.deeper {
            x = self.activation.forward(layer.forward(x));
        }
        x
    }

    /// Every output from trunk activations `x` ([`PolicyValueNet::trunk`]),
    /// without the Null tower (training's auxiliary heads).
    pub fn heads(&self, x: Tensor<2>) -> Outputs {
        Outputs {
            policy: self.policy.forward(x.clone()),
            value: self.value.forward(x.clone()),
            score: self.score.forward(x.clone()),
            win: self.win.forward(x),
        }
    }

    /// Policy logits `[batch, actions]` and values `[batch, 1]` for
    /// features `[batch, inputs]`.
    pub fn forward(&self, features: Tensor<2>) -> (Tensor<2>, Tensor<2>) {
        let o = self.forward_all(features);
        (o.policy, o.value)
    }
}
