// SPDX-License-Identifier: EUPL-1.2

//! Requested card recommendation at any card-play decision of a Farbspiel or
//! Grand, for the declarer and for a defender (#720, #744).
//!
//! The card is the best option of the shared analysis ([`Explanation`]), not
//! a bot rule. The plan and the cited cards come from
//! [`skat_analysis::play`] and only name cards of the permitted view; where a
//! missing Trumpf lies is never inferred. Where the analysis cannot rank,
//! a fact-based suggestion is explicitly marked uncertain. The structure
//! holds no text; frontends translate it (`assets/i18n/`).

use skat_analysis::play::{self, PlayFacts};
use skat_core::{Action, Card, CardSet, PlayerView};

pub use skat_analysis::play::{
    CountEffect, CountFacts, CountGoal, PlayPlan, is_opening_lead, is_requestable,
};

use crate::{Explanation, Judgement, Status, Verdict};

/// How firmly the analysis backs the recommended card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayConfidence {
    /// The card is better than every other legal card beyond the noise
    /// margin (still a model estimate, not a proof).
    Clear,
    /// The listed cards are equivalent within the noise margin.
    Close,
    /// The work budget ran out: estimates over the finished distributions.
    Provisional,
    /// No analysis estimate was available; the suggestion rests on visible facts.
    Unranked,
}

/// A recommended card with the cards that support it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlayRecommendation {
    /// The recommended legal card.
    pub card: Card,
    /// The plan the card fits; `None` if no reliable reason exists.
    pub plan: Option<PlayPlan>,
    /// How firmly the analysis backs the card.
    pub confidence: PlayConfidence,
    /// Other legal cards the analysis rates as good (equivalent); only with
    /// [`PlayConfidence::Close`].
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
    /// The card currently winning the trick, cited by the plan.
    pub table_card: Option<Card>,
    /// The plan holds in every admissible distribution of the hidden cards.
    pub sure: bool,
    /// The own Zehn kept back by [`PlayPlan::GuardTen`].
    pub ten: Option<Card>,
    /// A legal card retained for later, when the plan cites one.
    pub kept_card: Option<Card>,
    /// Highest unseen card of the led suit ([`PlayPlan::LeadThrough`],
    /// [`PlayPlan::LeadToPartner`]); position only, not where it lies.
    pub top_unseen: Option<Card>,
    /// Ass and Zehn of another suit, both unseen, with the declarer playing
    /// directly behind ([`PlayPlan::LeadThrough`]): a suit to avoid leading.
    pub fork: Option<[Card; 2]>,
    /// Every card was seen in the analysis (God Mode); the cited cards are
    /// still only the permitted view.
    pub known: bool,
    /// The count from the fourth trick on (#769): Augen won, still out, the
    /// threshold that matters and what the card does to it.
    pub count: Option<CountLine>,
}

/// The count line of a recommendation: the facts of the permitted view with
/// the outstanding Asse and Zehnen ordered for citing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CountLine {
    /// The viewing seat plays the declarer (counts alone, not with a partner).
    pub declarer: bool,
    /// Augen won so far by the own party.
    pub own: u8,
    /// Augen still out (not in the own hand, not played, not the own Skat).
    pub out: u8,
    /// The threshold that matters now.
    pub goal: CountGoal,
    /// The goal's Augen; 0 without a goal.
    pub target: u8,
    /// Augen still missing for the goal.
    pub need: u8,
    /// Outstanding Asse and Zehnen, highest first.
    pub high_out: Vec<Card>,
    /// The cards of the trick including the recommended card (Trumpf first,
    /// then by suit): the Augen the trick brings.
    pub trick: Vec<Card>,
    /// What the card does to the count.
    pub effect: CountEffect,
}

/// What the coach answers to a request at a card-play decision.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayAdvice {
    /// A recommended card.
    Recommended(Box<PlayRecommendation>),
    /// The analysis could not rank the cards: no recommendation is invented.
    Undecided,
}

/// The recommendation for the card to play of `view` from its finished
/// `explanation`; `None` outside a requestable decision, for an explanation of
/// another decision or one that is not finished.
pub fn recommend(view: &PlayerView, explanation: &Explanation) -> Option<PlayAdvice> {
    if !is_requestable(view)
        || explanation.seat != view.seat
        || explanation.actions != view.legal_actions
        || !matches!(
            explanation.status,
            Status::Complete | Status::BudgetExhausted
        )
    {
        return None;
    }
    // At a Kontra turn the cards are compared with each other only: saying
    // Kontra changes the stakes, not the best card (#754).
    let cards_only = explanation
        .actions
        .iter()
        .any(|a| !matches!(a, Action::Play(_)));
    let mut equivalents: Vec<Card> = Vec::new();
    let (ranked, verdict) = if cards_only {
        let plays: Vec<&crate::ComparedOption> = explanation
            .options
            .iter()
            .filter(|o| matches!(o.action, Action::Play(_)) && o.value.is_some())
            .collect();
        let best = plays
            .iter()
            .copied()
            .max_by(|a, b| a.value.unwrap().total_cmp(&b.value.unwrap()));
        let equal: Vec<Card> = best
            .map(|b| {
                let se = |o: &crate::ComparedOption| o.estimate.map_or(0.0, |e| e.score_std_error);
                plays
                    .iter()
                    .filter(|o| o.action != b.action)
                    .filter(|o| {
                        let gap = b.value.unwrap() - o.value.unwrap();
                        gap <= crate::TIE_POINTS
                            || gap <= crate::MARGIN_SE * (se(b).powi(2) + se(o).powi(2)).sqrt()
                    })
                    .filter_map(|o| match o.action {
                        Action::Play(c) => Some(c),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let verdict = match (best, equal.len()) {
            (None, _) => Verdict::Unknown,
            (_, 0) => Verdict::Clear,
            (_, n) => Verdict::Close {
                equivalent: n as u8,
            },
        };
        equivalents = equal;
        (best.filter(|o| o.estimate.is_some()), verdict)
    } else {
        (
            explanation
                .best()
                .filter(|o| o.estimate.is_some() && explanation.verdict != Verdict::Unknown),
            explanation.verdict,
        )
    };
    let card = if let Some(best) = ranked {
        let Action::Play(card) = best.action else {
            return Some(PlayAdvice::Undecided);
        };
        card
    } else {
        // Prefer a concrete detected plan to the general retention trade-off.
        let cards = view.legal_actions.iter().filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        });
        let mut fallback = None;
        let mut detected = None;
        for c in cards {
            if let Some(f) = play::facts(view, c) {
                if fallback.is_none_or(|old: Card| c.augen() < old.augen()) {
                    fallback = Some(c);
                }
                if f.plan != Some(PlayPlan::KeepCard) {
                    detected = Some(c);
                    break;
                }
            }
        }
        let Some(card) = detected.or(fallback) else {
            return Some(PlayAdvice::Undecided);
        };
        card
    };
    let Some(PlayFacts {
        plan,
        trumpf,
        suit_outside,
        table_card,
        sure,
        ten,
        kept_card,
        top_unseen,
        fork,
        count,
        ..
    }) = play::facts(view, card)
    else {
        return Some(PlayAdvice::Undecided);
    };
    let game = view.contract?.game;
    let ordered = |set: CardSet| -> Vec<Card> {
        let order = game.trump_order();
        let mut cards: Vec<Card> = order.into_iter().filter(|c| set.contains(*c)).collect();
        cards.extend(set.iter().filter(|c| !game.is_trump(*c)));
        cards
    };
    let confidence = match (explanation.status, verdict) {
        (_, Verdict::Unknown) => PlayConfidence::Unranked,
        (Status::BudgetExhausted, _) => PlayConfidence::Provisional,
        (_, Verdict::Close { .. }) => PlayConfidence::Close,
        _ => PlayConfidence::Clear,
    };
    let equivalent = if confidence == PlayConfidence::Close && cards_only {
        equivalents
    } else if confidence == PlayConfidence::Close {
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
    Some(PlayAdvice::Recommended(Box::new(PlayRecommendation {
        card,
        plan,
        confidence,
        equivalent,
        own_trumpf: ordered(trumpf.own),
        missing_trumpf: ordered(trumpf.unseen),
        discarded_trumpf: ordered(trumpf.own_skat),
        skat_unknown: trumpf.skat_unknown,
        suit_outside: ordered(suit_outside),
        table_card,
        sure,
        ten,
        kept_card,
        top_unseen,
        fork,
        known: explanation.basis.known,
        count: count.map(|c| CountLine {
            declarer: c.declarer,
            own: c.own,
            out: c.out,
            goal: c.goal,
            target: c.target,
            need: c.need,
            high_out: ordered(c.high_out),
            trick: ordered(c.trick),
            effect: c.effect,
        }),
    })))
}
