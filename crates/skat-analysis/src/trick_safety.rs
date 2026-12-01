// SPDX-License-Identifier: EUPL-1.2

//! Exact ability of later defenders to beat a declarer's winning card.
//!
//! Each answer quantifies over all hidden distributions consistent with the
//! acting player's view, including hand sizes, proven voids and the known or
//! unknown Skat. Following the led class is mandatory. The three answers
//! describe the union and its higher-led-class and trumping components; they
//! do not predict a play or recommend a card. `None` refuses unsupported or
//! inconsistent positions. Only non-Ouvert Farbspiel and Grand declarers
//! leading or playing second are supported.

use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Seat};

use crate::TrickState;
use crate::mechanism::hall;
use crate::sampling::{Place, Slot, constraints};

/// Frequency of a legal beating opportunity over compatible distributions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Safety {
    /// No distribution permits it.
    Absent,
    /// Some, but not all, distributions permit it.
    Possible,
    /// Every distribution permits it.
    Certain,
}

/// Whether a later defender can beat the card, and by which mechanism.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrickSafety {
    /// Either mechanism permits a beating play.
    pub any: Safety,
    /// A higher card of the led class can beat the card.
    pub higher: Safety,
    /// A Trumpf can beat the card when the defender cannot follow a side suit.
    pub trumping: Safety,
}

// Each condition forbids cards in a hand and optionally requires one card.
fn feasible(
    slots: &[Slot],
    unseen: CardSet,
    conditions: &[(Seat, CardSet, Option<CardSet>)],
) -> bool {
    let mut slots = slots.to_vec();
    for &(seat, forbidden, _) in conditions {
        let Some(slot) = slots.iter_mut().find(|s| s.place == Place::Seat(seat)) else {
            return false;
        };
        slot.allowed -= forbidden;
    }
    fn require(
        slots: &mut [Slot],
        unseen: CardSet,
        conditions: &[(Seat, CardSet, Option<CardSet>)],
    ) -> bool {
        let Some((&(seat, _, required), rest)) = conditions.split_first() else {
            return hall(slots, unseen);
        };
        let Some(required) = required else {
            return require(slots, unseen, rest);
        };
        let Some(i) = slots
            .iter()
            .position(|s| s.place == Place::Seat(seat) && s.size > 0)
        else {
            return false;
        };
        for card in required & unseen & slots[i].allowed {
            slots[i].size -= 1;
            let found = require(slots, unseen - CardSet::single(card), rest);
            slots[i].size += 1;
            if found {
                return true;
            }
        }
        false
    }
    require(&mut slots, unseen, conditions)
}

/// Exact answers for `card` from the declarer's permitted view.
pub fn trick_safety(view: &PlayerView, card: Card) -> Option<TrickSafety> {
    let contract = view.contract?;
    let game = contract.game;
    if contract.ouvert
        || game == GameType::Null
        || view.phase != Phase::Spiel
        || view.declarer != Some(view.seat)
        || view.current_seat != Some(view.seat)
        || !view.hand.contains(card)
        || !view.legal_actions.contains(&Action::Play(card))
    {
        return None;
    }
    let before = view.current_trick.len();
    if before > 1 || !TrickState::of(game, &view.current_trick).beaten_by(game, card) {
        return None;
    }
    let leader = if before == 0 {
        view.seat
    } else {
        view.current_trick.leader?
    };
    if Seat::from_index(leader.index() + before) != view.seat {
        return None;
    }
    let later: Vec<_> = (before + 1..3)
        .map(|i| Seat::from_index(leader.index() + i))
        .collect();
    let (_, unseen, slots) = constraints(view).ok()?;
    if !hall(&slots, unseen) {
        return None;
    }
    let led = view.current_trick.led().unwrap_or(card);
    let class = game.cards_of(game.follow(led));
    let higher: CardSet = class.iter().filter(|&c| game.beats(c, card, led)).collect();
    let trumps: CardSet = if game.is_trump(led) {
        CardSet::EMPTY
    } else {
        game.trumps()
            .iter()
            .filter(|&c| game.beats(c, card, led))
            .collect()
    };
    let exists = |forbid: CardSet, require: CardSet| {
        later
            .iter()
            .any(|&s| feasible(&slots, unseen, &[(s, forbid, Some(require))]))
    };
    let higher_possible = exists(CardSet::EMPTY, higher);
    let trump_possible = exists(class, trumps);
    let no_higher = feasible(
        &slots,
        unseen,
        &later.iter().map(|&s| (s, higher, None)).collect::<Vec<_>>(),
    );
    // No trumping: for each defender either follow the led class or hold no
    // beating Trumpf. Combine both seats before checking feasibility.
    let no_opportunity = |forbid_higher: bool, forbid_trumping: bool| {
        (0..(1 << later.len())).any(|mask| {
            let conditions: Vec<_> = later
                .iter()
                .enumerate()
                .map(|(i, &s)| {
                    let mut forbid = if forbid_higher {
                        higher
                    } else {
                        CardSet::EMPTY
                    };
                    let required = if forbid_trumping && mask & (1 << i) != 0 {
                        Some(class)
                    } else {
                        if forbid_trumping {
                            forbid |= trumps;
                        }
                        None
                    };
                    (s, forbid, required)
                })
                .collect();
            feasible(&slots, unseen, &conditions)
        })
    };
    let status = |possible: bool, absent: bool| {
        if !possible {
            Safety::Absent
        } else if absent {
            Safety::Possible
        } else {
            Safety::Certain
        }
    };
    Some(TrickSafety {
        any: status(
            higher_possible || trump_possible,
            no_opportunity(true, true),
        ),
        higher: status(higher_possible, no_higher),
        trumping: status(trump_possible, no_opportunity(false, true)),
    })
}
