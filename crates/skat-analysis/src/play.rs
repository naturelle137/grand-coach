// SPDX-License-Identifier: EUPL-1.2

//! Exact facts behind a requested card recommendation at any card-play
//! decision of a Farbspiel or Grand, for the declarer and for a defender
//! (#720, #744).
//!
//! The recommended card comes from [`crate::analyze`]; this module only
//! decides which plan a card can honestly be named for and which cards of
//! the permitted view support it. Every plan is a definition checked on the
//! cards the seat can see, not a claim about the outcome:
//!
//! - [`PlayPlan::DrawTrumpf`]: the declarer leads Trumpf while Trumpf are not
//!   in the own hand. Where they are is never inferred.
//! - [`PlayPlan::CashMaster`]: a side-suit lead that no card still outside
//!   the own hand beats in its suit. Another seat without that suit can
//!   still trump it.
//! - [`PlayPlan::LeadThrough`] / [`PlayPlan::LeadToPartner`]: a defender's
//!   side-suit lead; the declarer plays directly behind, or the partner does
//!   and the declarer plays last (position only; `sure` if the partner takes
//!   the trick in every admissible distribution, [`crate::partner_takes`]).
//!   Both cite the highest card of the suit still unseen; a lead through the
//!   declarer also warns of a side suit whose Ass and Zehn are both unseen
//!   (`fork`, "nicht in die Gabel"). Neither claims where those cards are.
//! - [`PlayPlan::FeedPartner`]: a defender's partner currently wins and the
//!   card is the most valuable one that does not take the trick over
//!   (`sure`: the own card is the last of the trick).
//! - [`PlayPlan::TakeCheap`]: the card takes the trick from the card on the
//!   table and no cheaper legal card does (`sure`: last to play).
//! - [`PlayPlan::GuardTen`]: the card keeps an own Zehn at home while its Ass
//!   is still outside the own hand.
//! - [`PlayPlan::KeepAugen`]: the partner's card wins and this legal card
//!   gives the fewest Augen.
//! - [`PlayPlan::GiveLow`]: the table card wins and this is the legal card
//!   that gives away the fewest Augen.
//!
//! Otherwise the visible trade-off is that another legal card is retained;
//! this does not assert that keeping it wins a later trick.

use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Rank, Seat};

use crate::TrickState;
use crate::knowledge::{Knowledge, TrumpfSets};
use crate::partner_takes::{PartnerTakes, partner_takes};

/// The plan a card can be named for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayPlan {
    /// Lead Trumpf while Trumpf are missing from the own hand (declarer).
    DrawTrumpf,
    /// Cash a side-suit card nothing outside the own hand beats in its suit.
    CashMaster,
    /// A defender leads a side suit with the declarer directly behind.
    LeadThrough,
    /// A defender leads a side suit with the partner directly behind.
    LeadToPartner,
    /// Add Augen to the trick the partner currently wins.
    FeedPartner,
    /// Take the trick as cheaply as the legal cards allow.
    TakeCheap,
    /// Keep an own Zehn back while its Ass is still out.
    GuardTen,
    /// Give the lost trick as few Augen as the legal cards allow.
    GiveLow,
    /// The partner currently wins: keep the Augen of the own cards.
    KeepAugen,
    /// Retain another legal card for a later trick.
    KeepCard,
}

/// The cards of the permitted view that support a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlayFacts {
    /// The card.
    pub card: Card,
    /// The plan it fits; `None` if no reliable reason exists.
    pub plan: Option<PlayPlan>,
    /// Where the Trumpf are, as far as the seat knows.
    pub trumpf: TrumpfSets,
    /// Cards of the card's side suit outside the own hand, played cards and
    /// the own discard excluded (empty for Trumpf).
    pub suit_outside: CardSet,
    /// The card currently winning the trick in progress, if the plan cites it.
    pub table_card: Option<Card>,
    /// The plan holds for every admissible distribution (last to play, or the
    /// partner takes the trick in all of them).
    pub sure: bool,
    /// The own Zehn kept back ([`PlayPlan::GuardTen`]).
    pub ten: Option<Card>,
    /// Another legal card retained in the hand when this card is played.
    pub kept_card: Option<Card>,
    /// Highest card of the led suit neither in the own hand nor played
    /// (defender leads, [`PlayPlan::LeadThrough`] / [`PlayPlan::LeadToPartner`]).
    pub top_unseen: Option<Card>,
    /// Ass and Zehn of another suit with a legal lead, both unseen, while the
    /// declarer plays directly behind ([`PlayPlan::LeadThrough`] only).
    pub fork: Option<[Card; 2]>,
}

/// `true` at a declarer's own first lead of a Farbspiel with a real choice
/// (the decision whose guided dialogue the recommendation replaces, D-81).
pub fn is_opening_lead(view: &PlayerView) -> bool {
    is_requestable(view)
        && view.declarer == Some(view.seat)
        && view.tricks.is_empty()
        && view.current_trick.cards.iter().all(Option::is_none)
        && matches!(view.contract.map(|c| c.game), Some(GameType::Farbe(_)))
}

/// `true` at an own card-play decision of a Farbspiel or Grand (Ouvert
/// included) with at least two legal cards.
pub fn is_requestable(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.declarer.is_some()
        && view.current_seat == Some(view.seat)
        && matches!(
            view.contract.map(|c| c.game),
            Some(GameType::Farbe(_) | GameType::Grand)
        )
        && view
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count()
            >= 2
}

/// The supporting facts for playing `card` from `view`; `None` unless
/// [`is_requestable`] holds and `card` is legal.
pub fn facts(view: &PlayerView, card: Card) -> Option<PlayFacts> {
    if !is_requestable(view) || !view.legal_actions.contains(&Action::Play(card)) {
        return None;
    }
    let knowledge = Knowledge::from_view(view);
    let game = knowledge.game?;
    let trumpf = knowledge.trumpf_sets()?;
    let declarer = view.declarer?;
    let legal: Vec<Card> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect();
    let suit_outside = if game.is_trump(card) {
        CardSet::EMPTY
    } else {
        game.cards_of(game.follow(card))
            - knowledge.own
            - knowledge.played
            - knowledge.known_elsewhere
    };
    let partner = (declarer != view.seat)
        .then(|| {
            Seat::ALL
                .into_iter()
                .find(|&s| s != view.seat && s != declarer)
        })
        .flatten();
    let state = TrickState::of(game, &view.current_trick);
    let before = view.current_trick.len();
    let last = before == 2;
    let augen = |c: &Card| c.augen();
    let ten = Card::new(card.suit(), Rank::Zehn);
    let ass = Card::new(card.suit(), Rank::Ass);
    let guard = !game.is_trump(card)
        && card.rank() != Rank::Zehn
        && !game.is_trump(ten)
        && legal.contains(&ten)
        && (suit_outside.contains(ass));
    let mut facts = PlayFacts {
        card,
        plan: None,
        trumpf,
        suit_outside,
        table_card: None,
        sure: false,
        ten: None,
        kept_card: None,
        top_unseen: None,
        fork: None,
    };
    let mut plan = |p: PlayPlan, sure: bool, table: Option<Card>| {
        facts.plan = Some(p);
        facts.sure = sure;
        facts.table_card = table;
        if p == PlayPlan::GuardTen {
            facts.ten = Some(ten);
        }
    };
    let Some(best) = state.best else {
        // Own lead.
        if game.is_trump(card) {
            if declarer == view.seat && !trumpf.unseen.is_empty() {
                plan(PlayPlan::DrawTrumpf, false, None);
            }
        } else if knowledge.is_master(card) {
            plan(PlayPlan::CashMaster, false, None);
        } else if guard {
            plan(PlayPlan::GuardTen, false, None);
        } else if partner.is_some() {
            let unseen = knowledge.unseen();
            facts.top_unseen = crate::debrief::top_unseen(game, card, unseen);
            if Seat::from_index(view.seat.index() + 1) == declarer {
                plan(PlayPlan::LeadThrough, false, None);
                facts.fork = legal.iter().find_map(|&c| {
                    let (ass, ten) = (
                        Card::new(c.suit(), Rank::Ass),
                        Card::new(c.suit(), Rank::Zehn),
                    );
                    (!game.is_trump(c)
                        && game.follow(c) != game.follow(card)
                        && ![ass, ten].iter().any(|&k| game.is_trump(k))
                        && unseen.contains(ass)
                        && unseen.contains(ten))
                    .then_some([ass, ten])
                });
            } else {
                match partner_takes(view, card) {
                    Some(PartnerTakes::Absent) => {}
                    takes => plan(
                        PlayPlan::LeadToPartner,
                        takes == Some(PartnerTakes::Certain),
                        None,
                    ),
                }
            }
        }
        if facts.plan.is_none() {
            facts.plan = Some(PlayPlan::KeepCard);
            facts.kept_card = legal
                .iter()
                .copied()
                .filter(|c| *c != card)
                .max_by_key(|c| c.augen());
        }
        return Some(facts);
    };
    let partner_wins = state.best_seat == partner && partner.is_some();
    let takes = state.beaten_by(game, card);
    let max_feed = legal
        .iter()
        .filter(|c| !state.beaten_by(game, **c))
        .map(augen)
        .max()
        .unwrap_or(0);
    let feed = partner_wins && !takes && card.augen() > 0 && card.augen() == max_feed;
    let cheapest = takes
        && !partner_wins
        && !legal.iter().any(|&c| {
            c != card
                && state.beaten_by(game, c)
                && state.led.is_some_and(|l| game.beats(card, c, l))
        });
    let min_give = legal
        .iter()
        .filter(|c| !state.beaten_by(game, **c))
        .map(augen)
        .min();
    if feed && last {
        plan(PlayPlan::FeedPartner, true, Some(best));
    } else if cheapest {
        plan(PlayPlan::TakeCheap, last, Some(best));
    } else if takes && !partner_wins && knowledge.is_master(card) {
        plan(PlayPlan::CashMaster, true, Some(best));
    } else if guard && !takes {
        plan(PlayPlan::GuardTen, false, Some(best));
    } else if feed {
        plan(PlayPlan::FeedPartner, false, Some(best));
    } else if !takes && min_give == Some(card.augen()) {
        if partner_wins {
            plan(PlayPlan::KeepAugen, last, Some(best));
        } else {
            plan(PlayPlan::GiveLow, last, Some(best));
        }
    }
    if facts.plan.is_none() {
        facts.plan = Some(PlayPlan::KeepCard);
        facts.kept_card = legal
            .iter()
            .copied()
            .filter(|c| *c != card)
            .max_by_key(|c| c.augen());
    }
    Some(facts)
}
