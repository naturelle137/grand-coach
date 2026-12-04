// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for the two original counting families (#681). Each
//! generator draws a legal deal from a seed, lets the deterministic baseline
//! opponent play every seat and returns the permitted view of a seat to play a
//! card after at least one completed trick of a non-Ouvert Farbspiel or
//! Grand, the catalogue's own counting question and the family, as a
//! [`FreshPosition`]. Contract: `docs/practice-catalogue.md`.
//!
//! * [`remaining_trumpf_position`]: how many Trumpf are outside the viewer's
//!   hand, the played cards and a known own Skat
//!   ([`PracticeFamily::RemainingTrumpf`]).
//! * [`proven_void_position`]: how many other seats are publicly proven void
//!   in a named follow class ([`PracticeFamily::ProvenVoid`]). The class has
//!   either a proven void or, as the boundary, another seat played a card of
//!   it without following the led class, which proves nothing about it.
//!
//! The answers are the shared [`derive`]. Each generator tries at most
//! [`ATTEMPTS`] deals (`seed`, `seed + 1`, ...) and returns `None` when none
//! yields a position. Among the supported moments of a deal the seed picks
//! one. Only the acting seat's permitted view, the question and the family are
//! returned: no answer, seed or hidden card.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::Knowledge;
use skat_analysis::counting::{QuestionKind, derive};
use skat_core::{Follow, Game, GameType, Phase, PlayerView, RuleConfig, Suit};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// Draw a deal from `seed` and return a moment the seat to play is asked how
/// many Trumpf are outside; the seed picks the moment. `None` when no attempt
/// yields one.
pub fn remaining_trumpf_position(seed: u64) -> Option<FreshPosition> {
    position(seed, PracticeFamily::RemainingTrumpf, |_| {
        vec![QuestionKind::TrumpfOutside]
    })
}

/// Draw a deal from `seed` and return a moment the seat to play is asked how
/// many other seats are proven void in a follow class; the seed picks the
/// moment and class. `None` when no attempt yields one.
pub fn proven_void_position(seed: u64) -> Option<FreshPosition> {
    position(seed, PracticeFamily::ProvenVoid, |view| {
        let knowledge = Knowledge::from_view(view);
        std::iter::once(Follow::Trumpf)
            .chain(Suit::ALL.map(Follow::Farbe))
            .map(|class| QuestionKind::ProvenVoids { class })
            .filter(|&kind| {
                let QuestionKind::ProvenVoids { class } = kind else {
                    return false;
                };
                derive(&knowledge, kind)
                    .is_some_and(|d| d.expected() > 0 || discarded_without_proof(view, class))
            })
            .collect()
    })
}

/// Whether another seat played a card of `class` to a trick led in another
/// class: such a card proves nothing about `class` itself.
fn discarded_without_proof(view: &PlayerView, class: Follow) -> bool {
    let Some(game) = view.contract.map(|c| c.game) else {
        return false;
    };
    let completed = view.tricks.iter().map(|t| (t.leader, t.cards.map(Some)));
    let current = view
        .current_trick
        .leader
        .map(|l| (l, view.current_trick.cards));
    completed.chain(current).any(|(leader, cards)| {
        let Some(led) = cards[0].map(|c| game.follow(c)) else {
            return false;
        };
        led != class
            && cards.iter().enumerate().skip(1).any(|(i, card)| {
                skat_core::Seat::from_index(leader.index() + i) != view.seat
                    && card.is_some_and(|c| game.follow(c) == class)
            })
    })
}

fn position(
    seed: u64,
    family: PracticeFamily,
    pick: impl Fn(&PlayerView) -> Vec<QuestionKind>,
) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| from_deal(seed.wrapping_add(i), family, &pick))
}

fn from_deal(
    seed: u64,
    family: PracticeFamily,
    pick: &impl Fn(&PlayerView) -> Vec<QuestionKind>,
) -> Option<FreshPosition> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if supported(&view) {
            let knowledge = Knowledge::from_view(&view);
            for kind in pick(&view) {
                if derive(&knowledge, kind).is_some() {
                    found.push((view.clone(), kind));
                }
            }
        }
        game.apply(BaselineOpponent.decide(&view)?).ok()?;
    }
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    let (view, kind) = found.swap_remove(usize::try_from(seed % n).ok()?);
    Some(FreshPosition::new(
        PracticePosition::live_count(view, kind),
        family,
    ))
}

/// A card to play after a completed trick of a non-Ouvert Farbspiel or Grand.
fn supported(view: &PlayerView) -> bool {
    view.contract
        .is_some_and(|c| c.game != GameType::Null && !c.ouvert)
        && view.phase == Phase::Spiel
        && view.current_seat == Some(view.seat)
        && !view.tricks.is_empty()
}
