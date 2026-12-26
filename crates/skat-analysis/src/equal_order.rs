// SPDX-License-Identifier: EUPL-1.2

//! One ordering of equally good cards, for the coach and usable by opponents
//! (#862).
//!
//! The search decides first: only cards it rates as equal reach this module.
//! Among them the finer result comes first ([`expected_augen`], the own
//! party's final Augen with every card seen, averaged over the hidden
//! distributions; Schneider is already part of the search value). Cards within
//! [`FINER_AUGEN`] of the best stay equal and the named [`Principle`]s of a
//! club player pick among them. No principle turns an equal card into a worse
//! one for the judgement: the ordering only chooses which equal card is named.
//!
//! [`reach`] answers who can still win the trick after a card, exactly, over
//! every hidden distribution of the permitted view.

use std::cell::RefCell;

use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Seat, trick_winner};

use crate::budget::{Cancel, Meter};
use crate::declarer::HiddenModel;
use crate::double_dummy::{Position, Solver};
use crate::evidence::Evidence;
use crate::mechanism::hall;
use crate::sampling::{HiddenCards, Place, World, constraints};

/// Cards whose expected Augen differ by no more than this stay equal.
pub const FINER_AUGEN: f64 = 1.0;

/// A principle a club player applies among equally good cards, in the order
/// of precedence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Principle {
    /// The trick is lost: give it as few Augen as possible.
    FewestIntoLostTrick,
    /// A defender does not lead Trumpf while a side card is as good.
    NoTrumpLead,
    /// The Ass stays at home when the Zehn of its suit is as good.
    KeepAce,
    /// The trick belongs to the partner: add as many Augen as possible.
    MostIntoPartnerTrick,
    /// A defender leads through the declarer from a short suit.
    ShortThroughDeclarer,
    /// A defender leads to the partner from a long suit.
    LongToPartner,
    /// From equals the lowest card.
    LowFromEquals,
}

impl Principle {
    /// Stable lower-case id (translation keys).
    pub const fn id(self) -> &'static str {
        match self {
            Principle::FewestIntoLostTrick => "fewest-into-lost-trick",
            Principle::KeepAce => "keep-ace",
            Principle::MostIntoPartnerTrick => "most-into-partner-trick",
            Principle::NoTrumpLead => "no-trump-lead",
            Principle::ShortThroughDeclarer => "short-through-declarer",
            Principle::LongToPartner => "long-to-partner",
            Principle::LowFromEquals => "low-from-equals",
        }
    }
}

/// Who can still win the trick in progress once the viewing seat has played a
/// card: some hidden distribution and legal continuation lets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Reach {
    /// The played card itself.
    pub card: bool,
    /// The partner of a defender.
    pub partner: bool,
    /// An opposing seat.
    pub opponent: bool,
}

impl Reach {
    /// No seat of the own party can win the trick.
    pub fn lost(self) -> bool {
        !self.card && !self.partner
    }
}

/// The partner of the viewing defender.
fn partner_of(view: &PlayerView) -> Option<Seat> {
    let declarer = view.declarer?;
    (declarer != view.seat)
        .then(|| {
            Seat::ALL
                .into_iter()
                .find(|&s| s != view.seat && s != declarer)
        })
        .flatten()
}

fn legal(view: &PlayerView) -> Vec<Card> {
    view.legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect()
}

/// Who can win the trick after `card`; `None` outside card play, for a card
/// that is not legal or an inconsistent view.
pub fn reach(view: &PlayerView, card: Card) -> Option<Reach> {
    let game = view.contract?.game;
    if view.phase != Phase::Spiel || !view.legal_actions.contains(&Action::Play(card)) {
        return None;
    }
    let (known, unseen, slots) = constraints(view).ok()?;
    if !hall(&slots, unseen) {
        return None;
    }
    let leader = view.current_trick.leader.unwrap_or(view.seat);
    let mut cards: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    let mine = cards.len();
    cards.push(card);
    let partner = partner_of(view);
    let class = game.cards_of(game.follow(cards[0]));
    let mut out = Reach::default();
    let search = Continuations {
        known: known.hands,
        class,
        leader,
        unseen,
        slots,
    };
    search.walk(&mut cards, &mut |all| {
        let winner = trick_winner(game, [all[0], all[1], all[2]]);
        let seat = Seat::from_index(leader.index() + winner);
        if winner == mine {
            out.card = true;
        } else if Some(seat) == partner {
            out.partner = true;
        } else {
            out.opponent = true;
        }
    });
    Some(out)
}

struct Continuations {
    known: [CardSet; 3],
    class: CardSet,
    leader: Seat,
    unseen: CardSet,
    slots: Vec<crate::sampling::Slot>,
}

impl Continuations {
    /// Calls `visit` with every admissible completion of the trick `cards`.
    fn walk(&self, cards: &mut Vec<Card>, visit: &mut dyn FnMut(&[Card])) {
        if cards.len() == 3 {
            visit(cards);
            return;
        }
        let seat = Seat::from_index(self.leader.index() + cards.len());
        let known = self.known[seat.index()];
        let candidates = if known.is_empty() { self.unseen } else { known };
        for next in candidates {
            if cards.contains(&next) {
                continue;
            }
            // A known hand follows from its own cards.
            if !known.is_empty() && !self.class.contains(next) && !(known & self.class).is_empty() {
                continue;
            }
            cards.push(next);
            if self.admissible(cards) {
                self.walk(cards, visit);
            }
            cards.pop();
        }
    }

    /// Whether some distribution gives every unknown seat the card it plays
    /// and lets it be played under the following rule.
    fn admissible(&self, cards: &[Card]) -> bool {
        let mut slots = self.slots.clone();
        let mut rest = self.unseen;
        for (i, &card) in cards.iter().enumerate() {
            let seat = Seat::from_index(self.leader.index() + i);
            let Some(slot) = slots.iter().position(|s| s.place == Place::Seat(seat)) else {
                continue;
            };
            // Cards already on the table are no longer among the unseen.
            if !rest.contains(card) {
                continue;
            }
            if !slots[slot].allowed.contains(card) || slots[slot].size == 0 {
                return false;
            }
            slots[slot].size -= 1;
            rest.remove(card);
            if !self.class.contains(card) {
                slots[slot].allowed -= self.class;
            }
        }
        hall(&slots, rest)
    }
}

/// The own party's final Augen after each of `cards` with every card seen
/// (perfect play by all), averaged over `samples` hidden distributions of the
/// view, or in the `known` one. Distributions that exceed `nodes` for any card
/// are left out for all of them, so the cards are compared on equal ground.
///
/// `None` outside card play of a Farbspiel or Grand, without a finished
/// distribution or if cancelled.
pub fn expected_augen(
    view: &PlayerView,
    cards: &[Card],
    known: Option<World>,
    samples: u32,
    seed: u64,
    nodes: u64,
    cancel: Option<&Cancel>,
) -> Option<Vec<(Card, f64)>> {
    let contract = view.contract?;
    let declarer = view.declarer?;
    let game = contract.game;
    if view.phase != Phase::Spiel
        || game == GameType::Null
        || cards
            .iter()
            .any(|&c| !view.legal_actions.contains(&Action::Play(c)))
    {
        return None;
    }
    let worlds = match known {
        Some(world) => vec![world],
        None => {
            let hidden = HiddenCards::from_view(view).ok()?;
            crate::analysis::own_worlds_for(
                view,
                &hidden,
                samples.max(1) as usize,
                seed,
                HiddenModel::default(),
            )
            .0
        }
    };
    let won: Vec<_> = view
        .tricks
        .iter()
        .filter(|t| t.winner == declarer)
        .collect();
    // Touching cards of equal Augen are one card to a solver.
    let twins = twins(view, game, cards);
    let results = crate::analysis::run_parallel(&worlds, |world| {
        let start = Position {
            game,
            declarer,
            hands: world.hands,
            skat: world.skat,
            trick: view.current_trick,
            declarer_augen: won.iter().map(|t| t.augen()).sum(),
            declarer_tricks: won.len() as u8,
            tricks_played: view.tricks.len() as u8,
        };
        let mut solver = Solver::new(game, declarer);
        let mut solved: Vec<Option<u8>> = vec![None; cards.len()];
        cards
            .iter()
            .enumerate()
            .map(|(i, &card)| {
                if let Some(augen) = solved[twins[i]] {
                    return Some(augen);
                }
                let mut pos = start;
                pos.play(card);
                let mut meter = Meter::new(nodes, cancel.cloned());
                let augen = solver.exact_augen(&pos, &mut meter).ok()?;
                let own = if view.seat == declarer {
                    augen
                } else {
                    120 - augen
                };
                solved[i] = Some(own);
                Some(own)
            })
            .collect::<Option<Vec<u8>>>()
    });
    if cancel.is_some_and(Cancel::is_cancelled) {
        return None;
    }
    let weighting = Evidence::new(view);
    let mut total = 0.0;
    let mut sums = vec![0.0; cards.len()];
    for (world, augen) in worlds.iter().zip(results) {
        let Some(augen) = augen else { continue };
        let weight = if known.is_some() {
            1.0
        } else {
            weighting.weight(world)
        };
        total += weight;
        for (sum, a) in sums.iter_mut().zip(augen) {
            *sum += weight * f64::from(a);
        }
    }
    (total > 0.0).then(|| {
        cards
            .iter()
            .zip(sums)
            .map(|(&c, s)| (c, s / total))
            .collect()
    })
}

/// For every card the first of `cards` that plays the same: same class and
/// Augen, with no card of another seat (or of the trick) between them.
fn twins(view: &PlayerView, game: GameType, cards: &[Card]) -> Vec<usize> {
    let played: CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
    let between = CardSet::ALL - view.hand - played - view.own_skat.unwrap_or_default();
    let same = |a: Card, b: Card| {
        let (low, high) = if game.beats(a, b, a) { (b, a) } else { (a, b) };
        game.follow(a) == game.follow(b)
            && a.augen() == b.augen()
            && !game.cards_of(game.follow(a)).into_iter().any(|c| {
                between.contains(c)
                    && c != low
                    && c != high
                    && game.beats(c, low, c)
                    && game.beats(high, c, high)
            })
    };
    cards
        .iter()
        .enumerate()
        .map(|(i, &card)| {
            cards[..i]
                .iter()
                .position(|&other| same(other, card))
                .unwrap_or(i)
        })
        .collect()
}

/// The cards among `tied` within [`FINER_AUGEN`] of the best finer result;
/// all of them without a finer result.
pub fn finer_equals(tied: &[Card], augen: &[(Card, f64)]) -> Vec<Card> {
    let of = |card: Card| augen.iter().find(|(c, _)| *c == card).map(|(_, a)| *a);
    let best = tied.iter().filter_map(|&c| of(c)).fold(f64::MIN, f64::max);
    tied.iter()
        .copied()
        .filter(|&c| of(c).is_none_or(|a| a + FINER_AUGEN >= best))
        .collect()
}

/// The equal cards in the order a club player would name them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ordered {
    /// The cards, the one to play first. Never empty.
    pub cards: Vec<Card>,
    /// The principle that sets the first card apart, if one does.
    pub principle: Option<Principle>,
}

/// [`reach`] per card of one view, asked once: a frontend words the advice on
/// every refresh.
struct Reaches<'a> {
    view: &'a PlayerView,
    seen: RefCell<Vec<(Card, Option<Reach>)>>,
}

impl<'a> Reaches<'a> {
    fn new(view: &'a PlayerView) -> Self {
        Reaches {
            view,
            seen: RefCell::default(),
        }
    }

    fn of(&self, card: Card) -> Option<Reach> {
        if let Some(&(_, r)) = self.seen.borrow().iter().find(|(c, _)| *c == card) {
            return r;
        }
        let r = reach(self.view, card);
        self.seen.borrow_mut().push((card, r));
        r
    }
}

/// How a principle splits a set of cards: the ones it keeps.
fn apply(reaches: &Reaches<'_>, principle: Principle, cards: &[Card]) -> Vec<Card> {
    let view = reaches.view;
    let Some(contract) = view.contract else {
        return cards.to_vec();
    };
    let game = contract.game;
    let defender_lead = partner_of(view).is_some() && view.current_trick.is_empty();
    let best_of = |key: &dyn Fn(Card) -> u32| -> Vec<Card> {
        let best = cards.iter().map(|&c| key(c)).min();
        cards
            .iter()
            .copied()
            .filter(|&c| Some(key(c)) == best)
            .collect()
    };
    match principle {
        Principle::FewestIntoLostTrick => {
            if cards
                .iter()
                .all(|&c| reaches.of(c).is_some_and(Reach::lost))
            {
                best_of(&|c| u32::from(c.augen()))
            } else {
                cards.to_vec()
            }
        }
        Principle::KeepAce => cards
            .iter()
            .copied()
            .filter(|&c| {
                c.rank() != skat_core::Rank::Ass
                    || game.is_trump(c)
                    || !cards.contains(&Card::new(c.suit(), skat_core::Rank::Zehn))
            })
            .collect(),
        Principle::MostIntoPartnerTrick => {
            if partner_of(view).is_none() {
                return cards.to_vec();
            }
            // Cards that leave the trick surely with the partner.
            let feeding: Vec<Card> = cards
                .iter()
                .copied()
                .filter(|&c| {
                    reaches
                        .of(c)
                        .is_some_and(|r| !r.card && !r.opponent && r.partner)
                })
                .collect();
            let best = feeding.iter().map(|c| c.augen()).max();
            match best {
                Some(best) => feeding.into_iter().filter(|c| c.augen() == best).collect(),
                None => cards.to_vec(),
            }
        }
        Principle::NoTrumpLead => {
            let side: Vec<Card> = cards
                .iter()
                .copied()
                .filter(|&c| !game.is_trump(c))
                .collect();
            if defender_lead && !side.is_empty() {
                side
            } else {
                cards.to_vec()
            }
        }
        Principle::ShortThroughDeclarer | Principle::LongToPartner => {
            let through = view.declarer == Some(Seat::from_index(view.seat.index() + 1));
            if !defender_lead
                || through != (principle == Principle::ShortThroughDeclarer)
                || cards.iter().any(|&c| game.is_trump(c))
            {
                return cards.to_vec();
            }
            let length = |c: Card| (game.cards_of(game.follow(c)) & view.hand).len() as u32;
            best_of(&|c| {
                if through { length(c) } else { 32 - length(c) }
            })
        }
        Principle::LowFromEquals => {
            let order = game.trump_order();
            best_of(&|c| {
                let trump = game.is_trump(c);
                // Trumpf by the trump order, side cards by their rank.
                let strength = if trump {
                    order.len() - order.iter().position(|&o| o == c).unwrap_or(0)
                } else {
                    cards_below(game, c)
                };
                u32::from(c.augen()) << 16
                    | u32::from(trump) << 12
                    | (strength as u32) << 4
                    | u32::from(c.index() / 8)
            })
        }
    }
}

/// Cards of the card's class that it beats.
fn cards_below(game: GameType, card: Card) -> usize {
    game.cards_of(game.follow(card))
        .into_iter()
        .filter(|&c| c != card && game.beats(card, c, c))
        .count()
}

const PRECEDENCE: [Principle; 7] = [
    Principle::FewestIntoLostTrick,
    Principle::NoTrumpLead,
    Principle::KeepAce,
    Principle::MostIntoPartnerTrick,
    Principle::ShortThroughDeclarer,
    Principle::LongToPartner,
    Principle::LowFromEquals,
];

/// Orders the equal cards `tied` (not empty): each principle narrows them in
/// turn. The named principle is the first that rejected an equal card.
pub fn order(view: &PlayerView, tied: &[Card]) -> Ordered {
    let mut rest = tied.to_vec();
    let mut out = Vec::new();
    let mut principle = None;
    let reaches = Reaches::new(view);
    while !rest.is_empty() {
        let mut kept = rest.clone();
        for p in PRECEDENCE {
            let next = apply(&reaches, p, &kept);
            // Keeping the Ass is only said of the Zehn played for it.
            if next.len() < kept.len()
                && out.is_empty()
                && principle.is_none()
                && p != Principle::KeepAce
            {
                principle = Some(p);
            }
            if !next.is_empty() {
                kept = next;
            }
        }
        let card = kept[0];
        // Keeping the Ass is only said of the Zehn played for it; it comes
        // after the principles on the trick and before the rest.
        if out.is_empty()
            && ace_kept(tied, card)
            && !matches!(
                principle,
                Some(Principle::FewestIntoLostTrick | Principle::NoTrumpLead)
            )
        {
            principle = Some(Principle::KeepAce);
        }
        out.push(card);
        rest.retain(|&c| c != card);
    }
    Ordered {
        cards: out,
        principle,
    }
}

/// The card habit plays when nothing depends on it: the smallest, a side
/// card before a Trumpf.
pub fn habit(view: &PlayerView, cards: &[Card]) -> Card {
    let reaches = Reaches::new(view);
    let side = apply(&reaches, Principle::NoTrumpLead, cards);
    apply(&reaches, Principle::LowFromEquals, &side)[0]
}

/// `card` is a Zehn played while its Ass, one of the `cards`, stays at home.
fn ace_kept(cards: &[Card], card: Card) -> bool {
    card.rank() == skat_core::Rank::Zehn
        && cards.contains(&Card::new(card.suit(), skat_core::Rank::Ass))
}

/// Whether `other` puts as suitable Augen into the trick as `card`: no more
/// into a lost one, no fewer into the partner's certain one.
pub fn as_good_in_trick(view: &PlayerView, card: Card, other: Card) -> bool {
    let (Some(a), Some(b)) = (reach(view, card), reach(view, other)) else {
        return true;
    };
    if a.lost() && b.lost() {
        return other.augen() <= card.augen();
    }
    let partners = |r: Reach| r.partner && !r.card && !r.opponent;
    !(partners(a) && partners(b)) || other.augen() >= card.augen()
}

/// Whether `principle`, named for one of the equal `cards`, leaves `other` of
/// them standing: a card it rejects must not be offered as just as good.
/// [`Principle::LowFromEquals`] only picks among cards that are as good.
pub fn allows(view: &PlayerView, principle: Principle, cards: &[Card], other: Card) -> bool {
    principle == Principle::LowFromEquals
        || apply(&Reaches::new(view), principle, cards).contains(&other)
}

/// The principle `card` follows against the other legal cards: the first one
/// that rejects some of them and keeps it. Low from equals is not claimed
/// here, since the other cards need not be equal.
pub fn follows(view: &PlayerView, card: Card) -> Option<Principle> {
    let mut kept = legal(view);
    let mut named = None;
    let reaches = Reaches::new(view);
    for p in PRECEDENCE {
        if p == Principle::LowFromEquals {
            break;
        }
        let next = apply(&reaches, p, &kept);
        if !next.contains(&card) {
            // The card goes against this principle: claim nothing further.
            return named;
        }
        if next.len() < kept.len() && named.is_none() && p != Principle::KeepAce {
            named = Some(p);
        }
        kept = next;
    }
    named
}
