// SPDX-License-Identifier: EUPL-1.2

//! Card reading advice: which one or two hidden cards decide the line, where
//! they probably sit and why (`docs/coach.md`).
//!
//! The coach only selects. Likelihood, evidence and stake are computed by
//! `skat-analysis` ([`skat_analysis::reading`]) from the same weighted
//! distributions as the option comparison.

use skat_analysis::Analysis;
use skat_analysis::reading::CardReading;

/// A hidden card is decisive when knowing its place is worth at least this
/// many Seeger-Fabian points in expectation.
pub const DECISIVE_POINTS: f64 = 2.0;

/// The advice names at most this many cards.
pub const MAX_CARDS: usize = 2;

/// The decisive readings of `analysis`, most valuable first. Empty if no
/// hidden card with a likely place changes the best action.
pub fn decisive(analysis: &Analysis) -> Vec<CardReading> {
    analysis
        .readings
        .iter()
        .filter(|r| r.stake >= DECISIVE_POINTS)
        .take(MAX_CARDS)
        .copied()
        .collect()
}
