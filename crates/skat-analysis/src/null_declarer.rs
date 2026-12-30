// SPDX-License-Identifier: EUPL-1.2

//! Null and Null Ouvert from the declarer's seat (#865): which card, and why.
//!
//! Every legal card is judged on the distributions of the seat's own
//! information set, in three steps:
//!
//! 1. how often the Null survives double-dummy after the card,
//! 2. among equal cards, how often it survives defenders who do not always
//!    find the right card ([`playout`]); this is also the best practical try
//!    of a Null that is lost against correct play,
//! 3. among equal cards, the rule a club player follows ([`Why`]).
//!
//! The reason and the dangerous suit are read from the cards of the view only,
//! so they never state where a hidden card lies. Live advice, the note after
//! the move and the review use this one ranking and name the same card.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_core::{Action, Card, CardSet, GameType, Phase, PlayerView, Seat, Suit, legal_cards};

use crate::analysis::own_worlds_for;
use crate::budget::{Cancel, Meter};
use crate::declarer::HiddenModel;
use crate::double_dummy::{Position, Solver, TrickClass};
use crate::evidence::Evidence;
use crate::null_defence::{below, declarer_choice, played};
use crate::sampling::{HiddenCards, World};

const NULL: GameType = GameType::Null;

/// Distributions a card is judged on. Fixed, so that live advice and the
/// later review of the same position agree.
pub const SAMPLES: usize = 40;

/// Playouts per distribution against defenders who err.
const PLAYOUTS: u64 = 8;

/// Survival shares this close are equal.
const TIE: f64 = 0.025;

/// Shares against erring defenders this close are equal.
const TRY_TIE: f64 = 0.04;

/// A survival share this much lower than the advised card's is a mistake.
const CLEAR_SURVIVAL: f64 = 0.2;

/// With equal survival, a share against erring defenders this much lower is a
/// mistake.
const CLEAR_TRY: f64 = 0.15;

/// What the Null looks like after the recommended card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Outlook {
    /// It depends on the hidden cards or on the play.
    Open,
    /// The declarer cannot be made to take a trick any more.
    Safe,
    /// Correct defence beats it whatever the declarer plays.
    Lost,
}

/// Why the card, in terms of the cards the seat can see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Why {
    /// The only legal card.
    Forced,
    /// Every legal card takes this trick: the Null is over.
    TakesTrick,
    /// The highest card that still stays under the trick.
    HighestUnder {
        /// The card winning so far.
        over: Card,
    },
    /// A card that stays under, keeping a higher one that does too.
    Under {
        /// The card winning so far.
        over: Card,
    },
    /// No card stays under; a defender still plays and may go over.
    Over {
        /// The lowest legal card.
        lowest: bool,
    },
    /// Throwing off the top card of a suit with a gap below.
    ThrowRisk {
        /// The dangerous suit.
        suit: Suit,
    },
    /// Throwing off the last card of a suit: it cannot force a trick later.
    Void {
        /// The suit.
        suit: Suit,
    },
    /// Throwing off the highest card of its suit while nothing is at stake.
    ShedHigh,
    /// Throwing off a card that is not the highest of its suit.
    Discard,
    /// Leading the suit without a gap first.
    LeadSafe {
        /// The safe suit.
        suit: Suit,
        /// The dangerous suit kept back, if any.
        risky: Option<Suit>,
    },
    /// Leading a card with few or no unseen cards below it.
    LeadUnder {
        /// The suit.
        suit: Suit,
        /// Unseen cards of the suit below the card.
        below: u8,
    },
}

/// The recommended card of a Null declarer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Declarer {
    /// Recommended legal card.
    pub card: Card,
    /// The reason.
    pub why: Why,
    /// The own suit with the widest gap below, from the seen cards alone.
    pub danger: Option<Suit>,
    /// What the Null looks like after the card.
    pub outlook: Outlook,
    /// The outlook is proven: by the cards seen or by every distribution.
    pub certain: bool,
}

/// How one legal card does on the examined distributions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    /// The card.
    pub card: Card,
    /// Weighted share with the Null saved double-dummy.
    pub survives: f64,
    /// Weighted share saved against defenders who err.
    pub tries: f64,
    /// The card takes the trick whatever follows.
    pub takes: bool,
    /// The reason that names the card.
    pub why: Why,
}

/// How a card the declarer played compares with the advised one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Judged {
    /// The advised card or one as good.
    Fine,
    /// Clearly worse: the difference of the shares.
    Worse(f64),
    /// Somewhat weaker, not clearly enough to call it a mistake.
    Unclear,
}

/// The advice with every legal card's score.
#[derive(Clone, Debug, PartialEq)]
pub struct Ranking {
    /// The recommendation.
    pub advice: Declarer,
    /// Every legal card.
    pub scores: Vec<Score>,
}

impl Ranking {
    /// How `card` compares with the advised one; `None` if it is not legal.
    pub fn judge(&self, card: Card) -> Option<Judged> {
        let own = self.scores.iter().find(|s| s.card == card)?;
        let best = self.scores.iter().find(|s| s.card == self.advice.card)?;
        let survival = best.survives - own.survives;
        let tries = best.tries - own.tries;
        Some(if card == best.card {
            Judged::Fine
        } else if own.takes && !best.takes {
            Judged::Worse(survival.max(tries).max(CLEAR_SURVIVAL))
        } else if survival >= CLEAR_SURVIVAL {
            Judged::Worse(survival)
        } else if survival > TIE {
            Judged::Unclear
        } else if tries >= CLEAR_TRY {
            Judged::Worse(tries)
        } else if tries <= TRY_TIE + TIE {
            Judged::Fine
        } else {
            Judged::Unclear
        })
    }
}

fn declaring(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.contract.is_some_and(|c| c.game == NULL)
        && view.declarer == Some(view.seat)
        && view.current_seat == Some(view.seat)
}

/// The advice for `view` from its own information set; `None` unless the
/// seat declares a Null and it is its turn to play.
pub fn advise(view: &PlayerView, seed: u64, cancel: Option<&Cancel>) -> Option<Ranking> {
    if !declaring(view) {
        return None;
    }
    let hidden = HiddenCards::from_view(view).ok()?;
    let (worlds, exact) = own_worlds_for(view, &hidden, SAMPLES, seed, HiddenModel::default());
    let evidence = Evidence::new(view);
    let weights: Vec<f64> = worlds.iter().map(|w| evidence.weight(w)).collect();
    rank(view, &worlds, &weights, exact, seed, cancel)
}

/// [`advise`] on the real deal (God Mode, D-62).
pub fn advise_known(
    view: &PlayerView,
    world: World,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<Ranking> {
    if !declaring(view) {
        return None;
    }
    rank(view, &[world], &[1.0], true, seed, cancel)
}

/// The cards neither the seat nor the table has shown.
fn unseen(view: &PlayerView) -> CardSet {
    CardSet::ALL - view.hand - played(view) - view.own_skat.unwrap_or(CardSet::EMPTY)
}

/// The widest gap of `own` cards of `suit`: how many more unseen cards lie
/// below a card than the own cards below it can duck. At most zero, the suit
/// can always be played under.
fn gap(own: CardSet, unseen: CardSet, suit: Suit) -> i8 {
    let mut cards: Vec<Card> = (own & suit.cards()).iter().collect();
    cards.sort_by_key(|c| c.index());
    cards
        .iter()
        .enumerate()
        .map(|(i, &card)| {
            let under = (unseen & suit.cards())
                .iter()
                .filter(|&u| below(u, card))
                .count();
            under as i8 - i as i8
        })
        .max()
        .unwrap_or(0)
}

/// The suit of `own` with the widest gap.
pub(crate) fn danger(own: CardSet, unseen: CardSet) -> Option<Suit> {
    Suit::ALL
        .into_iter()
        .map(|s| (gap(own, unseen, s), s))
        .filter(|&(g, _)| g > 0)
        .max_by_key(|&(g, _)| g)
        .map(|(_, s)| s)
}

/// The card winning the trick so far.
fn winning(view: &PlayerView) -> Option<Card> {
    let led = view.current_trick.led()?;
    view.current_trick
        .cards
        .iter()
        .flatten()
        .copied()
        .reduce(|best, card| {
            if NULL.beats(card, best, led) {
                card
            } else {
                best
            }
        })
}

/// What the reasons are read from.
struct Table<'a> {
    view: &'a PlayerView,
    legal: &'a [Card],
    unseen: CardSet,
}

impl Table<'_> {
    fn under(&self, card: Card) -> bool {
        match (self.view.current_trick.led(), winning(self.view)) {
            (Some(led), Some(best)) => !NULL.beats(card, best, led),
            _ => false,
        }
    }

    /// The card takes the trick whatever the others do: no card still to be
    /// played to it can go over.
    fn takes(&self, card: Card) -> bool {
        let trick = self.view.current_trick;
        let off_suit = trick.led().is_some_and(|l| l.suit() != card.suit());
        if off_suit || self.under(card) {
            return false;
        }
        trick.len() == 2 || !self.unseen.iter().any(|u| below(card, u))
    }

    fn why(&self, card: Card) -> Why {
        if self.legal.len() == 1 {
            return Why::Forced;
        }
        if self.legal.iter().all(|&c| self.takes(c)) {
            return Why::TakesTrick;
        }
        match self.view.current_trick.led() {
            None => self.lead(card),
            Some(led) if card.suit() == led.suit() => self.follow(card),
            Some(_) => self.throw_off(card),
        }
    }

    fn lead(&self, card: Card) -> Why {
        let suit = card.suit();
        let lower = (self.unseen & suit.cards())
            .iter()
            .filter(|&u| below(u, card))
            .count() as u8;
        if lower == 0 && gap(self.view.hand, self.unseen, suit) <= 0 {
            let risky = danger(self.view.hand, self.unseen);
            return Why::LeadSafe { suit, risky };
        }
        Why::LeadUnder { suit, below: lower }
    }

    fn follow(&self, card: Card) -> Why {
        let Some(over) = winning(self.view) else {
            return Why::Discard;
        };
        if self.under(card) {
            let higher = self.legal.iter().any(|&c| below(card, c) && self.under(c));
            return if higher {
                Why::Under { over }
            } else {
                Why::HighestUnder { over }
            };
        }
        Why::Over {
            lowest: !self.legal.iter().any(|&c| below(c, card)),
        }
    }

    fn throw_off(&self, card: Card) -> Why {
        let suit = card.suit();
        let top = !(self.view.hand & suit.cards())
            .iter()
            .any(|c| below(card, c));
        if top && gap(self.view.hand, self.unseen, suit) > 0 {
            return Why::ThrowRisk { suit };
        }
        if (self.view.hand & suit.cards()).len() == 1 {
            return Why::Void { suit };
        }
        if top { Why::ShedHigh } else { Why::Discard }
    }

    /// Preference among cards that do equally well: the club player's card.
    fn preference(&self, score: &Score) -> (u8, i8, i8) {
        let height = (score.card.index() % 8) as i8;
        match score.why {
            Why::Forced | Why::TakesTrick => (20, 0, height),
            Why::HighestUnder { .. } => (19, 0, height),
            Why::ThrowRisk { suit } => (18, gap(self.view.hand, self.unseen, suit), height),
            Why::Under { .. } => (17, 0, height),
            Why::LeadSafe { .. } => (16, 0, -height),
            Why::Void { .. } => (14, 0, height),
            Why::ShedHigh => (13, 0, height),
            Why::Over { .. } => (12, 0, -height),
            Why::LeadUnder { below, .. } => (10, -(below as i8), -height),
            Why::Discard => (5, 0, height),
        }
    }
}

fn rank(
    view: &PlayerView,
    worlds: &[World],
    weights: &[f64],
    exact: bool,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<Ranking> {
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
    let declarer = view.seat;
    let table = Table {
        view,
        legal: &legal,
        unseen: unseen(view),
    };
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
    let mut solver = Solver::new(NULL, declarer);
    let mut survives = vec![0.0; legal.len()];
    for (pos, &weight) in positions.iter().zip(weights) {
        for (i, &card) in legal.iter().enumerate() {
            if cancel.is_some_and(Cancel::is_cancelled) {
                return None;
            }
            let mut next = *pos;
            next.play(card);
            let mut meter = Meter::new(u64::MAX, cancel.cloned());
            if next.declarer_tricks == 0
                && solver.solve(&next, &mut meter).ok()?.tricks == TrickClass::None
            {
                survives[i] += weight / total;
            }
        }
    }
    let top = survives.iter().copied().fold(0.0, f64::max);
    let mut tries = vec![0.0; legal.len()];
    if legal.len() > 1 && top < 1.0 - TIE {
        let gone = played(view);
        for (w, (pos, &weight)) in positions.iter().zip(weights).enumerate() {
            if cancel.is_some_and(Cancel::is_cancelled) {
                return None;
            }
            for (i, &card) in legal.iter().enumerate() {
                for n in 0..PLAYOUTS {
                    // The same random defence for every card.
                    let mut rng = ChaCha8Rng::seed_from_u64(
                        seed ^ ((w as u64) << 32 | n).wrapping_mul(0x9E37_79B9_7F4A_7C15),
                    );
                    if playout(pos, card, gone, &mut rng) {
                        tries[i] += weight / total / PLAYOUTS as f64;
                    }
                }
            }
        }
    }
    let scores: Vec<Score> = legal
        .iter()
        .enumerate()
        .map(|(i, &card)| Score {
            card,
            survives: survives[i],
            tries: tries[i],
            takes: table.takes(card),
            why: table.why(card),
        })
        .collect();
    let tied: Vec<&Score> = scores.iter().filter(|s| s.survives >= top - TIE).collect();
    let best_try = tied.iter().map(|s| s.tries).fold(0.0, f64::max);
    let best = *tied
        .into_iter()
        .filter(|s| s.tries >= best_try - TRY_TIE)
        .max_by_key(|s| table.preference(s))?;

    let rest = view.hand - CardSet::from_bits(1 << best.card.index());
    // Proven by the cards alone: the trick is not the declarer's and no suit
    // left has a gap.
    let proven = !view.current_trick.is_empty()
        && !best.takes
        && (table.under(best.card)
            || view
                .current_trick
                .led()
                .is_some_and(|l| l.suit() != best.card.suit()))
        && danger(rest, table.unseen).is_none();
    let (outlook, certain) = if proven {
        (Outlook::Safe, true)
    } else if top >= 1.0 - 1e-9 {
        (Outlook::Safe, exact)
    } else if top <= 0.0 {
        (Outlook::Lost, exact || best.takes)
    } else {
        (Outlook::Open, false)
    };
    Some(Ranking {
        advice: Declarer {
            card: best.card,
            why: best.why,
            danger: danger(view.hand, table.unseen),
            outlook,
            certain,
        },
        scores,
    })
}

/// Whether the declarer survives after `card` against defenders who favour
/// the usual cards but do not see through the deal.
fn playout(pos: &Position, card: Card, mut gone: CardSet, rng: &mut ChaCha8Rng) -> bool {
    let mut pos = *pos;
    let mut next = Some(card);
    loop {
        let card = match next.take() {
            Some(card) => card,
            None => {
                if pos.declarer_tricks > 0 {
                    return false;
                }
                if pos.hands[pos.declarer.index()].is_empty() {
                    return true;
                }
                choice(&pos, gone, rng)
            }
        };
        pos.play(card);
        gone |= CardSet::from_bits(1 << card.index());
    }
}

/// One card of a playout.
fn choice(pos: &Position, gone: CardSet, rng: &mut ChaCha8Rng) -> Card {
    let seat: Seat = pos.to_move();
    let weighted: Vec<(Card, f64)> = if seat == pos.declarer {
        declarer_choice(pos, gone)
    } else {
        let led = pos.trick.led();
        let mut cards: Vec<Card> = legal_cards(NULL, pos.hands[seat.index()], led)
            .iter()
            .collect();
        // Low cards when leading or following, high ones when throwing off.
        cards.sort_by_key(|c| c.index() % 8);
        if led.is_none_or(|l| cards.iter().any(|c| c.suit() == l.suit())) {
            cards.reverse();
        }
        cards
            .into_iter()
            .enumerate()
            .map(|(i, c)| (c, ((i + 1) * (i + 1)) as f64))
            .collect()
    };
    let sum: f64 = weighted.iter().map(|w| w.1).sum();
    // 53 random bits as a share of the weights.
    let mut left = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * sum;
    for &(card, weight) in &weighted {
        if left < weight {
            return card;
        }
        left -= weight;
    }
    weighted[weighted.len() - 1].0
}
