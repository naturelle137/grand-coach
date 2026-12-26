// SPDX-License-Identifier: EUPL-1.2

//! Card reading advice: which one or two hidden cards decide the line, where
//! they probably sit and why (`docs/coach.md`).
//!
//! The coach only selects. Likelihood, evidence and stake are computed by
//! `skat-analysis` ([`skat_analysis::reading`]) from the same weighted
//! distributions as the option comparison.

use skat_analysis::Analysis;
use skat_analysis::reading::CardReading;
use skat_core::{GameType, PlayerView};

/// A hidden card is decisive when knowing its place is worth at least this
/// many Seeger-Fabian points in expectation.
pub const DECISIVE_POINTS: f64 = 2.0;

/// The advice names at most this many cards.
pub const MAX_CARDS: usize = 2;

/// The decisive readings of `analysis`, most valuable first. Empty if no
/// hidden card with a likely place changes the best action.
///
/// In Null one card's place rarely has a stake of its own, yet the low and
/// high cards still to come decide the game. There a free line names a card
/// that a play signal places in a suit `view` still holds, the led suit
/// first.
pub fn decisive(analysis: &Analysis, view: &PlayerView) -> Vec<CardReading> {
    let mut out: Vec<CardReading> = analysis
        .readings
        .iter()
        .filter(|r| r.stake >= DECISIVE_POINTS)
        .take(MAX_CARDS)
        .copied()
        .collect();
    if view.contract.is_none_or(|c| c.game != GameType::Null) {
        return out;
    }
    let mut signals: Vec<CardReading> = analysis
        .readings
        .iter()
        .filter(|r| r.stake < DECISIVE_POINTS && r.is_null_signal())
        .filter(|r| view.hand.iter().any(|c| c.suit() == r.card.suit()))
        .copied()
        .collect();
    let led = view.current_trick.led().map(|c| c.suit());
    signals.sort_by(|a, b| {
        (Some(b.card.suit()) == led)
            .cmp(&(Some(a.card.suit()) == led))
            .then(b.chance.total_cmp(&a.chance))
            .then(a.card.index().cmp(&b.card.index()))
    });
    // Two cards shown by the same play say one thing.
    for r in signals {
        if out.len() < MAX_CARDS && out.iter().all(|o| o.cause != r.cause) {
            out.push(r);
        }
    }
    out
}
