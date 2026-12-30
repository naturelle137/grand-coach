// SPDX-License-Identifier: EUPL-1.2

//! Null and Null Ouvert from a defender's seat (#864): which card, and why.
//!
//! Every legal card is judged on the distributions of the seat's own
//! information set, in three steps:
//!
//! 1. how often the Null is beaten double-dummy after the card,
//! 2. among equal cards, how often a declarer who sees only the own hand can
//!    still be led into a trick ([`trap`]),
//! 3. among equal cards, the rule of thumb that names it ([`Why`]).
//!
//! So a card that lets a beatable Null through never wins over one that does
//! not. With open cards most Nulls are decided, and the second and third step
//! pick the card there.
//!
//! The reason only states what the cards show: the declarer's open hand in
//! Null Ouvert, otherwise the likelihood words of the card reading. As there,
//! a hidden fact is certain only by enumeration or by proof from the view,
//! never because every sample agrees.

use std::collections::HashMap;

use skat_core::{
    Action, Card, CardSet, GameType, Phase, PlayerView, Seat, Suit, Trick, legal_cards,
};

use crate::analysis::own_worlds_for;
use crate::budget::{Budget, Cancel, Meter};
use crate::declarer::HiddenModel;
use crate::double_dummy::{Position, Solver, TrickClass};
use crate::evidence::Evidence;
use crate::reading::Likelihood;
use crate::sampling::{HiddenCards, Place, World};

const NULL: GameType = GameType::Null;

/// Most distributions a card is judged on.
pub const SAMPLES: usize = 40;

/// Most distributions the declarer's mistakes are searched in.
const TRAP_SAMPLES: usize = 16;

/// Most positions the trap search visits in one distribution; beyond it the
/// distribution does not count for that step.
const TRAP_NODES: u32 = 20_000;

/// Shares this close are equal.
const TIE: f64 = 0.025;

/// What the Null looks like after the recommended card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Outlook {
    /// It depends on the hidden cards or on the play.
    Open,
    /// Beaten in every examined distribution, with correct further play.
    Beating,
    /// No card beats it in any examined distribution against a declarer who
    /// plays correctly.
    Holds,
}

/// Why the card, in terms of the cards at the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Why {
    /// The only legal card.
    Forced,
    /// The declarer's card wins the trick so far: stay under it.
    StayUnder {
        /// The declarer's card.
        declarer: Card,
    },
    /// The declarer cannot stay under this card.
    GoOver {
        /// Its suit.
        suit: Suit,
        /// How sure, when the declarer's hand is hidden.
        likelihood: Option<Likelihood>,
    },
    /// The partner is winning: leave the trick there, under the declarer.
    DontOvertake {
        /// The partner's card.
        partner: Card,
    },
    /// The partner led this suit before.
    Continue {
        /// The suit.
        suit: Suit,
    },
    /// The last own card of the suit: afterwards the seat can throw off on it.
    Void {
        /// The suit.
        suit: Suit,
    },
    /// A high card goes while it costs nothing; a lower one stays.
    ClearHigh {
        /// The lower card of the same suit that is kept.
        keep: Card,
    },
    /// The declarer has to give up a card below this one.
    Strip {
        /// The suit.
        suit: Suit,
        /// How sure, when the declarer's hand is hidden.
        likelihood: Option<Likelihood>,
    },
    /// The highest card of its suit goes, nothing lower is left behind.
    ShedHigh,
    /// A low card stays back to remain under the declarer later.
    KeepLow {
        /// The card kept.
        keep: Card,
    },
    /// The lowest card of the suit: the declarer can hardly get under it.
    Low {
        /// The suit.
        suit: Suit,
    },
    /// The declarer has no card of the suit left.
    DeclarerVoid {
        /// The suit.
        suit: Suit,
        /// How sure, when the declarer's hand is hidden.
        likelihood: Option<Likelihood>,
    },
    /// The declarer is already under: the higher card is kept.
    KeepHigh {
        /// The card kept.
        keep: Card,
        /// How sure that the trick is not the declarer's, when the
        /// declarer's hand is hidden and its void unproven.
        likelihood: Option<Likelihood>,
    },
    /// The legal cards are neighbours: no card between them is still out.
    Equal {
        /// The legal cards.
        cards: CardSet,
    },
}

impl Why {
    /// Preference among cards that are otherwise equal.
    fn rank(self) -> u8 {
        match self {
            Why::Forced => 20,
            Why::StayUnder { .. } => 19,
            Why::GoOver { .. } => 18,
            Why::DontOvertake { .. } => 17,
            Why::Continue { .. } => 16,
            Why::Void { .. } => 15,
            Why::ClearHigh { .. } => 14,
            Why::Strip { .. } => 13,
            Why::ShedHigh => 12,
            Why::KeepLow { .. } | Why::KeepHigh { .. } => 11,
            Why::Low { .. } => 10,
            Why::DeclarerVoid { .. } => 2,
            // Only where no neighbour has a reason of its own.
            Why::Equal { .. } => 1,
        }
    }
}

/// How one legal card does on the examined distributions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    /// The card.
    pub card: Card,
    /// Weighted share with the Null beaten double-dummy.
    pub beaten: f64,
    /// Weighted share in which a declarer who sees only the own hand can
    /// still be led into a trick.
    pub trap: f64,
    /// The reason that names the card.
    pub why: Why,
}

/// The recommended card of a Null defender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Defence {
    /// Recommended legal card.
    pub card: Card,
    /// The reason.
    pub why: Why,
    /// Null Ouvert: the declarer's open cards of the suit that matters.
    pub open: Option<(Suit, CardSet)>,
    /// What the Null looks like after the card.
    pub outlook: Outlook,
    /// Every consistent distribution was examined.
    pub exact: bool,
}

/// The advice for `view` from its own information set; `None` unless the
/// seat defends a Null and it is its turn to play.
pub fn advise(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<Defence> {
    let hidden = defending(view).then(|| HiddenCards::from_view(view).ok())??;
    let samples = (budget.samples as usize).clamp(1, SAMPLES);
    let (worlds, exact) = own_worlds_for(view, &hidden, samples, seed, HiddenModel::default());
    let evidence = Evidence::new(view);
    let weights: Vec<f64> = worlds.iter().map(|w| evidence.weight(w)).collect();
    let possible = possible(view, &hidden);
    judge(view, &worlds, &weights, exact, possible, cancel).map(|(defence, _)| defence)
}

/// [`advise`] on the real deal (God Mode, D-62).
pub fn advise_known(view: &PlayerView, world: World, cancel: Option<&Cancel>) -> Option<Defence> {
    if !defending(view) {
        return None;
    }
    judge(view, &[world], &[1.0], true, CardSet::ALL, cancel).map(|(defence, _)| defence)
}

/// The cards the declarer can hold by the rules and the cards seen.
pub(crate) fn possible(view: &PlayerView, hidden: &HiddenCards) -> CardSet {
    hidden
        .slots()
        .iter()
        .find(|slot| view.declarer.map(Place::Seat) == Some(slot.place))
        .map_or(CardSet::ALL, |slot| slot.allowed)
}

fn defending(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.contract.is_some_and(|c| c.game == NULL)
        && view.declarer.is_some_and(|d| d != view.seat)
        && view.current_seat == Some(view.seat)
}

/// Whether `a` is below `b` in the Null order of their common suit.
pub(crate) fn below(a: Card, b: Card) -> bool {
    a.suit() == b.suit() && a.index() < b.index()
}

/// The advice on the given distributions, with every card's score.
fn judge(
    view: &PlayerView,
    worlds: &[World],
    weights: &[f64],
    exact: bool,
    possible: CardSet,
    cancel: Option<&Cancel>,
) -> Option<(Defence, Vec<Score>)> {
    let declarer = view.declarer?;
    let legal: Vec<Card> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(card) => Some(*card),
            _ => None,
        })
        .collect();
    let total: f64 = weights.iter().sum();
    if legal.is_empty() || total <= 0.0 {
        return None;
    }
    let table = Table {
        view,
        declarer,
        worlds,
        weights,
        total,
        legal: &legal,
        exact,
        possible,
    };
    let mut solver = Solver::new(NULL, declarer);
    let positions: Vec<Position> = worlds
        .iter()
        .map(|world| Position {
            game: NULL,
            declarer,
            hands: world.hands,
            skat: world.skat,
            trick: view.current_trick,
            declarer_augen: 0,
            declarer_tricks: 0,
            tricks_played: view.tricks.len() as u8,
        })
        .collect();
    let mut beaten = vec![0.0; legal.len()];
    for (pos, &weight) in positions.iter().zip(weights) {
        for (i, &card) in legal.iter().enumerate() {
            if cancel.is_some_and(Cancel::is_cancelled) {
                return None;
            }
            let mut next = *pos;
            next.play(card);
            let mut meter = Meter::new(u64::MAX, cancel.cloned());
            let lost = next.declarer_tricks > 0
                || solver.solve(&next, &mut meter).ok()?.tricks != TrickClass::None;
            if lost {
                beaten[i] += weight;
            }
        }
    }
    for share in &mut beaten {
        *share /= total;
    }
    let top = beaten.iter().copied().fold(0.0, f64::max);
    let tied: Vec<usize> = (0..legal.len())
        .filter(|&i| beaten[i] >= top - TIE)
        .collect();
    // A decided Null needs no search for the declarer's mistakes.
    let mut trapped = vec![0.0; legal.len()];
    let mut counted = vec![0.0; legal.len()];
    if tied.len() > 1 && top < 1.0 - TIE {
        let gone = played(view);
        for (pos, &weight) in positions.iter().zip(weights).take(TRAP_SAMPLES) {
            let mut trap = Trap::new(declarer, gone);
            for &i in &tied {
                if cancel.is_some_and(Cancel::is_cancelled) {
                    return None;
                }
                if let Some(share) = trap.after(pos, legal[i]) {
                    trapped[i] += weight * share;
                    counted[i] += weight;
                }
            }
        }
    }
    let scores: Vec<Score> = legal
        .iter()
        .enumerate()
        .map(|(i, &card)| Score {
            card,
            beaten: beaten[i],
            trap: if counted[i] > 0.0 {
                trapped[i] / counted[i]
            } else {
                0.0
            },
            why: table.why(card),
        })
        .collect();
    let best = choose(&scores, view.current_trick.is_empty())?;
    let outlook = if scores.iter().all(|s| s.beaten <= 0.0) {
        Outlook::Holds
    } else if best.beaten >= 1.0 - 1e-9 {
        Outlook::Beating
    } else {
        Outlook::Open
    };
    let open = view.declarer_cards.map(|hand| {
        let suit = match best.why {
            Why::StayUnder { declarer } => declarer.suit(),
            _ => best.card.suit(),
        };
        (suit, hand & suit.cards())
    });
    Some((
        Defence {
            card: best.card,
            why: best.why,
            open,
            outlook,
            exact,
        },
        scores,
    ))
}

/// The best card: beaten most often, then most often trapped, then the best
/// reason; finally the lowest card when leading or following and the highest
/// when throwing off.
fn choose(scores: &[Score], leading: bool) -> Option<Score> {
    let top = scores.iter().map(|s| s.beaten).fold(0.0, f64::max);
    let tied: Vec<&Score> = scores.iter().filter(|s| s.beaten >= top - TIE).collect();
    let trap = tied.iter().map(|s| s.trap).fold(0.0, f64::max);
    tied.into_iter()
        .filter(|s| s.trap >= trap - TIE)
        .max_by_key(|s| {
            let order = i16::from(s.card.index() % 8);
            let prefers_high = matches!(
                s.why,
                Why::Void { .. } | Why::ClearHigh { .. } | Why::ShedHigh
            );
            // A high lead lets the declarer drop a high card as well: it
            // ranks behind the low leads.
            let rank = match s.why {
                Why::ClearHigh { .. } if leading => 9,
                why => why.rank(),
            };
            (rank, if prefers_high { order } else { -order })
        })
        .copied()
}

/// Every card played to a trick so far.
pub(crate) fn played(view: &PlayerView) -> CardSet {
    view.tricks
        .iter()
        .flat_map(|t| t.cards)
        .chain(view.current_trick.cards.iter().flatten().copied())
        .collect()
}

/// The facts the reasons are read from.
struct Table<'a> {
    view: &'a PlayerView,
    declarer: Seat,
    worlds: &'a [World],
    weights: &'a [f64],
    total: f64,
    legal: &'a [Card],
    /// The worlds are every consistent distribution.
    exact: bool,
    /// The cards the declarer can hold.
    possible: CardSet,
}

impl Table<'_> {
    /// Weighted share of the distributions in which the declarer's hand
    /// satisfies `test`.
    fn share(&self, test: impl Fn(CardSet) -> bool) -> f64 {
        self.worlds
            .iter()
            .zip(self.weights)
            .filter(|(w, _)| test(w.hands[self.declarer.index()]))
            .map(|(_, &w)| w)
            .sum::<f64>()
            / self.total
    }

    /// The likelihood word of a fact about the declarer's hand: `Some(None)`
    /// if the hand is open and the fact holds.
    fn holds(&self, test: impl Fn(CardSet) -> bool) -> Option<Option<Likelihood>> {
        if let Some(hand) = self.view.declarer_cards {
            return test(hand).then_some(None);
        }
        let proven = self.proven(&test);
        Likelihood::of(self.share(test), proven).map(Some)
    }

    /// Whether `test` holds in every consistent distribution: the open hand,
    /// or all of them examined. Samples that all agree prove nothing.
    fn proven(&self, test: impl Fn(CardSet) -> bool) -> bool {
        if let Some(hand) = self.view.declarer_cards {
            return test(hand);
        }
        self.exact
            && self
                .worlds
                .iter()
                .all(|w| test(w.hands[self.declarer.index()]))
    }

    /// The declarer has no card of `suit` left.
    fn void(&self, suit: Suit) -> Option<Option<Likelihood>> {
        if self.view.declarer_cards.is_none() && (self.possible & suit.cards()).is_empty() {
            return Some(Some(Likelihood::Certain));
        }
        self.holds(|hand| (hand & suit.cards()).is_empty())
    }

    /// The declarer holds the suit and nothing of it below `card`.
    fn must_go_over(&self, card: Card) -> Option<Option<Likelihood>> {
        self.holds(|hand| {
            let suit = hand & card.suit().cards();
            !suit.is_empty() && suit.iter().all(|c| below(card, c))
        })
    }

    /// The declarer holds a card of the suit below `card`.
    fn can_get_under(&self, card: Card) -> Option<Option<Likelihood>> {
        self.holds(|hand| hand.iter().any(|c| below(c, card)))
    }

    /// No card still out or on the table lies between the legal cards.
    fn neighbours(&self) -> bool {
        let suit = self.legal[0].suit();
        if self.legal.len() < 2 || self.legal.iter().any(|c| c.suit() != suit) {
            return false;
        }
        let mine: CardSet = self.legal.iter().copied().collect();
        let low = self.legal.iter().map(|c| c.index()).min().unwrap_or(0);
        let high = self.legal.iter().map(|c| c.index()).max().unwrap_or(0);
        let gone: CardSet = self.view.tricks.iter().flat_map(|t| t.cards).collect();
        (low..=high)
            .filter_map(Card::from_index)
            .all(|c| mine.contains(c) || gone.contains(c))
    }

    fn why(&self, card: Card) -> Why {
        if self.legal.len() == 1 {
            return Why::Forced;
        }
        let why = match self.view.current_trick.led() {
            None => self.lead(card),
            Some(led) if card.suit() == led.suit() => self.follow(card, led),
            Some(_) => self.throw_off(card),
        };
        // Neighbouring cards share every effect, so a reason that tells one
        // from the other would be false: keeping one back, above all.
        let tells_apart = matches!(
            why,
            Why::ClearHigh { .. } | Why::KeepHigh { .. } | Why::KeepLow { .. } | Why::ShedHigh
        );
        if tells_apart && self.neighbours() {
            return Why::Equal {
                cards: self.legal.iter().copied().collect(),
            };
        }
        why
    }

    /// The own card of the suit of `card` to keep when `card` goes: the
    /// lowest one below it.
    fn lower_kept(&self, card: Card) -> Option<Card> {
        self.view
            .hand
            .iter()
            .filter(|&c| below(c, card))
            .min_by_key(|c| c.index())
    }

    fn alone(&self, card: Card) -> bool {
        (self.view.hand & card.suit().cards()).len() == 1
    }

    fn lead(&self, card: Card) -> Why {
        let suit = card.suit();
        if let Some(likelihood) = self.must_go_over(card) {
            return Why::GoOver { suit, likelihood };
        }
        if let Some(likelihood) = self.void(suit) {
            return Why::DeclarerVoid { suit, likelihood };
        }
        let lower = self.lower_kept(card);
        let partner_led = self.view.tricks.iter().any(|t| {
            t.leader != self.view.seat && t.leader != self.declarer && t.cards[0].suit() == suit
        });
        if partner_led && lower.is_none() {
            return Why::Continue { suit };
        }
        if self.alone(card) {
            return Why::Void { suit };
        }
        if let Some(keep) = lower {
            return Why::ClearHigh { keep };
        }
        match self.can_get_under(card) {
            Some(likelihood) => Why::Strip { suit, likelihood },
            None => Why::Low { suit },
        }
    }

    fn follow(&self, card: Card, led: Card) -> Why {
        let suit = card.suit();
        let trick: Trick = self.view.current_trick;
        let leader = trick.leader.unwrap_or(Seat::Vorhand);
        let (mut best, mut by) = (led, leader);
        for (i, &seen) in trick.cards.iter().flatten().enumerate().skip(1) {
            if NULL.beats(seen, best, led) {
                best = seen;
                by = Seat::from_index(leader.index() + i);
            }
        }
        let over = NULL.beats(card, best, led);
        // The trick is past the declarer once the declarer has played to it,
        // or if no examined distribution leaves a card of the suit; the
        // latter is hedged unless proven.
        let played =
            (0..trick.len()).any(|i| Seat::from_index(leader.index() + i) == self.declarer);
        let void = |hand: CardSet| (hand & led.suit().cards()).is_empty();
        let proven = played || (self.possible & led.suit().cards()).is_empty() || self.proven(void);
        let declarer_played = proven || self.share(void) >= 1.0 - 1e-9;
        let past = (!proven).then_some(Likelihood::VeryLikely);
        if !over && by == self.declarer {
            return Why::StayUnder { declarer: best };
        }
        if !declarer_played {
            let top = if over { card } else { best };
            if let Some(likelihood) = self.must_go_over(top) {
                return Why::GoOver { suit, likelihood };
            }
            if !over {
                return Why::DontOvertake { partner: best };
            }
        }
        if let Some(keep) = self.lower_kept(card) {
            return Why::ClearHigh { keep };
        }
        if self.alone(card) {
            return Why::Void { suit };
        }
        if declarer_played {
            // The lowest card goes although the trick is past the declarer.
            return match self
                .view
                .hand
                .iter()
                .filter(|&c| below(card, c))
                .max_by_key(|c| c.index())
            {
                Some(keep) => Why::KeepHigh {
                    keep,
                    likelihood: past,
                },
                None => Why::ShedHigh,
            };
        }
        match self.can_get_under(card) {
            Some(likelihood) => Why::Strip { suit, likelihood },
            None => Why::Low { suit },
        }
    }

    fn throw_off(&self, card: Card) -> Why {
        let suit = card.suit();
        if self.alone(card) {
            return Why::Void { suit };
        }
        if let Some(keep) = self.lower_kept(card) {
            return Why::ClearHigh { keep };
        }
        // The lowest of its suit goes: name the lowest card kept elsewhere.
        match self
            .view
            .hand
            .iter()
            .filter(|c| c.suit() != suit)
            .min_by_key(|c| c.index() % 8)
        {
            Some(keep) => Why::KeepLow { keep },
            None => Why::ShedHigh,
        }
    }
}

/// The search behind the second step: the defenders play their best in one
/// distribution, the declarer plays what the own hand and the cards seen
/// suggest.
struct Trap {
    declarer: Seat,
    gone: CardSet,
    seen: HashMap<(u32, u32, u32, u32), f64>,
    nodes: u32,
}

impl Trap {
    fn new(declarer: Seat, gone: CardSet) -> Trap {
        Trap {
            declarer,
            gone,
            seen: HashMap::new(),
            nodes: 0,
        }
    }

    /// The share after the seat to move plays `card`.
    fn after(&mut self, pos: &Position, card: Card) -> Option<f64> {
        self.nodes = 0;
        let mut next = *pos;
        next.play(card);
        if next.declarer_tricks > 0 {
            return Some(1.0);
        }
        let gone = self.gone | CardSet::from_bits(1 << card.index());
        self.value(&next, gone)
    }

    fn value(&mut self, pos: &Position, gone: CardSet) -> Option<f64> {
        if pos.declarer_tricks > 0 {
            return Some(1.0);
        }
        if pos.hands[self.declarer.index()].is_empty() {
            return Some(0.0);
        }
        let key = (
            pos.hands[0].bits(),
            pos.hands[1].bits(),
            pos.hands[2].bits(),
            trick_key(&pos.trick),
        );
        if let Some(&value) = self.seen.get(&key) {
            return Some(value);
        }
        self.nodes += 1;
        if self.nodes > TRAP_NODES {
            return None;
        }
        let seat = pos.to_move();
        let value = if seat == self.declarer {
            let mut sum = 0.0;
            for (card, chance) in declarer_choice(pos, gone) {
                let mut next = *pos;
                next.play(card);
                sum += chance * self.value(&next, gone | CardSet::from_bits(1 << card.index()))?;
            }
            sum
        } else {
            let mut best: f64 = 0.0;
            let legal = legal_cards(NULL, pos.hands[seat.index()], pos.trick.led());
            let out = pos.hands[0] | pos.hands[1] | pos.hands[2];
            let mut last: Option<Card> = None;
            for card in legal {
                // Of two neighbours one is enough.
                if last.is_some_and(|l| {
                    l.suit() == card.suit()
                        && (l.index() + 1..card.index())
                            .filter_map(Card::from_index)
                            .all(|c| !out.contains(c))
                }) {
                    last = Some(card);
                    continue;
                }
                last = Some(card);
                let mut next = *pos;
                next.play(card);
                best = best.max(self.value(&next, gone | CardSet::from_bits(1 << card.index()))?);
                if best >= 1.0 {
                    break;
                }
            }
            best
        };
        self.seen.insert(key, value);
        Some(value)
    }
}

fn trick_key(trick: &Trick) -> u32 {
    let mut key = trick.leader.map_or(3, |s| s.index() as u32);
    for card in trick.cards {
        key = key * 33 + card.map_or(32, |c| u32::from(c.index()));
    }
    key
}

/// What a declarer who sees only the own hand and the cards played does, with
/// the chance of each card.
pub(crate) fn declarer_choice(pos: &Position, gone: CardSet) -> Vec<(Card, f64)> {
    let hand = pos.hands[pos.declarer.index()];
    let led = pos.trick.led();
    let legal = legal_cards(NULL, hand, led);
    let lowest = || {
        legal
            .iter()
            .min_by_key(|c| c.index() % 8)
            .map(|c| vec![(c, 1.0)])
            .unwrap_or_default()
    };
    let Some(led) = led else {
        return lowest();
    };
    if legal.iter().all(|c| c.suit() == led.suit()) {
        let mut best = led;
        for &seen in pos.trick.cards.iter().flatten() {
            if NULL.beats(seen, best, led) {
                best = seen;
            }
        }
        // The highest card that stays under, else the lowest.
        return match legal
            .iter()
            .filter(|&c| below(c, best))
            .max_by_key(|c| c.index())
        {
            Some(card) => vec![(card, 1.0)],
            None => lowest(),
        };
    }
    // Throwing off: the top card of a dangerous suit, more often the worse.
    let unseen = CardSet::ALL - hand - gone;
    let risky: Vec<(Card, f64)> = Suit::ALL
        .into_iter()
        .filter_map(|suit| {
            let own = legal & suit.cards();
            let risk = own
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let under = (unseen & suit.cards())
                        .iter()
                        .filter(|&u| below(u, c))
                        .count();
                    under.saturating_sub(i)
                })
                .max()?;
            let top = own.iter().max_by_key(|c| c.index())?;
            (risk > 0).then_some((top, (risk * risk) as f64))
        })
        .collect();
    let sum: f64 = risky.iter().map(|r| r.1).sum();
    if sum > 0.0 {
        risky.into_iter().map(|(c, w)| (c, w / sum)).collect()
    } else {
        legal
            .iter()
            .max_by_key(|c| c.index() % 8)
            .map(|c| vec![(c, 1.0)])
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use skat_core::{Game, RuleConfig};

    use super::*;

    /// Every reason's likelihood word over seeded defender decisions, judged
    /// on the real deal alone, as if it were every distribution or one
    /// sample.
    fn words(exact: bool) -> Vec<Likelihood> {
        let mut words = Vec::new();
        for seed in 0..40 {
            let mut game = Game::new(seed, RuleConfig::default());
            for action in [Action::Bid(18), Action::Pass, Action::Pass] {
                game.apply(action).unwrap();
            }
            while let Some(seat) = game.current_seat() {
                let view = game.view(seat);
                let action = match view.phase {
                    Phase::SkatAufnahme => Action::Hand,
                    Phase::Ansage => *view
                        .legal_actions
                        .iter()
                        .find(|a| matches!(a, Action::Announce(x) if x.game == NULL && !x.ouvert))
                        .unwrap(),
                    _ => view.legal_actions[0],
                };
                if defending(&view) && view.legal_actions.len() > 1 {
                    let world = World::from_omniscient(&game.omniscient_view());
                    let (defence, _) =
                        judge(&view, &[world], &[1.0], exact, CardSet::ALL, None).unwrap();
                    words.extend(match defence.why {
                        Why::GoOver { likelihood, .. }
                        | Why::Strip { likelihood, .. }
                        | Why::DeclarerVoid { likelihood, .. } => likelihood,
                        _ => None,
                    });
                }
                game.apply(action).unwrap();
            }
        }
        words
    }

    #[test]
    fn only_enumeration_makes_a_hidden_fact_certain() {
        let sampled = words(false);
        assert!(!sampled.is_empty());
        assert!(sampled.iter().all(|&w| w == Likelihood::VeryLikely));
        let exact = words(true);
        assert!(exact.iter().all(|&w| w == Likelihood::Certain));
        assert_eq!(exact.len(), sampled.len());
    }
}
