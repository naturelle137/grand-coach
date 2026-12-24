// SPDX-License-Identifier: EUPL-1.2

//! Requested Kontra and Re advice (#754), and the debrief of a clear gap.
//!
//! The call is read off the shared analysis ([`Explanation`]): the option
//! that says Kontra (or Re) against the best way not to, valued by the same
//! expected points ([`skat_analysis::utility`]) and compared with the same
//! noise margin as every other decision. Without a Kontra the best card
//! stays the reference (the double-dummy value of the position does not
//! change, only the stakes), so the call is isolated from the card choice.
//! The cards named are the own cards of the permitted view; no hidden card
//! is ever cited. Positions within the noise margin are stated as
//! uncertain. The structure holds no text; frontends translate it.

use skat_analysis::hand::null_risk_cards;
use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Rank};

use crate::{ComparedOption, Explanation, MARGIN_SE, Status, TIE_POINTS, WEAK_POINTS};

/// Which call the decision offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KontraCall {
    /// A defender may say Kontra.
    Kontra,
    /// The declarer may answer Kontra with Re.
    Re,
}

/// How firmly the analysis backs the advised call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KontraConfidence {
    /// Better than the other call beyond the noise margin (still a model
    /// estimate, not a proof).
    Clear,
    /// Both calls are equal within the noise margin: neither is a mistake.
    Uncertain,
    /// The declarer is the clear favourite although the expected points
    /// alone lean to Kontra: no Kontra.
    Favourite,
    /// The work budget ran out: estimates over the finished distributions.
    Provisional,
}

/// The one reason, a reading of how often the declarer wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KontraReason {
    /// The declarer wins in fewer than [`EVEN_LOW`] percent.
    DeclarerLoses,
    /// The declarer wins in [`EVEN_LOW`] to [`EVEN_HIGH`] percent.
    Even,
    /// The declarer wins in more than [`EVEN_HIGH`] percent.
    DeclarerWins,
}

/// Declarer win share (percent) below which the declarer is "losing".
pub const EVEN_LOW: u8 = 45;
/// Declarer win share (percent) above which the declarer is "winning".
pub const EVEN_HIGH: u8 = 55;

/// The own cards that decide the call, all from the permitted view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KontraCards {
    /// Own Trumpf, highest first (Buben included; none in Null).
    pub trumpf: Vec<Card>,
    /// Own side-suit Asse and Zehnen (not in Null).
    pub heavy: Vec<Card>,
    /// Null: own cards that can be forced to take a trick (declarer) or the
    /// lowest own cards the declarer has to play under (defender).
    pub null: Vec<Card>,
    /// The two strongest own cards, named when nothing else applies.
    pub strongest: Vec<Card>,
}

/// Advice for a Kontra or Re decision, plain data for the frontend to word.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KontraAdvice {
    /// The call offered.
    pub call: KontraCall,
    /// The advised call is to say it (Kontra, Re); otherwise not.
    pub say: bool,
    /// How firmly the analysis backs it.
    pub confidence: KontraConfidence,
    /// The game.
    pub game: GameType,
    /// Ouvert is played.
    pub ouvert: bool,
    /// The learner is the declarer.
    pub declarer: bool,
    /// The own cards that decide it.
    pub cards: KontraCards,
    /// The reason.
    pub reason: KontraReason,
    /// Share of the sampled distributions in which the declarer wins, in
    /// percent.
    pub declarer_percent: u8,
    /// The declarer's expected game points if the call is said.
    pub points_with: i32,
    /// The declarer's expected game points if it is not said.
    pub points_without: i32,
    /// Every card was seen in the analysis (God Mode); the cards named are
    /// still only the permitted view.
    pub known: bool,
}

/// A clear gap found after the game.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KontraDebrief {
    /// The call that was offered.
    pub call: KontraCall,
    /// The better choice was to say it (the learner did not).
    pub better_say: bool,
    /// The learner was the declarer.
    pub declarer: bool,
    /// Share of the sampled distributions in which the declarer wins, in
    /// percent.
    pub declarer_percent: u8,
    /// The declarer's expected game points with the call.
    pub points_with: i32,
    /// The declarer's expected game points without it.
    pub points_without: i32,
    /// The reason.
    pub reason: KontraReason,
}

/// The call `view` offers; `None` unless it is the seat's own Kontra or Re
/// decision (a card turn with Kontra legal, the Ouvert Kontra round, or the
/// declarer's answer).
pub fn call_of(view: &PlayerView) -> Option<KontraCall> {
    if view.phase != Phase::Spiel
        || view.declarer.is_none()
        || view.current_seat != Some(view.seat)
        || view.contract.is_none()
    {
        return None;
    }
    let has = |a: Action| view.legal_actions.contains(&a);
    if has(Action::Re) {
        Some(KontraCall::Re)
    } else if has(Action::Kontra) {
        Some(KontraCall::Kontra)
    } else {
        None
    }
}

/// `true` at an own Kontra or Re decision.
pub fn is_requestable(view: &PlayerView) -> bool {
    call_of(view).is_some()
}

/// The two options a call is decided between.
struct Split<'a> {
    call: KontraCall,
    say: &'a ComparedOption,
    without: &'a ComparedOption,
    /// Value of saying minus value of not saying.
    diff: f64,
    /// Noise margin of `diff`.
    margin: f64,
}

fn split<'a>(view: &PlayerView, e: &'a Explanation) -> Option<Split<'a>> {
    let call = call_of(view)?;
    if e.seat != view.seat || e.actions != view.legal_actions {
        return None;
    }
    let (say_action, no_action) = match call {
        KontraCall::Re => (Action::Re, Action::KeinRe),
        KontraCall::Kontra => (Action::Kontra, Action::KeinKontra),
    };
    let ranked = |o: &&ComparedOption| o.estimate.is_some() && o.value.is_some();
    let say = e.option(say_action).filter(ranked)?;
    // Not saying it: its own option (Ouvert round, Re), or at a card turn
    // the best card.
    let without = if e.actions.contains(&no_action) {
        e.option(no_action).filter(ranked)?
    } else {
        e.options
            .iter()
            .filter(|o| matches!(o.action, Action::Play(_)))
            .filter(ranked)
            .max_by(|a, b| a.value.unwrap().total_cmp(&b.value.unwrap()))?
    };
    let (a, b) = (say.estimate?, without.estimate?);
    Some(Split {
        call,
        say,
        without,
        diff: say.value? - without.value?,
        margin: MARGIN_SE * (a.score_std_error.powi(2) + b.score_std_error.powi(2)).sqrt(),
    })
}

/// A defender says no Kontra against a clear favourite, whatever the
/// expected points say. A lost game counts double, so they favour Kontra up
/// to a declarer win share of two thirds, which is far inside the error of
/// a double-dummy estimate over sampled hands.
fn favourite(call: KontraCall, declarer_percent: u8) -> bool {
    call == KontraCall::Kontra && declarer_percent > EVEN_HIGH
}

fn percent(chance: f64) -> u8 {
    (chance * 100.0).round().clamp(0.0, 100.0) as u8
}

fn reading(declarer_percent: u8) -> KontraReason {
    if declarer_percent < EVEN_LOW {
        KontraReason::DeclarerLoses
    } else if declarer_percent > EVEN_HIGH {
        KontraReason::DeclarerWins
    } else {
        KontraReason::Even
    }
}

/// Share of distributions the declarer wins, from the estimate of the
/// deciding seat's party.
fn declarer_percent(view: &PlayerView, win_chance: f64) -> u8 {
    let own = view.declarer == Some(view.seat);
    percent(if own { win_chance } else { 1.0 - win_chance })
}

/// The own cards that decide the call.
pub fn cards_of(view: &PlayerView) -> KontraCards {
    let Some(game) = view.contract.map(|c| c.game) else {
        return KontraCards::default();
    };
    let hand = view.hand;
    let order = game.trump_order();
    let trumpf: Vec<Card> = order.into_iter().filter(|c| hand.contains(*c)).collect();
    let mut cards = KontraCards::default();
    if game == GameType::Null {
        if view.declarer == Some(view.seat) {
            cards.null = null_risk_cards(hand).iter().collect();
        } else {
            let mut low: Vec<Card> = hand
                .iter()
                .filter(|c| matches!(c.rank(), Rank::Sieben | Rank::Acht | Rank::Neun))
                .collect();
            if low.is_empty() {
                low = hand.iter().collect();
            }
            low.sort_by_key(|c| (null_rank(*c), c.suit() as u8));
            low.truncate(3);
            cards.null = low;
        }
    } else {
        cards.trumpf = trumpf;
        cards.heavy = hand
            .iter()
            .filter(|c| !game.is_trump(*c) && matches!(c.rank(), Rank::Ass | Rank::Zehn))
            .collect();
        cards
            .heavy
            .sort_by_key(|c| (c.suit() as u8, std::cmp::Reverse(c.augen())));
    }
    let strong = |set: CardSet| -> Vec<Card> {
        let mut all: Vec<Card> = set.iter().collect();
        all.sort_by_key(|c| {
            (
                std::cmp::Reverse(u8::from(game.is_trump(*c))),
                std::cmp::Reverse(c.augen()),
                c.suit() as u8,
            )
        });
        all.truncate(2);
        all
    };
    if cards.trumpf.is_empty() && cards.heavy.is_empty() && cards.null.is_empty() {
        cards.strongest = strong(hand);
    }
    cards
}

fn null_rank(card: Card) -> usize {
    [
        Rank::Sieben,
        Rank::Acht,
        Rank::Neun,
        Rank::Zehn,
        Rank::Bube,
        Rank::Dame,
        Rank::Koenig,
        Rank::Ass,
    ]
    .iter()
    .position(|&r| r == card.rank())
    .unwrap_or(0)
}

/// The advice for the Kontra or Re decision of `view` from its finished
/// `explanation`; `None` outside such a decision, for an explanation of
/// another decision, one that is not finished or that cannot rank the two
/// calls.
pub fn advise(view: &PlayerView, explanation: &Explanation) -> Option<KontraAdvice> {
    if !matches!(
        explanation.status,
        Status::Complete | Status::BudgetExhausted
    ) {
        return None;
    }
    let s = split(view, explanation)?;
    let contract = view.contract?;
    let (say, without) = (s.say.estimate?, s.without.estimate?);
    let uncertain = s.diff.abs() <= s.margin.max(TIE_POINTS);
    let share = declarer_percent(view, without.win_chance);
    let vetoed = s.diff > 0.0 && favourite(s.call, share);
    let confidence = if explanation.status == Status::BudgetExhausted {
        KontraConfidence::Provisional
    } else if vetoed {
        KontraConfidence::Favourite
    } else if uncertain {
        KontraConfidence::Uncertain
    } else {
        KontraConfidence::Clear
    };
    Some(KontraAdvice {
        call: s.call,
        say: s.diff > 0.0 && !vetoed,
        confidence,
        game: contract.game,
        ouvert: contract.ouvert,
        declarer: view.declarer == Some(view.seat),
        cards: cards_of(view),
        reason: reading(share),
        declarer_percent: share,
        points_with: say.expected_game_points.round() as i32,
        points_without: without.expected_game_points.round() as i32,
        known: explanation.basis.known,
    })
}

/// A clear gap of the own Kontra or Re decision, judged after the game
/// from the `action` played (`Kontra`/`Re`, or anything else: not said). Only
/// a complete, sampled, finished analysis whose gap reaches [`WEAK_POINTS`]
/// and exceeds the noise margin counts; anything else is not mentioned.
pub fn debrief(
    view: &PlayerView,
    explanation: &Explanation,
    action: Action,
) -> Option<KontraDebrief> {
    let e = explanation;
    let reliable = e.status == Status::Complete
        && !e.basis.known
        && e.basis.finished == e.basis.planned
        && (e.basis.enumerated || e.basis.effective_samples >= 20.0);
    if !reliable {
        return None;
    }
    let s = split(view, e)?;
    let said = matches!(action, Action::Kontra | Action::Re);
    let clear = s.diff.abs() >= WEAK_POINTS && s.diff.abs() > s.margin;
    if !clear || (s.diff > 0.0) == said {
        return None;
    }
    let share = declarer_percent(view, s.without.estimate?.win_chance);
    // Neither call is praised or blamed where the advice overrules the
    // expected points.
    if s.diff > 0.0 && favourite(s.call, share) {
        return None;
    }
    Some(KontraDebrief {
        call: s.call,
        better_say: s.diff > 0.0,
        declarer: view.declarer == Some(view.seat),
        declarer_percent: share,
        points_with: s.say.estimate?.expected_game_points.round() as i32,
        points_without: s.without.estimate?.expected_game_points.round() as i32,
        reason: reading(share),
    })
}
