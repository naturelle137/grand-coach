// SPDX-License-Identifier: EUPL-1.2

//! What the declarer's play so far says about the hidden cards (#807, #809).
//!
//! A declarer is not dealt at random: it bid this far, picked up and put
//! away (or played Hand) and announced this game. Uniform sampling with the
//! mild bidding weights of [`crate::evidence`] ignores almost all of that
//! and hands the declarer a far weaker hand than real declarers hold, so
//! Kontra looks right nearly always. A defender's distributions are
//! therefore conditioned on the declarer acting like the continuation policy
//! ([`crate::policy`]): each uniform draw is kept with the [`likelihood`]
//! that the policy bids and announces so, and its Skat is the one the policy
//! puts away. In card play after the Kontra decision a third of the draws
//! stay uniform ([`UNIFORM_EVERY`]). A declarer facing Kontra is dealt
//! defenders of which one holds the trumps the policy says Kontra with.
//! Permitted view only.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_core::{Action, Card, CardSet, GameType, KontraLevel, Phase, PlayerView, Seat};

use crate::policy;
use crate::sampling::{HiddenCards, World};

/// Uniform draws tried for one conditioned distribution before the most
/// plausible rejected one stands in.
const DRAWS_PER_SAMPLE: usize = 2000;
/// The same in card play, where the draws are made at every trick (a
/// declarer the policy never matches must not cost more than this).
const PLAY_DRAWS_PER_SAMPLE: usize = 200;
/// In card play every third distribution stays uniform: real declarers do
/// not all declare and put away like the continuation policy, and without
/// this share the card reading claims more certainty than it has.
pub const UNIFORM_EVERY: usize = 3;
/// Stream of the acceptance draws.
const STREAM: u64 = 0x6465_636c_6172_6572;
/// Stream of the uniform share.
const UNIFORM_STREAM: u64 = 0x756e_6966_6f72_6d73;

/// Where a defender's hidden-card distributions are conditioned on the
/// declarer. The default is the shipped model; the others exist so paired
/// measurements can compare them (`docs/analysis.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HiddenModel {
    /// Uniform draws everywhere (the bidding weights still apply).
    Uniform,
    /// Conditioned at a defender's Kontra decision only (#807).
    Kontra,
    /// Conditioned at every defender decision in card play, and for a
    /// declarer facing Kontra in a trump game (#809).
    #[default]
    Play,
}

impl HiddenModel {
    /// `true` if the draws for `view` are conditioned: a defender's view of
    /// card play with a concealed declarer, or (under [`HiddenModel::Play`])
    /// a declarer facing Kontra.
    pub fn conditions(self, view: &PlayerView) -> bool {
        if self == HiddenModel::Play && faces_kontra(view) {
            return true;
        }
        let defends = view.phase == Phase::Spiel
            && view.declarer.is_some_and(|d| d != view.seat)
            && view.contract.is_some_and(|c| !c.ouvert);
        defends
            && match self {
                HiddenModel::Uniform => false,
                HiddenModel::Kontra => offers_kontra(view),
                HiddenModel::Play => true,
            }
    }
}

/// `true` if the viewer decides on Kontra.
fn offers_kontra(view: &PlayerView) -> bool {
    view.legal_actions
        .iter()
        .any(|a| matches!(a, Action::Kontra | Action::KeinKontra))
}

/// `true` if the viewer is a declarer facing Kontra.
fn faces_kontra(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.declarer == Some(view.seat)
        && view.kontra != KontraLevel::None
        && view.contract.is_some_and(|c| c.game != GameType::Null)
}

/// `1` if some defender of `world` was dealt the trumps the continuation
/// policy says Kontra with.
fn kontra_likelihood(view: &PlayerView, world: &World) -> f64 {
    let Some(contract) = view.contract else {
        return 1.0;
    };
    let said = Seat::ALL.into_iter().any(|seat| {
        seat != view.seat
            && policy::wants_kontra(
                contract.game,
                world.hands[seat.index()] | played_by(view, seat),
            )
    });
    f64::from(u8::from(said))
}

/// The cards `seat` has played.
fn played_by(view: &PlayerView, seat: Seat) -> CardSet {
    let mut cards = CardSet::EMPTY;
    for trick in &view.tricks {
        for (i, &card) in trick.cards.iter().enumerate() {
            if trick.seat_of(i) == seat {
                cards.insert(card);
            }
        }
    }
    if let Some(leader) = view.current_trick.leader {
        for (i, card) in view.current_trick.cards.iter().enumerate() {
            if let Some(card) = card
                && Seat::from_index(leader.index() + i) == seat
            {
                cards.insert(*card);
            }
        }
    }
    cards
}

/// Every card the declarer of `world` had: ten, or twelve with the Skat.
fn declarer_cards(view: &PlayerView, world: &World, declarer: Seat) -> CardSet {
    let mut cards = world.hands[declarer.index()] | played_by(view, declarer);
    if view.hand_game == Some(false) {
        cards |= world.skat;
    }
    cards
}

/// How likely the policy declarer of `world` acts as seen, in `0..=1`: its
/// cards choose the announced game, and it bids up to the final bid on the
/// ten it was dealt (after a pickup: the share of the ways to be dealt ten
/// of its twelve cards that bid so far).
pub fn likelihood(view: &PlayerView, world: &World) -> f64 {
    let (Some(declarer), Some(contract)) = (view.declarer, view.contract) else {
        return 1.0;
    };
    let cards = declarer_cards(view, world, declarer);
    let (game, limit) = policy::choose_game(cards);
    if game != contract.game {
        return 0.0;
    }
    if view.hand_game != Some(false) {
        return if limit >= view.bid { 1.0 } else { 0.0 };
    }
    let all: Vec<Card> = cards.iter().collect();
    let (mut bids, mut total) = (0u32, 0u32);
    for (i, &a) in all.iter().enumerate() {
        for &b in &all[i + 1..] {
            let ten = cards - CardSet::single(a) - CardSet::single(b);
            total += 1;
            bids += u32::from(policy::choose_game(ten).1 >= view.bid);
        }
    }
    f64::from(bids) / f64::from(total.max(1))
}

/// Puts into the Skat what the policy declarer would have put away, as far
/// as play so far allows.
fn put_away(view: &PlayerView, hidden: &HiddenCards, world: &mut World) {
    let (Some(declarer), Some(contract)) = (view.declarer, view.contract) else {
        return;
    };
    if view.hand_game != Some(false) || declarer == view.seat {
        return;
    }
    let put = policy::discard_for(contract.game, declarer_cards(view, world, declarer));
    let held = world.hands[declarer.index()] | world.skat;
    if !put.is_subset(held) {
        return;
    }
    let mut moved = *world;
    moved.skat = put;
    moved.hands[declarer.index()] = held - put;
    if hidden.admits(&moved) {
        *world = moved;
    }
}

/// `samples` distributions for a decision `model` conditions, deterministic
/// for `seed`; fewer samples are a prefix of more (two-stage screening relies
/// on it). At a Kontra decision all are conditioned on the declarer's play so
/// far; at other card-play decisions every [`UNIFORM_EVERY`]th is a uniform
/// draw. Conditioned distributions carry the discard; bidding by the
/// defenders is weighted afterwards as usual. Where the policy would hardly
/// ever declare like this (another player's overbid, say), the most
/// plausible of a sample's rejected draws stands in.
pub(crate) fn sample(
    view: &PlayerView,
    hidden: &HiddenCards,
    samples: usize,
    seed: u64,
) -> Vec<World> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut accept = ChaCha8Rng::seed_from_u64(seed ^ STREAM);
    let mut uniform = ChaCha8Rng::seed_from_u64(seed ^ UNIFORM_STREAM);
    let (every, draws) = if offers_kontra(view) {
        (usize::MAX, DRAWS_PER_SAMPLE)
    } else {
        (UNIFORM_EVERY, PLAY_DRAWS_PER_SAMPLE)
    };
    let mut conditioned = || {
        let mut best: Option<(f64, World)> = None;
        for _ in 0..draws {
            let mut world = hidden.sample(&mut rng);
            let likelihood = if faces_kontra(view) {
                kontra_likelihood(view, &world)
            } else {
                likelihood(view, &world)
            };
            let u = f64::from(accept.next_u32()) / (f64::from(u32::MAX) + 1.0);
            if u < likelihood {
                put_away(view, hidden, &mut world);
                return world;
            }
            if best.is_none_or(|(l, _)| l < likelihood) {
                best = Some((likelihood, world));
            }
        }
        let (_, mut world) = best.expect("at least one draw");
        put_away(view, hidden, &mut world);
        world
    };
    (0..samples)
        .map(|i| {
            if i % every == every - 1 {
                hidden.sample(&mut uniform)
            } else {
                conditioned()
            }
        })
        .collect()
}
