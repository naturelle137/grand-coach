// SPDX-License-Identifier: EUPL-1.2

//! The plan for the whole game (#833): what wins it, what can go wrong and
//! what to do first, for the declarer and a defender of a Farbspiel or Grand
//! and for a Null declarer.
//!
//! Every counted fact (Trumpf out, standing cards, losers, Augen) is exact
//! and read from the permitted view alone. The only estimate is the suit the
//! declarer is short in, from the sampled distributions and evidence of the
//! card reading, and it is named with the card reading's likelihood words.
//! The first step is the card the caller advises ([`plan`]); the plan is
//! worded around it and never proposes another one.
//!
//! The plan is rebuilt at every decision from the current view. What no
//! longer holds compared with the position at the seat's first own card
//! ([`Broken`]) is read from that position, rebuilt from the same view.

use skat_core::{Card, CardSet, Follow, GameType, Phase, PlayerView, Rank, Seat, Suit, Trick};

use crate::Knowledge;
use crate::analysis::own_worlds_for;
use crate::declarer::HiddenModel;
use crate::evidence::Evidence;
use crate::null_declarer;
use crate::reading::{LIKELIHOOD_SAMPLES, Likelihood};
use crate::sampling::HiddenCards;

/// Augen the declarer needs.
const DECLARER_GOAL: u8 = 61;
/// Augen the defenders need.
const DEFENDER_GOAL: u8 = 60;
/// Seed stream of the short-suit estimate.
const PLAN_STREAM: u64 = 0x91a4_0b5e;
/// At most this many cards of a suit make the declarer short in it.
const SHORT: usize = 1;
/// Trumpf still out that make a one-sided split worth a warning.
const BAD_SPLIT: usize = 3;

/// What the declarer does about the Trumpf still out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TrumpfPlan {
    /// No Trumpf is outside the own hand.
    NoneOut,
    /// Draw them.
    Draw,
    /// Keep them to trump this side suit.
    Ruff(Suit),
    /// Too few own Trumpf to draw them.
    TooFew,
}

/// The declarer's plan.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Declaring {
    /// Trumpf neither in the own hand, played nor discarded, highest first.
    pub trumpf_out: Vec<Card>,
    /// The Skat is unknown (Hand), so some of them may lie there.
    pub skat_unknown: bool,
    /// What to do about them.
    pub trumpf: TrumpfPlan,
    /// Own Trumpf no unseen Trumpf beats.
    pub sure: Vec<Card>,
    /// Own side cards no unseen card of the suit beats; they can be trumped
    /// while Trumpf are out.
    pub standing: Vec<Card>,
    /// Own side cards the cards still outside can take, one each, the lowest
    /// first; without the Zehnen. The rest become high once those have fallen.
    pub losers: Vec<Card>,
    /// Own Zehnen whose Ass is still outside: held back.
    pub held_tens: Vec<Card>,
    /// A loser suit short enough to be trumped once the losers are gone.
    pub ruff_after: Option<Suit>,
    /// A side suit the hand is void in: losers can be thrown when it is led.
    pub throw_on: Option<Suit>,
    /// Augen of the declarer so far, the known Skat included.
    pub own: u8,
    /// Augen still missing for 61.
    pub need: u8,
    /// Augen of the cards in `sure` and `standing`.
    pub high_augen: u8,
}

/// How a defender's opening suit reaches the declarer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Approach {
    /// The declarer plays directly behind the seat's lead.
    Through,
    /// The partner plays directly behind the seat's lead, the declarer last.
    ToPartner,
    /// The advised lead is a side card nothing unseen beats in its suit.
    Cash,
    /// The advised lead is a Trumpf.
    Trumpf,
}

/// What a defender opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Opening {
    /// The side suit; `None` for a Trumpf lead.
    pub suit: Option<Suit>,
    /// Why.
    pub approach: Approach,
    /// The advised card is this lead; otherwise it is for the seat's next
    /// turn to lead.
    pub now: bool,
}

/// The side suit the declarer is probably short in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ShortSuit {
    /// The suit.
    pub suit: Suit,
    /// Proven: the declarer holds no card of it.
    pub void: bool,
    /// How sure, in the card reading's words.
    pub likelihood: Likelihood,
}

/// A defender's plan.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Defending {
    /// What to open; `None` without a side card or an advised Trumpf lead.
    pub opening: Option<Opening>,
    /// Where the declarer is short, if the evidence says so.
    pub short: Option<ShortSuit>,
    /// Augen the two defenders have won.
    pub own: u8,
    /// Augen still missing for 60.
    pub need: u8,
    /// Own cards nothing unseen beats in their class.
    pub high: Vec<Card>,
}

/// A Null declarer's plan.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NullOpening {
    /// The own suit with the widest gap below.
    pub danger: Option<Suit>,
    /// The own cards of it, highest first.
    pub cards: Vec<Card>,
}

/// The plan of one role.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlanBody {
    /// Farbspiel or Grand, declarer.
    Declarer(Box<Declaring>),
    /// Farbspiel or Grand, defender.
    Defender(Box<Defending>),
    /// Null declarer.
    Null(Box<NullOpening>),
}

/// What no longer holds since the first own card.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Broken {
    /// One defender has no Trumpf: all those out are with the other.
    TrumpfSplit {
        /// The defender holding them.
        holder: Seat,
        /// How many.
        count: u8,
    },
    /// A side card that stood high was trumped.
    Trumped {
        /// The card.
        card: Card,
    },
    /// The own party has its winning Augen.
    Reached {
        /// Augen of the own party.
        own: u8,
    },
    /// The other party has its winning Augen.
    Lost {
        /// Augen of the other party.
        theirs: u8,
    },
    /// The declarer was not short in the named suit.
    NotShort {
        /// The suit.
        suit: Suit,
        /// The declarer's cards of it played so far.
        cards: Vec<Card>,
    },
    /// The Null's dangerous suit is dangerous no more.
    DangerGone {
        /// The suit.
        suit: Suit,
    },
}

/// The plan for the whole game at one own decision.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GamePlan {
    /// The advised card, the plan's first step.
    pub first: Option<Card>,
    /// This is the seat's first own card.
    pub opening: bool,
    /// The plan.
    pub body: PlanBody,
    /// What no longer holds from the first own card.
    pub broken: Vec<Broken>,
}

/// Whether a plan exists for `view`: an own card-play turn of a Farbspiel or
/// Grand, or of a Null declarer.
pub fn is_requestable(view: &PlayerView) -> bool {
    view.phase == Phase::Spiel
        && view.declarer.is_some()
        && view.current_seat == Some(view.seat)
        && view
            .contract
            .is_some_and(|c| c.game != GameType::Null || view.declarer == Some(view.seat))
}

/// The plan of `view`, worded around `first`, the card the shared analysis
/// advises here; `None` unless [`is_requestable`]. `seed` drives only the
/// short-suit estimate.
pub fn plan(view: &PlayerView, first: Option<Card>, seed: u64) -> Option<GamePlan> {
    if !is_requestable(view) {
        return None;
    }
    let game = view.contract?.game;
    let declarer = view.declarer?;
    let played_own = view.tricks.len();
    let start = start_view(view);
    let body = body(view, game, declarer, first, seed);
    let broken = if played_own == 0 {
        Vec::new()
    } else {
        broken(view, &start, game, declarer, seed)
    };
    Some(GamePlan {
        first,
        opening: played_own == 0,
        body,
        broken,
    })
}

fn body(
    view: &PlayerView,
    game: GameType,
    declarer: Seat,
    first: Option<Card>,
    seed: u64,
) -> PlanBody {
    let knowledge = Knowledge::from_view(view);
    if game == GameType::Null {
        let danger = null_declarer::danger(view.hand, knowledge.unseen());
        let cards = danger.map_or_else(Vec::new, |suit| {
            let mut cards: Vec<Card> = view.hand.iter().filter(|c| c.suit() == suit).collect();
            cards.sort_by_key(|c| std::cmp::Reverse(c.rank().index()));
            cards
        });
        PlanBody::Null(Box::new(NullOpening { danger, cards }))
    } else if declarer == view.seat {
        PlanBody::Declarer(Box::new(declaring(view, &knowledge, game, first)))
    } else {
        PlanBody::Defender(Box::new(defending(
            view, &knowledge, game, declarer, first, seed,
        )))
    }
}

/// Cards of `set` in the game's order: Trumpf highest first, then the side
/// suits high to low.
fn ordered(game: GameType, set: CardSet) -> Vec<Card> {
    let mut cards: Vec<Card> = game
        .trump_order()
        .into_iter()
        .filter(|c| set.contains(*c))
        .collect();
    for suit in Suit::ALL {
        let mut side: Vec<Card> = set
            .iter()
            .filter(|c| !game.is_trump(*c) && c.suit() == suit)
            .collect();
        side.sort_by(|a, b| {
            if game.beats(*a, *b, *a) {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        });
        cards.extend(side);
    }
    cards
}

/// No unseen card of its class beats `card`. Unlike
/// [`Knowledge::is_master`] the own discard is not counted as outstanding.
fn stands(k: &Knowledge, game: GameType, card: Card) -> bool {
    (game.cards_of(game.follow(card)) & k.unseen())
        .iter()
        .all(|other| !game.beats(other, card, card))
}

/// The side cards of `own` that the `unseen` cards can take: each higher card
/// takes at most one, the lowest it beats. This is the largest number of own
/// cards of a suit that can be beaten; the others become high.
fn losing(game: GameType, own: CardSet, unseen: CardSet) -> CardSet {
    let mut losers = CardSet::EMPTY;
    for suit in Suit::ALL {
        // Highest first, so reversed: lowest first.
        let mut low = ordered(game, side(game, own, suit))
            .into_iter()
            .rev()
            .peekable();
        for higher in ordered(game, side(game, unseen, suit)).into_iter().rev() {
            if let Some(&card) = low.peek()
                && game.beats(higher, card, card)
            {
                losers.insert(card);
                low.next();
            }
        }
    }
    losers
}

/// Own cards of the follow class of `suit`.
fn side(game: GameType, hand: CardSet, suit: Suit) -> CardSet {
    hand & game.cards_of(Follow::Farbe(suit))
}

fn declaring(view: &PlayerView, k: &Knowledge, game: GameType, first: Option<Card>) -> Declaring {
    let hand = view.hand;
    let out = game.trumps() & k.unseen();
    let own_trumpf = hand & game.trumps();
    let skat_unknown = view.own_skat.is_none();
    let high: CardSet = hand.iter().filter(|&c| stands(k, game, c)).collect();
    let sure = high & game.trumps();
    let standing = high - game.trumps();
    let short_sides: Vec<Suit> = Suit::ALL
        .into_iter()
        .filter(|&s| {
            !game.cards_of(Follow::Farbe(s)).is_empty()
                // A suit still out that the hand is soon free of.
                && side(game, hand, s).len() <= 1
                && !(game.cards_of(Follow::Farbe(s)) & k.unseen()).is_empty()
        })
        .collect();
    let trumpf = if out.is_empty() {
        TrumpfPlan::NoneOut
    } else if first.is_some_and(|c| game.is_trump(c)) {
        TrumpfPlan::Draw
    } else if let Some(&suit) = short_sides.first().filter(|_| {
        game != GameType::Grand && !own_trumpf.is_empty() && own_trumpf.len() <= out.len()
    }) {
        TrumpfPlan::Ruff(suit)
    } else if own_trumpf.len() < out.len().div_ceil(2) {
        TrumpfPlan::TooFew
    } else {
        TrumpfPlan::Draw
    };
    let not_high = hand - game.trumps() - standing;
    let held_tens: CardSet = not_high
        .iter()
        .filter(|c| c.rank() == Rank::Zehn && Some(*c) != first)
        .collect();
    // A Zehn is never a loser: it is held back until the Ace has gone.
    let tens: CardSet = hand.iter().filter(|c| c.rank() == Rank::Zehn).collect();
    let losers = losing(game, hand - game.trumps() - tens, k.unseen());
    let ruff_after = (game != GameType::Grand && own_trumpf.len() >= 2)
        .then(|| {
            Suit::ALL.into_iter().find(|&s| {
                !side(game, losers, s).is_empty()
                    && side(game, hand, s).len() <= 2
                    && side(game, standing, s).len() < side(game, hand, s).len()
            })
        })
        .flatten();
    let throw_on = (!losers.is_empty() && !out.is_empty())
        .then(|| {
            Suit::ALL.into_iter().find(|&s| {
                side(game, hand, s).is_empty()
                    && !(game.cards_of(Follow::Farbe(s)) & k.unseen()).is_empty()
            })
        })
        .flatten();
    let won = k.party_augen().map_or(0, |p| p.0);
    let own = won + view.own_skat.map_or(0, CardSet::augen);
    Declaring {
        trumpf_out: ordered(game, out),
        skat_unknown,
        trumpf,
        sure: ordered(game, sure),
        standing: ordered(game, standing),
        losers: ordered(game, losers),
        held_tens: ordered(game, held_tens),
        ruff_after,
        throw_on,
        own,
        need: DECLARER_GOAL.saturating_sub(own),
        high_augen: (sure | standing).augen(),
    }
}

fn defending(
    view: &PlayerView,
    k: &Knowledge,
    game: GameType,
    declarer: Seat,
    first: Option<Card>,
    seed: u64,
) -> Defending {
    let leading = view.current_trick.is_empty();
    let through = Seat::from_index(view.seat.index() + 1) == declarer;
    let position = if through {
        Approach::Through
    } else {
        Approach::ToPartner
    };
    let advised_lead = first.filter(|_| leading);
    let opening = match advised_lead {
        Some(card) => Some(match game.follow(card) {
            Follow::Trumpf => Opening {
                suit: None,
                approach: Approach::Trumpf,
                now: true,
            },
            Follow::Farbe(suit) => Opening {
                suit: Some(suit),
                approach: if stands(k, game, card) {
                    Approach::Cash
                } else {
                    position
                },
                now: true,
            },
        }),
        None => {
            // For the next turn to lead: short through the declarer, long to
            // the partner; the card played now does not count.
            let rest = first.map_or(view.hand, |c| view.hand - CardSet::from_iter([c]));
            let suits = Suit::ALL
                .into_iter()
                .filter(|&s| !side(game, rest, s).is_empty());
            let suit = if through {
                suits.min_by_key(|&s| side(game, rest, s).len())
            } else {
                suits.max_by_key(|&s| side(game, rest, s).len())
            };
            suit.map(|suit| Opening {
                suit: Some(suit),
                approach: position,
                now: false,
            })
        }
    };
    let won: u8 = k
        .augen_won
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != declarer.index())
        .map(|(_, a)| *a)
        .sum();
    let high: CardSet = view.hand.iter().filter(|&c| stands(k, game, c)).collect();
    Defending {
        opening,
        short: short_suit(view, k, game, declarer, seed),
        own: won,
        need: DEFENDER_GOAL.saturating_sub(won),
        high: ordered(game, high),
    }
}

/// The side suit the declarer is most probably short in, if the evidence
/// reaches the card reading's lowest likelihood. A proven void wins.
fn short_suit(
    view: &PlayerView,
    k: &Knowledge,
    game: GameType,
    declarer: Seat,
    seed: u64,
) -> Option<ShortSuit> {
    // Only suits the seat could lead matter.
    let suits: Vec<Suit> = Suit::ALL
        .into_iter()
        .filter(|&s| !game.cards_of(Follow::Farbe(s)).is_empty())
        .collect();
    let held = |s: Suit| side(game, view.hand, s).len();
    if let Some(&suit) = suits
        .iter()
        .filter(|&&s| (game.cards_of(Follow::Farbe(s)) - k.voids[declarer.index()]).is_empty())
        .max_by_key(|&&s| held(s))
    {
        return Some(ShortSuit {
            suit,
            void: true,
            likelihood: Likelihood::Certain,
        });
    }
    let hidden = HiddenCards::from_view(view).ok()?;
    let (worlds, enumerated) = own_worlds_for(
        view,
        &hidden,
        LIKELIHOOD_SAMPLES,
        seed ^ PLAN_STREAM,
        HiddenModel::default(),
    );
    let evidence = Evidence::new(view);
    let weights: Vec<f64> = worlds.iter().map(|w| evidence.weight(w)).collect();
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        return None;
    }
    // A revealed Ouvert hand is not sampled.
    let revealed = view.declarer_cards.unwrap_or_default();
    let mut best: Option<(Suit, f64)> = None;
    for &suit in &suits {
        let class = game.cards_of(Follow::Farbe(suit));
        let chance: f64 = worlds
            .iter()
            .zip(&weights)
            .filter(|(w, _)| ((w.hands[declarer.index()] | revealed) & class).len() <= SHORT)
            .map(|(_, &w)| w)
            .sum::<f64>()
            / total;
        let better = best.is_none_or(|(s, c)| {
            chance > c + 1e-9 || ((chance - c).abs() <= 1e-9 && held(suit) > held(s))
        });
        if better {
            best = Some((suit, chance));
        }
    }
    let (suit, chance) = best?;
    let proven = !revealed.is_empty() || (enumerated && chance >= 1.0 - 1e-12);
    Likelihood::of(chance, proven).map(|likelihood| ShortSuit {
        suit,
        void: false,
        likelihood,
    })
}

/// The view at the seat's first own card, rebuilt from what it sees now.
fn start_view(view: &PlayerView) -> PlayerView {
    let mut start = view.clone();
    let Some(first) = view.tricks.first() else {
        return start;
    };
    let offset = |seat: Seat| (seat.index() + 3 - first.leader.index()) % 3;
    let mine = offset(view.seat);
    let own: CardSet = view
        .tricks
        .iter()
        .map(|t| t.cards[(view.seat.index() + 3 - t.leader.index()) % 3])
        .chain(view.current_trick.cards[offset_in(&view.current_trick, view.seat)])
        .collect();
    let mut trick = Trick {
        // Nothing is on the table before the leader's first card.
        leader: (mine > 0).then_some(first.leader),
        cards: [None; 3],
    };
    for i in 0..mine {
        trick.cards[i] = Some(first.cards[i]);
    }
    if let Some(open) = view.declarer_cards
        && let Some(declarer) = view.declarer
    {
        let mut cards = open;
        cards |= view
            .tricks
            .iter()
            .map(|t| t.cards[(declarer.index() + 3 - t.leader.index()) % 3])
            .chain(view.current_trick.cards[offset_in(&view.current_trick, declarer)])
            .collect::<CardSet>();
        for i in 0..mine {
            if Seat::from_index(first.leader.index() + i) == declarer {
                cards.remove(first.cards[i]);
            }
        }
        start.declarer_cards = Some(cards);
    }
    start.hand = view.hand | own;
    start.tricks = Vec::new();
    start.current_trick = trick;
    for seat in Seat::ALL {
        start.hand_sizes[seat.index()] = 10 - u8::from(offset(seat) < mine);
    }
    start
}

/// The index of `seat`'s card in the trick.
fn offset_in(trick: &Trick, seat: Seat) -> usize {
    trick
        .leader
        .map_or(0, |l| (seat.index() + 3 - l.index()) % 3)
}

/// What no longer holds from the position `start`.
fn broken(
    view: &PlayerView,
    start: &PlayerView,
    game: GameType,
    declarer: Seat,
    seed: u64,
) -> Vec<Broken> {
    let k = Knowledge::from_view(view);
    let mut out = Vec::new();
    if game == GameType::Null {
        let before = Knowledge::from_view(start);
        let of = |suit: Suit| view.hand.iter().filter(|c| c.suit() == suit).collect();
        if let Some(suit) = null_declarer::danger(start.hand, before.unseen())
            && null_declarer::danger(of(suit), k.unseen()).is_none()
        {
            out.push(Broken::DangerGone { suit });
        }
        return out;
    }
    let declaring = view.seat == declarer;
    let skat = view.own_skat.map_or(0, CardSet::augen);
    let theirs_total: u8 = k
        .augen_won
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != declarer.index())
        .map(|(_, a)| *a)
        .sum();
    let decl_total = k.augen_won[declarer.index()] + if declaring { skat } else { 0 };
    let (own, theirs, goal, their_goal) = if declaring {
        (decl_total, theirs_total, DECLARER_GOAL, DEFENDER_GOAL)
    } else {
        (theirs_total, decl_total, DEFENDER_GOAL, DECLARER_GOAL)
    };
    if own >= goal {
        out.push(Broken::Reached { own });
        return out;
    }
    if theirs >= their_goal {
        out.push(Broken::Lost { theirs });
        return out;
    }
    let played_by = |seat: Seat| -> Vec<Card> {
        view.tricks
            .iter()
            .map(|t| t.cards[(seat.index() + 3 - t.leader.index()) % 3])
            .chain(view.current_trick.cards[offset_in(&view.current_trick, seat)])
            .collect()
    };
    if declaring {
        let trumpf_out = game.trumps() & k.unseen();
        if view.own_skat.is_some() && trumpf_out.len() >= BAD_SPLIT {
            let mut others = Seat::ALL.into_iter().filter(|&s| s != declarer);
            if let (Some(a), Some(b)) = (others.next(), others.next()) {
                let void = |s: Seat| (game.trumps() - k.voids[s.index()]).is_empty();
                let holder = match (void(a), void(b)) {
                    (true, false) => Some(b),
                    (false, true) => Some(a),
                    _ => None,
                };
                if let Some(holder) = holder {
                    out.push(Broken::TrumpfSplit {
                        holder,
                        count: trumpf_out.len() as u8,
                    });
                }
            }
        }
        let before = Knowledge::from_view(start);
        for trick in &view.tricks {
            let card = trick.cards[(declarer.index() + 3 - trick.leader.index()) % 3];
            let winner = trick.cards[(trick.winner.index() + 3 - trick.leader.index()) % 3];
            if trick.winner != declarer
                && !game.is_trump(card)
                && game.is_trump(winner)
                && start.hand.contains(card)
                && stands(&before, game, card)
            {
                out.push(Broken::Trumped { card });
            }
        }
    } else if let Some(short) =
        short_suit(start, &Knowledge::from_view(start), game, declarer, seed)
    {
        let class = game.cards_of(Follow::Farbe(short.suit));
        let cards: Vec<Card> = played_by(declarer)
            .into_iter()
            .filter(|c| class.contains(*c))
            .collect();
        if cards.len() > SHORT {
            out.push(Broken::NotShort {
                suit: short.suit,
                cards,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use skat_core::{Action, Announcement, CompletedTrick, Game, RuleConfig};

    use super::*;

    /// A declared game of the deal `seed`: Vorhand bids 18, takes the Skat or
    /// plays Hand, discards and announces `game`.
    fn declared(seed: u64, game: GameType, hand: bool) -> Game {
        let mut g = Game::new(seed, RuleConfig::default());
        while g.phase() != Phase::Spiel {
            let legal = g.legal_actions();
            let has = |a: Action| legal.contains(&a).then_some(a);
            let action = match g.phase() {
                Phase::Reizen => {
                    let vorhand = g.current_seat() == Some(Seat::Vorhand);
                    let take = if vorhand {
                        Action::Hold
                    } else {
                        Action::Bid(18)
                    };
                    let bid =
                        has(Action::Bid(18)).filter(|_| g.current_seat() == Some(Seat::Mittelhand));
                    bid.or_else(|| has(take).filter(|_| vorhand))
                        .unwrap_or(Action::Pass)
                }
                Phase::SkatAufnahme if hand => Action::Hand,
                Phase::SkatAufnahme => Action::TakeSkat,
                Phase::Ansage => Action::Announce(Announcement::plain(game)),
                _ => legal[0],
            };
            g.apply(action).expect("legal");
        }
        g
    }

    #[test]
    fn a_long_suit_loses_only_as_many_cards_as_higher_ones_are_out() {
        let game = GameType::Grand;
        let cards = |ranks: &[Rank]| -> CardSet {
            ranks.iter().map(|&r| Card::new(Suit::Herz, r)).collect()
        };
        use Rank::*;
        // (own, unseen, losers)
        let cases: [(&[Rank], &[Rank], &[Rank]); 6] = [
            // Ass, Dame, 9, 8, 7: only Zehn and König are higher than any.
            (
                &[Ass, Dame, Neun, Acht, Sieben],
                &[Zehn, Koenig],
                &[Acht, Sieben],
            ),
            // Seven of the suit but the Ass: one loser.
            (&[Koenig, Dame, Neun, Acht, Sieben], &[Ass], &[Sieben]),
            (&[Ass, Koenig, Dame], &[Zehn, Neun, Acht, Sieben], &[Dame]),
            // A lower unseen card takes nothing.
            (&[Dame, Neun], &[Acht, Sieben], &[]),
            // The Ass is spent on the lowest card, the König on the next.
            (&[Dame, Acht], &[Ass, Koenig, Sieben], &[Dame, Acht]),
            (&[Neun, Acht, Sieben], &[], &[]),
        ];
        for (own, unseen, losers) in cases {
            assert_eq!(
                losing(game, cards(own), cards(unseen)),
                cards(losers),
                "{own:?} against {unseen:?}"
            );
        }
    }

    #[test]
    fn the_start_position_is_rebuilt_from_any_later_view() {
        let games = [GameType::Grand, GameType::Farbe(Suit::Herz)];
        let mut checked = 0;
        for seed in 0..40 {
            let mut g = declared(seed, games[seed as usize % 2], seed % 3 == 0);
            let mut first: [Option<PlayerView>; 3] = [None, None, None];
            while g.phase() == Phase::Spiel {
                let seat = g.current_seat().unwrap();
                let view = g.view(seat);
                match &first[seat.index()] {
                    None => first[seat.index()] = Some(view),
                    Some(at_first) => {
                        let start = start_view(&view);
                        assert_eq!(start.hand, at_first.hand, "seed {seed}");
                        assert_eq!(start.tricks, at_first.tricks);
                        assert_eq!(start.current_trick, at_first.current_trick);
                        assert_eq!(start.hand_sizes, at_first.hand_sizes);
                        checked += 1;
                    }
                }
                let legal = g.legal_actions();
                let action = legal[seed as usize % legal.len()];
                g.apply(action).expect("legal");
            }
        }
        assert!(checked > 500, "{checked}");
    }

    /// The declarer's view after a first trick in which one defender showed
    /// no Trumpf, once per seed.
    #[test]
    fn a_one_sided_trumpf_split_breaks_the_plan() {
        let game = GameType::Farbe(Suit::Herz);
        let mut found = 0;
        for seed in 0..400 {
            let mut g = declared(seed, game, false);
            let declarer = g.view(Seat::Vorhand).declarer.unwrap();
            let mut said = false;
            while g.phase() == Phase::Spiel && !said {
                let seat = g.current_seat().unwrap();
                let view = g.view(seat);
                if seat == declarer {
                    let plan = plan(&view, None, seed).expect("a plan");
                    let split = plan.broken.iter().find_map(|b| match b {
                        Broken::TrumpfSplit { holder, count } => Some((*holder, *count)),
                        _ => None,
                    });
                    if let Some((holder, count)) = split {
                        let real = g.omniscient_view().hands[holder.index()] & game.trumps();
                        assert_eq!(real.len(), usize::from(count), "seed {seed}");
                        assert!(usize::from(count) >= BAD_SPLIT);
                        found += 1;
                        said = true;
                    }
                }
                let legal = g.legal_actions();
                // Trumpf are led whenever possible.
                let action = legal
                    .iter()
                    .copied()
                    .find(|a| matches!(a, Action::Play(c) if game.is_trump(*c)))
                    .unwrap_or(legal[0]);
                g.apply(action).expect("legal");
            }
        }
        assert!(found >= 10, "{found}");
    }

    #[test]
    fn a_revealed_first_card_is_returned_to_the_ouvert_hand() {
        let mut g = declared(1, GameType::Grand, true);
        let mut view = g.view(g.current_seat().unwrap());
        while view.tricks.is_empty() {
            let legal = g.legal_actions();
            g.apply(legal[0]).expect("legal");
            if let Some(seat) = g.current_seat() {
                view = g.view(seat);
            }
        }
        let trick: &CompletedTrick = &view.tricks[0];
        let declarer = view.declarer.unwrap();
        let played = trick.cards[(declarer.index() + 3 - trick.leader.index()) % 3];
        view.declarer_cards = Some(g.omniscient_view().hands[declarer.index()]);
        let start = start_view(&view);
        let before = (view.seat.index() + 3 - trick.leader.index()) % 3;
        let decl_before = (declarer.index() + 3 - trick.leader.index()) % 3 < before;
        assert_eq!(start.declarer_cards.unwrap().contains(played), !decl_before);
    }
}
