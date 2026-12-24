// SPDX-License-Identifier: EUPL-1.2

//! The declarer's hand behind a defender's Kontra decision (#807).
//!
//! A declarer is not dealt at random: it bid this far, picked up and put
//! away (or played Hand) and announced this game. Uniform sampling with the
//! mild bidding weights of [`crate::evidence`] ignores almost all of that
//! and hands the declarer a far weaker hand than real declarers hold, so
//! Kontra looks right nearly always. At a Kontra decision the distributions
//! are therefore conditioned on the declarer acting like the continuation
//! policy ([`crate::policy`]): each uniform draw is kept with the
//! [`likelihood`] that the policy bids and announces so, and its Skat is the
//! one the policy puts away. Permitted view only.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_core::{Action, Card, CardSet, Phase, PlayerView, Seat};

use crate::policy;
use crate::sampling::{HiddenCards, World};

/// Uniform draws tried per wanted distribution before the rest is filled
/// with the most plausible rejected ones.
const DRAWS_PER_SAMPLE: usize = 2000;
/// Stream of the acceptance draws.
const STREAM: u64 = 0x6465_636c_6172_6572;

/// `true` where the model applies: a defender's decision on which Kontra
/// is offered (or refused), in a game whose declarer is still concealed.
pub fn applies(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.declarer.is_some_and(|d| d != view.seat)
        && view.contract.is_some_and(|c| !c.ouvert)
        && view
            .legal_actions
            .iter()
            .any(|a| matches!(a, Action::Kontra | Action::KeinKontra))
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
    if view.hand_game != Some(false) {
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

/// `samples` distributions conditioned on the declarer's play so far,
/// deterministic for `seed`. Each carries the discard; bidding by the
/// defenders is weighted afterwards as usual. If the policy would hardly
/// ever declare like this (another player's overbid, say), the most
/// plausible rejected draws fill up.
pub(crate) fn sample(
    view: &PlayerView,
    hidden: &HiddenCards,
    samples: usize,
    seed: u64,
) -> Vec<World> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut accept = ChaCha8Rng::seed_from_u64(seed ^ STREAM);
    let mut worlds = Vec::with_capacity(samples);
    let mut spare: Vec<(f64, World)> = Vec::new();
    for _ in 0..samples.saturating_mul(DRAWS_PER_SAMPLE) {
        if worlds.len() == samples {
            break;
        }
        let mut world = hidden.sample(&mut rng);
        let likelihood = likelihood(view, &world);
        let u = f64::from(accept.next_u32()) / (f64::from(u32::MAX) + 1.0);
        if u < likelihood {
            put_away(view, hidden, &mut world);
            worlds.push(world);
        } else if spare.len() < samples {
            spare.push((likelihood, world));
        } else if let Some(worst) = spare.iter_mut().min_by(|a, b| a.0.total_cmp(&b.0))
            && worst.0 < likelihood
        {
            *worst = (likelihood, world);
        }
    }
    spare.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, mut world) in spare.into_iter().take(samples - worlds.len()) {
        put_away(view, hidden, &mut world);
        worlds.push(world);
    }
    worlds
}
