// SPDX-License-Identifier: EUPL-1.2

//! Exact facts behind a Farbspiel declarer's opening lead (#720).
//!
//! The recommended card comes from [`crate::analyze`]; this module only
//! decides which plan a card can honestly be named for and which cards of
//! the permitted view support it. Both plans are definitions, not claims
//! about the outcome:
//!
//! - [`LeadPlan::DrawTrumpf`]: the card is Trumpf and some Trumpf are not in
//!   the own hand. Where they are (a defender or the unseen Skat) is not
//!   known and never inferred.
//! - [`LeadPlan::CashMaster`]: the card is a side-suit card that no card
//!   still outside the own hand beats in its suit (an Ass, or a Zehn whose
//!   Ass is in the own hand). A defender void in that suit can still trump
//!   it.
//!
//! Any other card has no plan: the analysis prefers it, but no reliable
//! reason is available and none is invented.

use skat_core::{Card, CardSet, GameType, Phase, PlayerView};

use crate::knowledge::{Knowledge, TrumpfSets};

/// The plan a lead card can be named for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LeadPlan {
    /// Lead Trumpf while Trumpf are missing from the own hand.
    DrawTrumpf,
    /// Cash a side-suit card nothing outside the own hand beats in its suit.
    CashMaster,
}

/// The cards of the permitted view that support a lead card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LeadFacts {
    /// The led card.
    pub card: Card,
    /// The plan it fits; `None` if no reliable reason exists.
    pub plan: Option<LeadPlan>,
    /// Where the Trumpf are, as far as the declarer knows.
    pub trumpf: TrumpfSets,
    /// Cards of the led side suit outside the own hand, played cards and the
    /// own discard excluded (empty for Trumpf leads).
    pub suit_outside: CardSet,
}

/// `true` at a Farbspiel declarer's own opening lead with a real choice: the
/// declarer leads the first trick, at least two cards are legal and the
/// contract is a suit game.
pub fn is_opening_lead(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.declarer == Some(view.seat)
        && view.current_seat == Some(view.seat)
        && view.tricks.is_empty()
        && view.current_trick.cards.iter().all(Option::is_none)
        && matches!(view.contract.map(|c| c.game), Some(GameType::Farbe(_)))
        && view
            .legal_actions
            .iter()
            .filter(|a| matches!(a, skat_core::Action::Play(_)))
            .count()
            >= 2
}

/// The supporting facts for leading `card` from `view`; `None` unless
/// [`is_opening_lead`] holds and `card` is legal.
pub fn facts(view: &PlayerView, card: Card) -> Option<LeadFacts> {
    if !is_opening_lead(view) || !view.legal_actions.contains(&skat_core::Action::Play(card)) {
        return None;
    }
    let knowledge = Knowledge::from_view(view);
    let game = knowledge.game?;
    let trumpf = knowledge.trumpf_sets()?;
    let (plan, suit_outside) = if game.is_trump(card) {
        let plan = (!trumpf.unseen.is_empty()).then_some(LeadPlan::DrawTrumpf);
        (plan, CardSet::EMPTY)
    } else {
        let suit = game.cards_of(game.follow(card));
        let outside = suit - knowledge.own - knowledge.played - knowledge.known_elsewhere;
        let plan = knowledge.is_master(card).then_some(LeadPlan::CashMaster);
        (plan, outside)
    };
    Some(LeadFacts {
        card,
        plan,
        trumpf,
        suit_outside,
    })
}
