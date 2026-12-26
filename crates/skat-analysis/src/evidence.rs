// SPDX-License-Identifier: EUPL-1.2

//! Opponent model: heuristic, fallible evidence from the bidding and from
//! card play.
//!
//! Sampling ([`crate::sampling`]) draws distributions uniformly within the
//! hard constraints. This module only weights each sample by how well the
//! other seats' bidding fits their hypothetical cards, assuming they bid
//! like the continuation policy ([`crate::policy`]):
//!
//! - a seat that bid or held a value its cards would not reach under the
//!   policy keeps weight [`BID_MISMATCH`],
//! - a seat that passed although the policy would have gone on keeps
//!   weight [`PASS_MISMATCH`] (passing with a good hand happens more often).
//!
//!
//! Play is read the same way ([`Evidence`]): a signal play of another seat
//! (a card into a partner's trick, a card thrown off instead of following)
//! keeps weight [`PLAY_MISMATCH`] if the continuation card policy
//! ([`crate::baseline`]) would have played a card of a different value from
//! that seat's hypothetical hand. Null has its own signals: a card played
//! under the trick says the seat holds nothing between it and the card it
//! stayed under ([`NULL_UNDER_MISMATCH`] for the declarer, [`PLAY_MISMATCH`]
//! for a defender under the declarer), and a suit thrown off is nearly empty
//! ([`NULL_THROW_MISMATCH`]). A declarer's Skat keeps weight
//! [`DRUECKEN_MISMATCH`] if the discard rule would not have put those cards
//! away.
//!
//! Weights are never zero, so no distribution that satisfies the hard
//! constraints is excluded, and conflicting evidence only multiplies down.
//! The effective sample size reports how much the weights concentrate.

use skat_core::{
    Action, BidRecord, Call, Card, CardSet, GameType, Phase, PlayerView, Seat, Trick, legal_cards,
    reizwerte,
};

use crate::hand::power;
use crate::policy::{self, choose_game};
use crate::sampling::World;
use crate::{TrickState, baseline};

/// Weight factor when a seat's bid or hold exceeds its policy limit.
pub const BID_MISMATCH: f64 = 0.25;
/// Weight factor when a seat passed below its policy limit.
pub const PASS_MISMATCH: f64 = 0.5;
/// Weight factor when a seat's card into a partner's trick, or thrown off,
/// is not what the card policy would have played.
pub const PLAY_MISMATCH: f64 = 0.5;
/// Weight factor when the Null declarer stayed under a card although it held
/// a higher one that would also have stayed under: hardly anyone does that.
pub const NULL_UNDER_MISMATCH: f64 = 0.15;
/// Weight factor when a Null player threw off a suit and still holds
/// [`NULL_LONG`] cards or more of it.
pub const NULL_THROW_MISMATCH: f64 = 0.5;
/// Cards of a thrown suit from which it was not being emptied.
const NULL_LONG: usize = 2;
/// Weight factor when the declarer's Skat is not what the discard rule
/// would have put away.
pub const DRUECKEN_MISMATCH: f64 = 0.5;
/// Card points from which a card into the partner's trick is Schmieren.
const SCHMIER_AUGEN: u8 = 4;

/// What the bidding showed about one seat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BidSignal {
    /// Highest value the seat bid or held; 0 if none.
    pub shown: u16,
    /// Lowest value the seat refused by passing; `None` if it did not pass.
    pub refused: Option<u16>,
}

/// Bidding signals of all seats, read from a public bidding history.
pub fn signals(history: &[BidRecord]) -> [BidSignal; 3] {
    let mut out = [BidSignal::default(); 3];
    let mut standing = 0u16;
    for record in history {
        let signal = &mut out[record.seat.index()];
        match record.call {
            Call::Bid(value) | Call::Hold(value) => {
                signal.shown = signal.shown.max(value);
                standing = standing.max(value);
            }
            Call::Pass => {
                let next = reizwerte()
                    .into_iter()
                    .find(|&v| v > standing)
                    .unwrap_or(18);
                signal.refused = Some(next);
            }
        }
    }
    out
}

/// The cards a seat held when bidding, as far as `world` and the public
/// play tell: its current hand plus the cards it played. For a declarer
/// after pickup this is its twelve cards (hand, played cards and the
/// discard), an approximation of the ten it bid with.
pub fn bidding_cards(view: &PlayerView, world: &World, seat: Seat) -> CardSet {
    let mut cards = world.hands[seat.index()];
    for trick in &view.tricks {
        for i in 0..3 {
            if trick.seat_of(i) == seat {
                cards.insert(trick.cards[i]);
            }
        }
    }
    if let Some(leader) = view.current_trick.leader {
        for (i, card) in view.current_trick.cards.iter().enumerate() {
            if let Some(card) = card
                && Seat::from_index(leader.index() + i) == seat
            {
                cards.insert(*card);
            }
        }
    }
    if view.declarer == Some(seat) && view.hand_game == Some(false) {
        cards |= world.skat;
    }
    cards
}

/// One observation that can down-weight a distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Factor {
    /// `seat` bid or held more than its cards would reach.
    Bid(Seat),
    /// `seat` passed although its cards would have gone on.
    Pass(Seat),
    /// The declarer put away cards the discard rule would have kept.
    Druecken,
    /// The signal play at this position of [`Evidence::play`] does not fit.
    Play(usize),
}

const BIDDING_FACTORS: usize = 6;
const DRUECKEN_FACTOR: usize = BIDDING_FACTORS;
const FIRST_PLAY_FACTOR: usize = DRUECKEN_FACTOR + 1;

impl Factor {
    /// Position of this factor in the mask of [`Evidence::applied`].
    pub fn index(self) -> usize {
        match self {
            Factor::Bid(seat) => seat.index() * 2,
            Factor::Pass(seat) => seat.index() * 2 + 1,
            Factor::Druecken => DRUECKEN_FACTOR,
            Factor::Play(i) => FIRST_PLAY_FACTOR + i,
        }
    }

    /// The factor at `index`.
    pub fn from_index(index: usize) -> Factor {
        match index {
            DRUECKEN_FACTOR => Factor::Druecken,
            i if i >= FIRST_PLAY_FACTOR => Factor::Play(i - FIRST_PLAY_FACTOR),
            i if i.is_multiple_of(2) => Factor::Bid(Seat::from_index(i / 2)),
            i => Factor::Pass(Seat::from_index(i / 2)),
        }
    }

    /// The weight factor it contributes when it applies; a signal play's
    /// own factor is [`Evidence::value`].
    fn value(self) -> f64 {
        match self {
            Factor::Bid(_) => BID_MISMATCH,
            Factor::Pass(_) => PASS_MISMATCH,
            Factor::Druecken => DRUECKEN_MISMATCH,
            Factor::Play(_) => PLAY_MISMATCH,
        }
    }
}

/// What a signal play looked like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlaySignal {
    /// Points into the partner's trick (Schmieren).
    Schmier,
    /// A low card into the partner's trick although Schmieren was possible.
    NoSchmier,
    /// A card thrown off instead of following or trumping.
    Discard,
    /// Null: a card played under the trick.
    Under {
        /// The card it stayed under.
        over: Card,
    },
    /// Null: a card thrown off instead of following.
    Throw,
}

/// One signal play of another seat.
#[derive(Clone, Debug)]
pub struct SignalPlay {
    /// Who played.
    pub seat: Seat,
    /// The card.
    pub card: Card,
    /// How it looked.
    pub signal: PlaySignal,
    /// The seat's cards from this play on.
    later: CardSet,
    /// The position as the seat saw it, without its cards.
    before: PlayerView,
    /// The seat is the declarer.
    declarer: bool,
}

/// The evidence of one permitted view, ready to weight distributions.
#[derive(Clone, Debug)]
pub struct Evidence<'a> {
    view: &'a PlayerView,
    signals: [BidSignal; 3],
    plays: Vec<SignalPlay>,
    druecken: Option<(Seat, GameType)>,
}

impl<'a> Evidence<'a> {
    /// Bidding and card play: what the coach reads.
    pub fn new(view: &'a PlayerView) -> Evidence<'a> {
        let mut out = Evidence::bidding_only(view);
        let (Some(contract), Some(declarer)) = (view.contract, view.declarer) else {
            return out;
        };
        if view.phase != Phase::Spiel {
            return out;
        }
        if declarer != view.seat && view.hand_game == Some(false) {
            out.druecken = Some((declarer, contract.game));
        }
        out.plays = signal_plays(view, contract.game, declarer);
        out
    }

    /// The bidding alone: what the sampling opponents use (`docs/ai.md`).
    pub fn bidding_only(view: &'a PlayerView) -> Evidence<'a> {
        Evidence {
            view,
            signals: signals(&view.bidding),
            plays: Vec::new(),
            druecken: None,
        }
    }

    /// The signal play behind [`Factor::Play`].
    pub fn play(&self, index: usize) -> &SignalPlay {
        &self.plays[index]
    }

    /// Which factors down-weight `world`, bit [`Factor::index`].
    pub fn applied(&self, world: &World) -> u64 {
        let view = self.view;
        let mut mask = 0u64;
        for seat in Seat::ALL {
            if seat == view.seat {
                continue;
            }
            let (_, limit) = choose_game(bidding_cards(view, world, seat));
            let signal = self.signals[seat.index()];
            if signal.shown > limit {
                mask |= 1 << Factor::Bid(seat).index();
            }
            if signal.refused.is_some_and(|r| limit >= r) {
                mask |= 1 << Factor::Pass(seat).index();
            }
        }
        if let Some((declarer, game)) = self.druecken
            && world.skat.len() == 2
        {
            let twelve = bidding_cards(view, world, declarer);
            if !policy::would_discard(game, twelve, world.skat) {
                mask |= 1 << Factor::Druecken.index();
            }
        }
        for (i, play) in self.plays.iter().enumerate() {
            if !play.fits(world) {
                mask |= 1 << Factor::Play(i).index();
            }
        }
        mask
    }

    /// Weight of `world`: the product of the factors that apply.
    pub fn weight(&self, world: &World) -> f64 {
        self.weight_of(self.applied(world))
    }

    /// Weight of a distribution whose applied factors are `applied`.
    pub fn weight_of(&self, applied: u64) -> f64 {
        let mut rest = applied;
        let mut weight = 1.0;
        while rest != 0 {
            weight *= self.value(Factor::from_index(rest.trailing_zeros() as usize));
            rest &= rest - 1;
        }
        weight
    }

    /// The weight `factor` contributes when it applies.
    pub fn value(&self, factor: Factor) -> f64 {
        match factor {
            Factor::Play(i) => match self.plays[i].signal {
                PlaySignal::Under { .. } if self.plays[i].declarer => NULL_UNDER_MISMATCH,
                PlaySignal::Throw => NULL_THROW_MISMATCH,
                _ => PLAY_MISMATCH,
            },
            other => other.value(),
        }
    }
}

/// [`Evidence::weight`] for a single distribution.
pub fn weight(view: &PlayerView, world: &World) -> f64 {
    Evidence::new(view).weight(world)
}

impl SignalPlay {
    /// Whether this play says something about where `card` is: a Null play
    /// speaks only about the suit it was made in.
    pub fn speaks_about(&self, card: Card) -> bool {
        match self.signal {
            PlaySignal::Under { over } => {
                card.suit() == self.card.suit() && between(card, self.card, over)
            }
            PlaySignal::Throw => card.suit() == self.card.suit(),
            _ => true,
        }
    }

    /// Whether the card policy, holding what `world` gives the seat, would
    /// have played a card of the same value.
    fn fits(&self, world: &World) -> bool {
        let mut view = self.before.clone();
        let Some(game) = view.contract.map(|c| c.game) else {
            return true;
        };
        view.hand = world.hands[self.seat.index()] | self.later;
        let rest = || (view.hand - CardSet::single(self.card)).iter();
        match self.signal {
            PlaySignal::Under { over } => {
                return !rest()
                    .any(|c| c.suit() == self.card.suit() && between(c, self.card, over));
            }
            PlaySignal::Throw => {
                return rest().filter(|c| c.suit() == self.card.suit()).count() < NULL_LONG;
            }
            _ => {}
        }
        if view.declarer == Some(self.seat) && view.hand_game == Some(false) {
            view.own_skat = Some(world.skat);
        }
        let legal = legal_cards(game, view.hand, view.current_trick.led());
        view.legal_actions = legal.iter().map(Action::Play).collect();
        let Some(rule) = baseline::rule(&view) else {
            return true;
        };
        let value = |c: Card| (game.is_trump(c), c.augen());
        value(rule.card) == value(self.card)
    }
}

/// Whether `card` ranks between `low` and `high` in a Null suit.
fn between(card: Card, low: Card, high: Card) -> bool {
    let p = |c| power(GameType::Null, c);
    p(low) < p(card) && p(card) < p(high)
}

/// The signal plays of the other seats, oldest first.
fn signal_plays(view: &PlayerView, game: GameType, declarer: Seat) -> Vec<SignalPlay> {
    let current = view.current_trick.leader.map(|leader| {
        (
            leader,
            view.current_trick.cards.iter().flatten().copied().collect(),
        )
    });
    let tricks: Vec<(Seat, Vec<Card>)> = view
        .tricks
        .iter()
        .map(|t| (t.leader, t.cards.to_vec()))
        .chain(current)
        .collect();
    let mut base = view.clone();
    base.current_trick = Trick::default();
    base.tricks.clear();
    base.own_skat = None;
    base.declarer_cards = None;
    base.bidding.clear();
    base.legal_actions.clear();
    base.phase = Phase::Spiel;

    let mut out = Vec::new();
    for (t, (leader, cards)) in tricks.iter().enumerate() {
        for (i, &card) in cards.iter().enumerate().skip(1) {
            let seat = Seat::from_index(leader.index() + i);
            if seat == view.seat {
                continue;
            }
            let mut on_table = Trick {
                leader: Some(*leader),
                cards: [None; 3],
            };
            for (slot, &c) in on_table.cards.iter_mut().zip(&cards[..i]) {
                *slot = Some(c);
            }
            let state = TrickState::of(game, &on_table);
            let partner_wins = seat != declarer && state.best_seat.is_some_and(|s| s != declarer);
            let follows = game.follow(card) == game.follow(cards[0]);
            // The open Null declarer's cards are seen; nothing to read.
            if game == GameType::Null && seat == declarer && view.declarer_cards.is_some() {
                continue;
            }
            let signal = if game == GameType::Null {
                let over = state.best.expect("a led trick");
                if !follows {
                    PlaySignal::Throw
                } else if !game.beats(card, over, cards[0])
                    && (seat == declarer || state.best_seat == Some(declarer))
                {
                    PlaySignal::Under { over }
                } else {
                    continue;
                }
            } else if partner_wins && !game.is_trump(card) {
                if card.augen() >= SCHMIER_AUGEN {
                    PlaySignal::Schmier
                } else {
                    PlaySignal::NoSchmier
                }
            } else if !follows && !game.is_trump(card) {
                PlaySignal::Discard
            } else {
                continue;
            };
            let later: CardSet = tricks[t..]
                .iter()
                .flat_map(|(leader, cards)| {
                    cards.iter().enumerate().filter_map(move |(j, &c)| {
                        (Seat::from_index(leader.index() + j) == seat).then_some(c)
                    })
                })
                .collect();
            let mut before = base.clone();
            before.seat = seat;
            before.current_seat = Some(seat);
            before.tricks = view.tricks[..t].to_vec();
            before.current_trick = on_table;
            if seat != declarer {
                before.declarer_cards = view.declarer_cards.map(|now| {
                    now | tricks[t..]
                        .iter()
                        .flat_map(|(leader, cards)| {
                            cards.iter().enumerate().filter_map(move |(j, &c)| {
                                (Seat::from_index(leader.index() + j) == declarer).then_some(c)
                            })
                        })
                        .collect::<CardSet>()
                });
            }
            out.push(SignalPlay {
                seat,
                card,
                signal,
                later,
                before,
                declarer: seat == declarer,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factor_indices_round_trip_and_weights_multiply() {
        for i in 0..40 {
            assert_eq!(Factor::from_index(i).index(), i);
        }
        let view = skat_core::Game::new(1, skat_core::RuleConfig::default()).view(Seat::Vorhand);
        let evidence = Evidence::bidding_only(&view);
        assert_eq!(evidence.weight_of(0), 1.0);
        let mask =
            1 << Factor::Bid(Seat::Vorhand).index() | 1 << Factor::Pass(Seat::Hinterhand).index();
        assert_eq!(evidence.weight_of(mask), BID_MISMATCH * PASS_MISMATCH);
    }

    #[test]
    fn signals_from_history() {
        let history = [
            BidRecord {
                seat: Seat::Mittelhand,
                call: Call::Bid(18),
            },
            BidRecord {
                seat: Seat::Vorhand,
                call: Call::Hold(18),
            },
            BidRecord {
                seat: Seat::Mittelhand,
                call: Call::Pass,
            },
            BidRecord {
                seat: Seat::Hinterhand,
                call: Call::Pass,
            },
        ];
        let s = signals(&history);
        assert_eq!(s[Seat::Vorhand.index()].shown, 18);
        assert_eq!(s[Seat::Mittelhand.index()].shown, 18);
        assert_eq!(s[Seat::Mittelhand.index()].refused, Some(20));
        assert_eq!(s[Seat::Hinterhand.index()].refused, Some(20));
        assert_eq!(s[Seat::Vorhand.index()].refused, None);
    }
}
