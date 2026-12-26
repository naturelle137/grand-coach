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

use skat_analysis::equal_order::{self, Ordered};
use skat_analysis::play::{self, PlayFacts};
use skat_analysis::sampling::World;
use skat_analysis::{Budget, Cancel};
use skat_core::{Action, Card, CardSet, OmniscientView, PlayerView};

pub use skat_analysis::equal_order::{Principle, Reach};
pub use skat_analysis::play::{
    CountEffect, CountFacts, CountGoal, PlayPlan, is_opening_lead, is_requestable,
};

use crate::{CHANCE_STEP, Explanation, Judgement, Status, Verdict};

/// At most this many equally good cards are named beside the advice.
pub const NAMED_EQUALS: usize = 2;
/// Hidden distributions of the finer comparison, as a multiple of the
/// search's: more where playing every card out is cheap.
const fn finer_factor(tricks_played: usize) -> u32 {
    match tricks_played {
        0 | 1 => 1,
        2 => 2,
        _ => 4,
    }
}

/// How firmly the analysis backs the recommended card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayConfidence {
    /// The card is better than every other legal card beyond the noise
    /// margin (still a model estimate, not a proof).
    Clear,
    /// The listed cards are equivalent within the noise margin.
    Close,
    /// Several cards are equal for the game; this one alone brings the most
    /// expected Augen, and their win chances are within [`CHANCE_STEP`].
    Finer,
    /// Like [`PlayConfidence::Finer`], but the win estimates of the cards the
    /// search cannot separate differ by more than [`CHANCE_STEP`].
    Unseparated,
    /// Every legal card is as good as any other, win chances included.
    Indifferent,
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
    /// The club player's principle the card follows.
    pub principle: Option<Principle>,
    /// Who can still win the trick after the card.
    pub reach: Option<Reach>,
    /// A defender is told to lead Trumpf although a side card is rated as
    /// good: the Trumpf brings more expected Augen.
    pub trump_over_side: bool,
    /// Up to [`NAMED_EQUALS`] other cards as good as this one, none of them
    /// rejected by the principle; only with [`PlayConfidence::Close`].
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
    let tied = tied_cards(explanation);
    let mut ordered: Option<(Vec<Card>, Ordered)> = None;
    let ranked = !tied.cards.is_empty();
    let card = if ranked {
        let equals = equal_order::finer_equals(&tied.cards, &explanation.finer);
        let order = equal_order::order(view, &equals);
        let card = order.cards[0];
        ordered = Some((equals, order));
        card
    } else if tied.estimated {
        return Some(PlayAdvice::Undecided);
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
    let legal = view
        .legal_actions
        .iter()
        .filter(|a| matches!(a, Action::Play(_)))
        .count();
    let (confidence, card, equivalent, principle) = match &ordered {
        None => (PlayConfidence::Unranked, card, Vec::new(), None),
        Some((equals, order)) => {
            let provisional = explanation.status == Status::BudgetExhausted;
            // Augen into a decided trick are never a matter of habit.
            let indifferent = !provisional
                && equals.len() == legal
                && close_chances(explanation, equals)
                && !matches!(
                    order.principle,
                    Some(
                        Principle::FewestIntoLostTrick
                            | Principle::KeepAce
                            | Principle::MostIntoPartnerTrick
                    )
                );
            let confidence = if provisional {
                PlayConfidence::Provisional
            } else if indifferent {
                PlayConfidence::Indifferent
            } else if equals.len() > 1 {
                PlayConfidence::Close
            } else if tied.cards.len() > 1 {
                if close_chances(explanation, &tied.cards) {
                    PlayConfidence::Finer
                } else {
                    PlayConfidence::Unseparated
                }
            } else {
                PlayConfidence::Clear
            };
            // Where nothing depends on the card, habit picks the smallest.
            let card = if indifferent {
                equal_order::habit(view, equals)
            } else {
                card
            };
            let principle = if indifferent {
                None
            } else {
                order.principle.or_else(|| equal_order::follows(view, card))
            };
            let equivalent = if confidence == PlayConfidence::Close {
                order.cards[1..]
                    .iter()
                    .copied()
                    .filter(|&c| {
                        equal_order::as_good_in_trick(view, card, c)
                            && close_chances(explanation, &[card, c])
                            && principle.is_none_or(|p| equal_order::allows(view, p, equals, c))
                    })
                    .take(NAMED_EQUALS)
                    .collect()
            } else {
                Vec::new()
            };
            (confidence, card, equivalent, principle)
        }
    };
    let contract = view.contract?;
    let trump_over_side = view.declarer != Some(view.seat)
        && view.current_trick.is_empty()
        && contract.game.is_trump(card)
        && confidence != PlayConfidence::Clear
        && tied.cards.iter().any(|&c| !contract.game.is_trump(c));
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
    let reach = equal_order::reach(view, card);
    // A card that beats the led suit's highest unseen card cannot be taken
    // over with it.
    let top_unseen =
        top_unseen.filter(|&top| game.beats(top, card, card) && reach.is_none_or(|r| r.partner));
    Some(PlayAdvice::Recommended(Box::new(PlayRecommendation {
        card,
        plan,
        confidence,
        principle,
        reach,
        trump_over_side,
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

/// Whether the win estimates of `cards` lie within [`CHANCE_STEP`] of each
/// other. The search's tie only says it cannot separate the cards, which is no
/// ground for calling them equal when the estimates are far apart.
fn close_chances(explanation: &Explanation, cards: &[Card]) -> bool {
    let chances = cards.iter().map(|&c| {
        explanation
            .option(Action::Play(c))
            .and_then(|o| o.estimate)
            .map(|e| e.win_chance)
    });
    chances
        .collect::<Option<Vec<f64>>>()
        .is_some_and(|chances| {
            let low = chances.iter().copied().fold(f64::MAX, f64::min);
            let high = chances.iter().copied().fold(f64::MIN, f64::max);
            high - low <= CHANCE_STEP
        })
}

/// The cards the search rates as equal to its best one.
struct Tied {
    /// Best first; empty without a ranking.
    cards: Vec<Card>,
    /// Some card has an estimate.
    estimated: bool,
}

fn tied_cards(explanation: &Explanation) -> Tied {
    // At a Kontra turn the cards are compared with each other only: saying
    // Kontra changes the stakes, not the best card (#754).
    let cards_only = explanation
        .actions
        .iter()
        .any(|a| !matches!(a, Action::Play(_)));
    let plays = explanation.options.iter().filter_map(|o| match o.action {
        Action::Play(c) => Some((c, o)),
        _ => None,
    });
    let estimated = plays.clone().any(|(_, o)| o.estimate.is_some());
    let cards = if cards_only {
        let plays: Vec<_> = plays.filter(|(_, o)| o.value.is_some()).collect();
        let best = plays
            .iter()
            .copied()
            .max_by(|a, b| a.1.value.unwrap().total_cmp(&b.1.value.unwrap()));
        let se = |o: &crate::ComparedOption| o.estimate.map_or(0.0, |e| e.score_std_error);
        match best {
            Some((card, b)) if b.estimate.is_some() => std::iter::once(card)
                .chain(
                    plays
                        .iter()
                        .filter(|(c, o)| {
                            let gap = b.value.unwrap() - o.value.unwrap();
                            *c != card
                                && (gap <= crate::TIE_POINTS
                                    || gap
                                        <= crate::MARGIN_SE
                                            * (se(b).powi(2) + se(o).powi(2)).sqrt())
                        })
                        .map(|(c, _)| *c),
                )
                .collect(),
            _ => Vec::new(),
        }
    } else if explanation.verdict == Verdict::Unknown || explanation.best().is_none() {
        Vec::new()
    } else {
        plays
            .filter(|(_, o)| {
                o.estimate.is_some()
                    && matches!(o.judgement, Judgement::Best | Judgement::Equivalent)
            })
            .map(|(c, _)| c)
            .collect()
    };
    Tied { cards, estimated }
}

/// Settles which card the advice names in a finished `explanation` of a
/// requestable card decision and makes it the best option (#881): the
/// equally rated cards are compared more finely, with every card of each
/// hidden distribution seen, or in the real deal `all` (God Mode), and a club
/// player's principles pick among them. Live advice, the after-move review
/// and the drills all go through here, so they name the same card.
pub fn refine(
    view: &PlayerView,
    explanation: &mut Explanation,
    all: Option<&OmniscientView>,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) {
    if !is_requestable(view)
        || !matches!(
            explanation.status,
            Status::Complete | Status::BudgetExhausted
        )
    {
        return;
    }
    let tied = tied_cards(explanation).cards;
    if tied.len() < 2 {
        return;
    }
    compare_finer(view, explanation, &tied, all, budget, seed, cancel);
    if let Some(PlayAdvice::Recommended(r)) = recommend(view, explanation) {
        explanation.lead_with(view, r.card);
    }
}

/// [`refine`] for the review of `chosen`: the finer comparison is only paid
/// for where another card can be named.
pub fn refine_for_review(
    view: &PlayerView,
    explanation: &mut Explanation,
    chosen: Action,
    all: Option<&OmniscientView>,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) {
    if explanation
        .option(chosen)
        .is_some_and(|o| o.judgement != Judgement::Best)
    {
        refine(view, explanation, all, budget, seed, cancel);
    }
}

fn compare_finer(
    view: &PlayerView,
    explanation: &mut Explanation,
    tied: &[Card],
    all: Option<&OmniscientView>,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) {
    let samples = budget
        .samples
        .saturating_mul(finer_factor(view.tricks.len()));
    explanation.finer = equal_order::expected_augen(
        view,
        tied,
        all.map(World::from_omniscient),
        samples,
        seed,
        budget.nodes_per_task,
        cancel,
    )
    .unwrap_or_default();
}
