// SPDX-License-Identifier: EUPL-1.2

//! Requested recommendation for a Farbspiel declarer's opening lead (#720).
//!
//! The card is the best option of the shared analysis ([`Explanation`]), not
//! a bot rule. The plan and the cited cards come from
//! [`skat_analysis::lead`] and only name cards of the permitted view; where a
//! missing Trumpf lies is never inferred. A card without a verifiable plan is
//! still named (the analysis prefers it) but carries no reason. The structure
//! holds no text; frontends translate it (`assets/i18n/`).

use skat_analysis::lead::{self, LeadFacts};
use skat_core::{Action, Card, CardSet, GameType, PlayerView};

pub use skat_analysis::lead::{LeadPlan, is_opening_lead};

use crate::{Explanation, Judgement, Status, Verdict};

/// How firmly the analysis backs the recommended card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LeadConfidence {
    /// The card is better than every other legal card beyond the noise
    /// margin (still a model estimate, not a proof).
    Clear,
    /// The listed cards are equivalent within the noise margin.
    Close,
    /// The work budget ran out: estimates over the finished distributions.
    Provisional,
}

/// A recommended opening lead with the cards that support it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LeadRecommendation {
    /// The recommended legal card.
    pub card: Card,
    /// The plan the card fits; `None` if no reliable reason exists.
    pub plan: Option<LeadPlan>,
    /// How firmly the analysis backs the card.
    pub confidence: LeadConfidence,
    /// Other legal cards the analysis rates as good (equivalent); only with
    /// [`LeadConfidence::Close`].
    pub equivalent: Vec<Card>,
    /// Own Trumpf, highest first.
    pub own_trumpf: Vec<Card>,
    /// Trumpf not in the own hand: in a defender's hand or, if
    /// `skat_unknown`, in the Skat. Highest first.
    pub missing_trumpf: Vec<Card>,
    /// Trumpf in the own discarded Skat, highest first.
    pub discarded_trumpf: Vec<Card>,
    /// The Skat is not known (Hand game), so a missing Trumpf may lie there.
    pub skat_unknown: bool,
    /// Cards of the led side suit outside the own hand (side-suit leads).
    pub suit_outside: Vec<Card>,
    /// Every card was seen in the analysis (God Mode); the cited cards are
    /// still only the permitted view.
    pub known: bool,
}

/// What the coach answers to a request at an opening lead.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LeadAdvice {
    /// A recommended card.
    Recommended(Box<LeadRecommendation>),
    /// The analysis could not rank the cards: no recommendation is invented.
    Undecided,
}

/// The recommendation for the opening lead of `view` from its finished
/// `explanation`; `None` outside an opening lead, for an explanation of
/// another decision or one that is not finished.
pub fn recommend(view: &PlayerView, explanation: &Explanation) -> Option<LeadAdvice> {
    if !is_opening_lead(view)
        || explanation.seat != view.seat
        || explanation.actions != view.legal_actions
        || !matches!(
            explanation.status,
            Status::Complete | Status::BudgetExhausted
        )
    {
        return None;
    }
    let ranked = explanation.best().filter(|o| o.estimate.is_some());
    let (Some(best), false) = (ranked, explanation.verdict == Verdict::Unknown) else {
        return Some(LeadAdvice::Undecided);
    };
    let Action::Play(card) = best.action else {
        return Some(LeadAdvice::Undecided);
    };
    let Some(LeadFacts {
        plan,
        trumpf,
        suit_outside,
        ..
    }) = lead::facts(view, card)
    else {
        return Some(LeadAdvice::Undecided);
    };
    let game = view.contract?.game;
    let ordered = |set: CardSet| -> Vec<Card> {
        let order = game.trump_order();
        let mut cards: Vec<Card> = order.into_iter().filter(|c| set.contains(*c)).collect();
        cards.extend(set.iter().filter(|c| !game.is_trump(*c)));
        cards
    };
    let confidence = match (explanation.status, explanation.verdict) {
        (Status::BudgetExhausted, _) => LeadConfidence::Provisional,
        (_, Verdict::Close { .. }) => LeadConfidence::Close,
        _ => LeadConfidence::Clear,
    };
    let equivalent = if confidence == LeadConfidence::Close {
        explanation
            .options
            .iter()
            .filter(|o| o.judgement == Judgement::Equivalent)
            .filter_map(|o| match o.action {
                Action::Play(c) => Some(c),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    debug_assert!(matches!(game, GameType::Farbe(_)));
    Some(LeadAdvice::Recommended(Box::new(LeadRecommendation {
        card,
        plan,
        confidence,
        equivalent,
        own_trumpf: ordered(trumpf.own),
        missing_trumpf: ordered(trumpf.unseen),
        discarded_trumpf: ordered(trumpf.own_skat),
        skat_unknown: trumpf.skat_unknown,
        suit_outside: ordered(suit_outside),
        known: explanation.basis.known,
    })))
}
