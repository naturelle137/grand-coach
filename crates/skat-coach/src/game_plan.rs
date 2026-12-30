// SPDX-License-Identifier: EUPL-1.2

//! The requested plan for the whole game (#833).
//!
//! The facts come from [`skat_analysis::game_plan`]; the first step is the
//! card of the card advice ([`crate::play::recommend`], for Null the
//! declarer's ranking), so plan and recommendation cannot disagree. The
//! structure holds no text; frontends translate it (`assets/i18n/`).

use skat_analysis::game_plan;
pub use skat_analysis::game_plan::{
    Approach, Broken, Declaring, Defending, GamePlan, NullOpening, Opening, PlanBody, ShortSuit,
    TrumpfPlan, is_requestable,
};
use skat_analysis::null_declarer::Declarer;
use skat_core::{Action, Card, GameType, PlayerView};

use crate::Explanation;
use crate::play::{PlayAdvice, recommend};

/// A plan with what its first step rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlanAdvice {
    /// The plan.
    pub plan: GamePlan,
    /// The Null declarer's card with its reason.
    pub null: Option<Declarer>,
    /// The first step was chosen with every card seen (God Mode); the plan
    /// itself still reads only the permitted view.
    pub known: bool,
}

/// The plan of `view` from the finished analysis of this decision; `null` is
/// a Null declarer's advice. `None` unless [`is_requestable`] holds.
pub fn advise(
    view: &PlayerView,
    explanation: &Explanation,
    null: Option<Declarer>,
    seed: u64,
) -> Option<PlanAdvice> {
    let game = view.contract?.game;
    let legal: Vec<Card> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect();
    let first = if let [only] = legal[..] {
        Some(only)
    } else if game == GameType::Null {
        null.map(|n| n.card)
    } else {
        match recommend(view, explanation) {
            Some(PlayAdvice::Recommended(r)) => Some(r.card),
            _ => None,
        }
    };
    Some(PlanAdvice {
        plan: game_plan::plan(view, first, seed)?,
        null: null.filter(|_| game == GameType::Null),
        known: explanation.basis.known,
    })
}
