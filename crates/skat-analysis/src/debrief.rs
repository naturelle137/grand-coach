// SPDX-License-Identifier: EUPL-1.2

//! Paired card-play continuations for the post-game review.
//!
//! A continuation is hypothetical: no card in it may be reported as a
//! known opposing card. Compare the two lines in the same sampled world.

use skat_core::{
    Action, Card, CardSet, CompletedTrick, GameType, Phase, PlayerView, Rank, Seat, Suit,
};

use crate::analysis::own_worlds_for;
use crate::declarer::HiddenModel;
use crate::double_dummy::{Position, Solver};
use crate::sampling::{Diagnostic, HiddenCards};
use crate::{Budget, Cancel, Interrupted, Meter};

/// A tactical pattern observed in paired hypothetical lines. The only
/// cards carried here belong to the deciding player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Reason {
    /// Staying under an already visible card avoids taking this trick.
    NullStayUnder {
        /// A higher card already on the table.
        higher: Card,
    },
    /// A lower own card is retained as a guard for a higher one.
    NullKeepGuard {
        /// The lower card retained.
        guard: Card,
        /// The higher own card protected by it.
        high: Card,
    },
    /// A higher own card is played while a lower own card remains.
    NullShedHigh {
        /// The lower card retained.
        low: Card,
    },
    /// The partner wins the current trick instead of the declarer.
    NullPartner,
    /// A lead attacks a suit whose remaining length is bounded by the view.
    NullLeadShort {
        /// Maximum possible cards in that suit in the declarer's hand.
        count: u8,
    },
    /// A defender's lead goes through the declarer (second to play) to the
    /// partner behind him ("langer Weg"). Both cards are of the permitted
    /// view: the lead and the highest card of its suit still unseen.
    LeadThrough {
        /// The recommended lead.
        card: Card,
        /// Highest card of that suit neither in the own hand nor played.
        top: Card,
    },
    /// A defender's lead gives the partner the trick directly behind him
    /// ("kurzer Weg"): the declarer plays last.
    ShortWay {
        /// The recommended lead.
        card: Card,
        /// Highest card of that suit neither in the own hand nor played.
        top: Card,
    },
    /// The chosen defender lead goes into the declarer's fork: Ass and Zehn
    /// of the suit are unseen and the declarer plays directly behind.
    LeadInto {
        /// The lead that was played.
        card: Card,
        /// The unseen Ass of its suit.
        ass: Card,
        /// The unseen Zehn of its suit.
        ten: Card,
    },
    /// A Trumpf play gains the divergent trick.
    DrawTrump,
    /// Keeping a Trumpf instead gains the divergent trick.
    SaveTrump,
    /// A higher own card adds points to a partner's trick.
    FeedPartner,
    /// Retaining an own lower side card lets it draw the ace before the ten.
    GuardTen {
        /// The deciding player's ten.
        ten: Card,
    },
    /// A Trumpf cuts the current side-suit trick.
    Cut,
    /// An own side ace is retained and wins a later trick.
    SaveAce {
        /// The deciding player's ace.
        ace: Card,
    },
    /// The alternative wins the current trick for the deciding player,
    /// the played card lets an opponent take it (#791).
    TakeTrick {
        /// The better card.
        card: Card,
    },
    /// The alternative gives the partner the current trick instead of the
    /// declarer (#791).
    PartnerTrick {
        /// The better card.
        card: Card,
    },
    /// An opponent takes the trick either way; the alternative gives him
    /// fewer Augen (#791).
    SpareAugen {
        /// The better card.
        card: Card,
    },
    /// The played card is still needed: with the alternative it wins a later
    /// trick for the deciding side (#791).
    KeepCard {
        /// The card that was played too early.
        card: Card,
    },
    /// The alternative gives the deciding side a better result in the
    /// current trick (#791). General fallback for the trick patterns.
    BetterTrick {
        /// The better card.
        card: Card,
    },
    /// The alternative pays off only in a later trick (#791). General
    /// fallback.
    LaterTrick {
        /// The better card.
        card: Card,
    },
    /// Null declarer: the alternative avoids a later forced trick (#791).
    NullAvoidTrick {
        /// The better card.
        card: Card,
    },
    /// Null defender: the alternative forces the declarer to take a trick (#791).
    NullForceTrick {
        /// The better card.
        card: Card,
    },
    /// An own card that the opponents take after the played card stays with
    /// the deciding side after the alternative (#895).
    OwnCardKept {
        /// The better card.
        card: Card,
        /// The own card whose fate changes; it may be either of the two.
        own: Card,
        /// `own` takes the trick itself; otherwise the partner does.
        wins: bool,
        /// How the opponents take it after the played card.
        taker: Taker,
    },
    /// A later side-suit trick that an own Trumpf takes after the
    /// alternative but not after the played card (#895).
    LaterRuff {
        /// The better card.
        card: Card,
        /// The own Trumpf.
        trumpf: Card,
        /// The side suit it takes.
        suit: Suit,
    },
    /// The alternative leaves this trick to the opponents with more Augen for
    /// the deciding side later, or wins more in it (#895).
    ThisTrick {
        /// The better card.
        card: Card,
        /// Own side holds the trick after the alternative.
        ours: bool,
        /// The played card would have left this trick to the other side.
        turns: bool,
    },
    /// Null declarer: after the played card an own card takes a trick (#895).
    NullCaught {
        /// The better card.
        card: Card,
        /// The own card that has to take the trick.
        own: Card,
    },
    /// Null defender: after the alternative an own card is in the trick the
    /// declarer has to take (#895).
    NullCatches {
        /// The better card.
        card: Card,
        /// The own card in that trick.
        own: Card,
    },
    /// The alternative reaches a point threshold in this model line.
    CountPoints {
        /// Scoring threshold.
        target: u8,
        /// Points missing before the divergent trick.
        needed: u8,
    },
}

impl Reason {
    /// A fact about the fate of an own card or of this trick, offered when no
    /// tactical pattern explains the gap (#895).
    pub const fn is_fact(&self) -> bool {
        matches!(
            self,
            Reason::OwnCardKept { .. }
                | Reason::LaterRuff { .. }
                | Reason::ThisTrick { .. }
                | Reason::NullCaught { .. }
                | Reason::NullCatches { .. }
        )
    }

    /// A broad fallback that is offered only when no specific pattern
    /// explains the gap (#791).
    pub const fn is_general(&self) -> bool {
        matches!(
            self,
            Reason::BetterTrick { .. }
                | Reason::LaterTrick { .. }
                | Reason::NullAvoidTrick { .. }
                | Reason::NullForceTrick { .. }
        )
    }

    /// Stable id of the detector that found this pattern; stored with a
    /// post-game moment in the learning history (#735).
    pub const fn detector_id(&self) -> &'static str {
        match self {
            Reason::NullStayUnder { .. } => "null-stay-under",
            Reason::NullKeepGuard { .. } => "null-keep-guard",
            Reason::NullShedHigh { .. } => "null-shed-high",
            Reason::NullPartner => "null-partner",
            Reason::NullLeadShort { .. } => "null-lead-short",
            Reason::DrawTrump => "draw-trump",
            Reason::SaveTrump => "save-trump",
            Reason::FeedPartner => "feed-partner",
            Reason::GuardTen { .. } => "guard-ten",
            Reason::Cut => "cut",
            Reason::SaveAce { .. } => "save-ace",
            Reason::CountPoints { .. } => "count-points",
            Reason::TakeTrick { .. } => "take-trick",
            Reason::PartnerTrick { .. } => "partner-trick",
            Reason::SpareAugen { .. } => "spare-augen",
            Reason::KeepCard { .. } => "keep-card",
            Reason::BetterTrick { .. } => "better-trick",
            Reason::LaterTrick { .. } => "later-trick",
            Reason::NullAvoidTrick { .. } => "null-avoid-trick",
            Reason::NullForceTrick { .. } => "null-force-trick",
            // Facts are display only; where one is ever stored it counts as
            // the general pattern it replaces on screen.
            Reason::OwnCardKept { .. } => "later-trick",
            Reason::LaterRuff { .. } => "later-trick",
            Reason::ThisTrick { .. } => "better-trick",
            Reason::NullCaught { .. } => "null-avoid-trick",
            Reason::NullCatches { .. } => "null-force-trick",
            Reason::LeadThrough { .. } => "lead-through",
            Reason::ShortWay { .. } => "short-way",
            Reason::LeadInto { .. } => "lead-into",
        }
    }
}

/// What takes an own card away from the deciding side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Taker {
    /// A Trumpf on a side-suit trick.
    Trumpf,
    /// A higher card of the suit led.
    Higher,
    /// The card is thrown onto a trick it cannot win.
    Discarded,
}

/// Inputs to the tactical pattern detector. The continuations are sampled
/// worlds, not observations; use their frequency and uncertainty before
/// presenting any reason. `own` and both alternatives come from the frozen
/// permitted view, never from a simulated opponent hand.
pub struct PatternInput<'a> {
    /// Announced game.
    pub game: GameType,
    /// Seat deciding the card.
    pub seat: Seat,
    /// Declarer's seat.
    pub declarer: Seat,
    /// Own cards at the decision.
    pub own: CardSet,
    /// Card actually played.
    pub chosen: Card,
    /// Alternative card.
    pub alternative: Card,
    /// Led card already visible at the decision, if any.
    pub led: Option<Card>,
    /// Cards the declarer can still hold, bounded by the permitted view.
    pub declarer_possible: Option<CardSet>,
    /// Points already won by the deciding side, including only a known Skat.
    pub known_points: u8,
    /// Hypothetical continuations after the two cards.
    pub chosen_line: &'a [CompletedTrick],
    /// Alternative hypothetical continuation.
    pub alternative_line: &'a [CompletedTrick],
}

/// The first differing trick when the alternative gains for the deciding side.
fn improving_trick<'a>(
    p: &'a PatternInput<'_>,
) -> Option<(usize, &'a CompletedTrick, &'a CompletedTrick)> {
    let ours = |winner: Seat| (winner == p.declarer) == (p.seat == p.declarer);
    let gain = |t: &CompletedTrick| {
        if ours(t.winner) {
            i16::from(t.augen())
        } else {
            0
        }
    };
    let (index, chosen, alternative) = p
        .chosen_line
        .iter()
        .zip(p.alternative_line)
        .enumerate()
        .find(|(_, (a, b))| a.winner != b.winner || a.augen() != b.augen())
        .map(|(i, (a, b))| (i, a, b))?;
    (gain(alternative) > gain(chosen)
        && p.alternative_line.iter().map(&gain).sum::<i16>()
            > p.chosen_line.iter().map(&gain).sum::<i16>())
    .then_some((index, chosen, alternative))
}

/// Highest of `unseen` in the follow class of `card`, by the game's order.
pub(crate) fn top_unseen(game: GameType, card: Card, unseen: CardSet) -> Option<Card> {
    let class = game.follow(card);
    let led = card;
    unseen
        .into_iter()
        .filter(|&c| game.follow(c) == class)
        .fold(None, |best: Option<Card>, c| match best {
            Some(b) if !game.beats(c, b, led) => Some(b),
            _ => Some(c),
        })
}

/// Seat-position patterns of a defender's lead (#759): through the declarer,
/// the short way to the partner, into the declarer's fork. `unseen` holds the
/// cards neither in the own hand nor played; only those and the own cards are
/// ever named. The reason fires only if the paired lines diverge in the first
/// trick and the alternative gains for the defenders.
pub fn detect_lead_position(p: &PatternInput<'_>, unseen: CardSet) -> Option<Reason> {
    if p.chosen == p.alternative
        || !p.own.contains(p.chosen)
        || !p.own.contains(p.alternative)
        || p.game == GameType::Null
        || p.seat == p.declarer
        || p.led.is_some()
    {
        return None;
    }
    let (index, chosen, alternative) = improving_trick(p)?;
    if index != 0 {
        return None;
    }
    let partner = Seat::ALL
        .into_iter()
        .find(|&s| s != p.seat && s != p.declarer)?;
    let declarer_second = Seat::from_index(p.seat.index() + 1) == p.declarer;
    if !p.game.is_trump(p.chosen)
        && declarer_second
        && chosen.winner == p.declarer
        && alternative.winner != p.declarer
    {
        let suit = p.game.follow(p.chosen);
        let ass = Card::new(p.chosen.suit(), Rank::Ass);
        let ten = Card::new(p.chosen.suit(), Rank::Zehn);
        let side = |c: Card| !p.game.is_trump(c) && p.game.follow(c) == suit;
        if side(ass)
            && side(ten)
            && unseen.contains(ass)
            && unseen.contains(ten)
            && chosen
                .cards
                .iter()
                .enumerate()
                .any(|(i, &c)| chosen.seat_of(i) == p.declarer && (c == ass || c == ten))
        {
            return Some(Reason::LeadInto {
                card: p.chosen,
                ass,
                ten,
            });
        }
    }
    if p.game.is_trump(p.alternative) || alternative.winner != partner || chosen.winner == partner {
        return None;
    }
    let top = top_unseen(p.game, p.alternative, unseen)?;
    Some(if declarer_second {
        Reason::LeadThrough {
            card: p.alternative,
            top,
        }
    } else {
        Reason::ShortWay {
            card: p.alternative,
            top,
        }
    })
}

/// Returns a checkable pattern when the alternative gains the first differing
/// trick. A single witness does not prove a strategy or hidden ownership.
pub fn detect_pattern(p: &PatternInput<'_>) -> Option<Reason> {
    if p.chosen == p.alternative || !p.own.contains(p.chosen) || !p.own.contains(p.alternative) {
        return None;
    }
    if p.game == GameType::Null {
        return detect_null(p);
    }
    let ours = |winner: Seat| (winner == p.declarer) == (p.seat == p.declarer);
    let (index, chosen, alternative) = p
        .chosen_line
        .iter()
        .zip(p.alternative_line)
        .enumerate()
        .find(|(_, (a, b))| a.winner != b.winner || a.augen() != b.augen())
        .map(|(i, (a, b))| (i, a, b))?;
    let gain = |t: &CompletedTrick| {
        if ours(t.winner) {
            i16::from(t.augen())
        } else {
            0
        }
    };
    if p.alternative_line.iter().map(&gain).sum::<i16>()
        <= p.chosen_line.iter().map(&gain).sum::<i16>()
    {
        return None;
    }
    if gain(alternative) > gain(chosen)
        && let Some(reason) = detect_trick_pattern(p, index, chosen, alternative)
    {
        return Some(reason);
    }
    detect_generic(p, index, chosen, alternative)
}

/// The specific tactical patterns, valid when the alternative gains in the
/// first differing trick.
fn detect_trick_pattern(
    p: &PatternInput<'_>,
    index: usize,
    chosen: &CompletedTrick,
    alternative: &CompletedTrick,
) -> Option<Reason> {
    let ours = |winner: Seat| (winner == p.declarer) == (p.seat == p.declarer);
    let gain = |t: &CompletedTrick| {
        if ours(t.winner) {
            i16::from(t.augen())
        } else {
            0
        }
    };
    let chosen_trump = p.game.is_trump(p.chosen);
    let alt_trump = p.game.is_trump(p.alternative);
    if index == 0
        && p.led.is_some_and(|led| !p.game.is_trump(led))
        && alt_trump
        && !chosen_trump
        && alternative.winner == p.seat
    {
        return Some(Reason::Cut);
    }
    if index == 0
        && p.seat != p.declarer
        && alternative.winner != p.seat
        && alternative.winner != p.declarer
        && chosen.winner == alternative.winner
        && p.alternative.augen() > p.chosen.augen()
    {
        return Some(Reason::FeedPartner);
    }
    if p.chosen.rank() == Rank::Ass
        && !chosen_trump
        && !alt_trump
        && p.alternative_line.iter().skip(1).any(|t| {
            t.winner == p.seat
                && t.cards
                    .iter()
                    .enumerate()
                    .any(|(i, &c)| c == p.chosen && t.seat_of(i) == p.seat)
        })
    {
        return Some(Reason::SaveAce { ace: p.chosen });
    }
    if !chosen_trump && p.chosen.rank() != Rank::Zehn {
        let ten = Card::new(p.chosen.suit(), Rank::Zehn);
        if p.own.contains(ten)
            && p.game.follow(p.alternative) != p.game.follow(p.chosen)
            && p.game.beats(ten, p.chosen, ten)
            && p.alternative_line.iter().enumerate().any(|(i, t)| {
                t.cards
                    .iter()
                    .enumerate()
                    .any(|(j, &c)| c == p.chosen && t.seat_of(j) == p.seat)
                    && t.cards.iter().enumerate().any(|(j, &c)| {
                        t.seat_of(j) != p.seat
                            && c.rank() == Rank::Ass
                            && p.game.follow(c) == p.game.follow(ten)
                    })
                    && p.alternative_line.iter().skip(i + 1).any(|later| {
                        later.winner == p.seat
                            && later
                                .cards
                                .iter()
                                .enumerate()
                                .any(|(j, &c)| c == ten && later.seat_of(j) == p.seat)
                    })
            })
        {
            return Some(Reason::GuardTen { ten });
        }
    }
    if index == 0
        && alt_trump
        && !chosen_trump
        && alternative.winner == p.seat
        && alternative
            .cards
            .iter()
            .enumerate()
            .any(|(i, &c)| alternative.seat_of(i) != p.seat && p.game.is_trump(c))
    {
        return Some(Reason::DrawTrump);
    }
    if index == 0
        && chosen_trump
        && !alt_trump
        && p.alternative_line.iter().skip(1).any(|t| {
            t.winner == p.seat
                && t.cards
                    .iter()
                    .enumerate()
                    .any(|(i, &c)| c == p.chosen && t.seat_of(i) == p.seat)
        })
    {
        return Some(Reason::SaveTrump);
    }
    let prior = p
        .alternative_line
        .iter()
        .take(index)
        .map(|t| gain(t) as u8)
        .sum::<u8>();
    let base = p.known_points.saturating_add(prior);
    let a = base.saturating_add(gain(alternative) as u8);
    let c = base.saturating_add(gain(chosen) as u8);
    // The declarer wins at 61 Augen, the defenders at 60; both reach Schneider at 90.
    let win = if p.seat == p.declarer { 61u8 } else { 60 };
    for target in [win, 90u8] {
        if c < target && a >= target {
            return Some(Reason::CountPoints {
                target,
                needed: target.saturating_sub(base),
            });
        }
    }
    None
}

/// Card-tied reasons for the remaining clear gaps (#791). Each names only
/// the cards of the decision; the trick outcome behind it is the first
/// differing trick of the paired lines.
fn detect_generic(
    p: &PatternInput<'_>,
    index: usize,
    chosen: &CompletedTrick,
    alternative: &CompletedTrick,
) -> Option<Reason> {
    let ours = |winner: Seat| (winner == p.declarer) == (p.seat == p.declarer);
    if index == 0 {
        if !ours(chosen.winner) && ours(alternative.winner) {
            return Some(if alternative.winner == p.seat {
                Reason::TakeTrick {
                    card: p.alternative,
                }
            } else {
                Reason::PartnerTrick {
                    card: p.alternative,
                }
            });
        }
        if !ours(chosen.winner)
            && chosen.winner == alternative.winner
            && alternative.augen() < chosen.augen()
        {
            return Some(Reason::SpareAugen {
                card: p.alternative,
            });
        }
    }
    let played_by_us = |t: &CompletedTrick, card: Card| {
        t.cards
            .iter()
            .enumerate()
            .any(|(i, &c)| c == card && t.seat_of(i) == p.seat)
    };
    p.alternative_line
        .iter()
        .skip(1)
        .any(|t| ours(t.winner) && played_by_us(t, p.chosen))
        .then_some(Reason::KeepCard { card: p.chosen })
}

/// `true` if the paired lines show the alternative better for the deciding
/// side: more Augen won by it (suit, Grand) or the declarer's Null result
/// improved (Null).
pub fn alternative_improves(p: &PatternInput<'_>) -> bool {
    if p.game == GameType::Null {
        let chosen_loses = p.chosen_line.iter().any(|t| t.winner == p.declarer);
        let alternative_loses = p.alternative_line.iter().any(|t| t.winner == p.declarer);
        return if p.seat == p.declarer {
            chosen_loses && !alternative_loses
        } else {
            !chosen_loses && alternative_loses
        };
    }
    let ours = |winner: Seat| (winner == p.declarer) == (p.seat == p.declarer);
    let total = |line: &[CompletedTrick]| -> i16 {
        line.iter()
            .filter(|t| ours(t.winner))
            .map(|t| i16::from(t.augen()))
            .sum()
    };
    total(p.alternative_line) > total(p.chosen_line)
}

fn detect_null(p: &PatternInput<'_>) -> Option<Reason> {
    // Null ends immediately when the declarer wins a trick. A shorter
    // continuation is therefore meaningful; comparing Augen is not.
    let chosen_loses = p.chosen_line.iter().any(|t| t.winner == p.declarer);
    let alternative_loses = p.alternative_line.iter().any(|t| t.winner == p.declarer);
    let improves = if p.seat == p.declarer {
        chosen_loses && !alternative_loses
    } else {
        !chosen_loses && alternative_loses
    };
    if !improves {
        return None;
    }
    if p.seat == p.declarer {
        if let Some(led) = p.led
            && p.chosen_line.first().is_some_and(|t| t.winner == p.seat)
            && p.alternative_line
                .first()
                .is_some_and(|t| t.winner != p.seat)
            && p.chosen.suit() == led.suit()
            && p.alternative.suit() == led.suit()
            && p.game.beats(p.chosen, led, led)
            && p.game.beats(led, p.alternative, led)
        {
            return Some(Reason::NullStayUnder { higher: led });
        }
        if p.chosen.suit() != p.alternative.suit() {
            if let Some(high) =
                p.own.into_iter().find(|&card| {
                    card.suit() == p.chosen.suit()
                        && p.game.beats(card, p.chosen, p.chosen)
                        && p.chosen_line.iter().any(|trick| {
                            trick.winner == p.seat
                                && trick.cards.iter().enumerate().any(|(i, &played)| {
                                    trick.seat_of(i) == p.seat && played == card
                                })
                        })
                        && p.alternative_line.iter().enumerate().any(|(index, trick)| {
                            trick.winner != p.seat
                                && trick.cards.iter().enumerate().any(|(i, &played)| {
                                    trick.seat_of(i) == p.seat && played == card
                                })
                                && p.alternative_line.iter().skip(index + 1).any(|later| {
                                    later.cards.iter().enumerate().any(|(i, &played)| {
                                        later.seat_of(i) == p.seat && played == p.chosen
                                    })
                                })
                        })
                })
            {
                return Some(Reason::NullKeepGuard {
                    guard: p.chosen,
                    high,
                });
            }
        } else if p.game.beats(p.alternative, p.chosen, p.chosen) {
            return Some(Reason::NullShedHigh { low: p.chosen });
        }
    } else if let Some(first) = p.alternative_line.first() {
        if p.led.is_none() {
            if let Some(hand) = p.declarer_possible {
                let count = hand
                    .into_iter()
                    .filter(|c| c.suit() == p.alternative.suit())
                    .count();
                if (1..=2).contains(&count) && p.chosen.suit() != p.alternative.suit() {
                    return Some(Reason::NullLeadShort { count: count as u8 });
                }
            }
        } else {
            let played_before = (p.seat.index() + 3 - first.leader.index()) % 3;
            if played_before > 0 {
                let led = first.cards[0];
                let mut winner = 0;
                for i in 1..played_before {
                    if p.game.beats(first.cards[i], first.cards[winner], led) {
                        winner = i;
                    }
                }
                let partner = first.seat_of(winner);
                if partner != p.seat
                    && partner != p.declarer
                    && first.winner == partner
                    && !p.game.beats(p.alternative, first.cards[winner], led)
                {
                    return Some(Reason::NullPartner);
                }
            }
        }
    }
    None
}

/// The broad fallback of a gap that no specific detector explains (#791).
/// Only the better card is named, never a hidden card.
pub fn detect_general(p: &PatternInput<'_>) -> Option<Reason> {
    if p.chosen == p.alternative
        || !p.own.contains(p.chosen)
        || !p.own.contains(p.alternative)
        || !alternative_improves(p)
    {
        return None;
    }
    if p.game == GameType::Null {
        return Some(if p.seat == p.declarer {
            Reason::NullAvoidTrick {
                card: p.alternative,
            }
        } else {
            Reason::NullForceTrick {
                card: p.alternative,
            }
        });
    }
    let first = p
        .chosen_line
        .iter()
        .zip(p.alternative_line)
        .position(|(a, b)| a.winner != b.winner || a.augen() != b.augen())?;
    Some(if first == 0 {
        Reason::BetterTrick {
            card: p.alternative,
        }
    } else {
        Reason::LaterTrick {
            card: p.alternative,
        }
    })
}

/// The facts about own cards that differ between the two lines (#895). Each
/// is true in this world; only those that hold in most compared worlds are
/// offered. Cards named are the deciding player's own.
pub fn detect_facts(p: &PatternInput<'_>) -> Vec<Reason> {
    if p.chosen == p.alternative
        || !p.own.contains(p.chosen)
        || !p.own.contains(p.alternative)
        || !alternative_improves(p)
    {
        return Vec::new();
    }
    let ours = |winner: Seat| (winner == p.declarer) == (p.seat == p.declarer);
    // The trick in which an own card is played, with its position there.
    let find = |line: &[CompletedTrick], card: Card| {
        line.iter().enumerate().find_map(|(n, t)| {
            (0..3)
                .find(|&i| t.cards[i] == card && t.seat_of(i) == p.seat)
                .map(|i| (n, *t, i))
        })
    };
    let card = p.alternative;
    let mut facts = Vec::new();
    if p.game == GameType::Null {
        if p.seat == p.declarer {
            if let Some(t) = p.chosen_line.iter().find(|t| t.winner == p.seat)
                && let Some(i) = (0..3).find(|&i| t.seat_of(i) == p.seat)
            {
                facts.push(Reason::NullCaught {
                    card,
                    own: t.cards[i],
                });
            }
        } else if let Some(t) = p.alternative_line.iter().find(|t| t.winner == p.declarer)
            && let Some(i) = (0..3).find(|&i| t.seat_of(i) == p.seat)
        {
            facts.push(Reason::NullCatches {
                card,
                own: t.cards[i],
            });
        }
        return facts;
    }
    for own in p.own {
        let (Some((_, was, at)), Some((_, is, _))) =
            (find(p.chosen_line, own), find(p.alternative_line, own))
        else {
            continue;
        };
        if ours(was.winner) || !ours(is.winner) {
            continue;
        }
        let led = was.cards[0];
        let winner = (0..3)
            .find(|&i| was.seat_of(i) == was.winner)
            .map(|i| was.cards[i])
            .expect("the winner played a card");
        let taker = if p.game.is_trump(winner) && !p.game.is_trump(led) {
            Taker::Trumpf
        } else if p.game.follow(winner) == p.game.follow(was.cards[at]) {
            Taker::Higher
        } else {
            Taker::Discarded
        };
        facts.push(Reason::OwnCardKept {
            card,
            own,
            wins: is.winner == p.seat,
            taker,
        });
    }
    for own in p.own {
        if !p.game.is_trump(own) {
            continue;
        }
        let Some((n, is, _)) = find(p.alternative_line, own) else {
            continue;
        };
        let led = is.cards[0];
        if n == 0 || is.winner != p.seat || p.game.is_trump(led) {
            continue;
        }
        let ruffed_too = find(p.chosen_line, own)
            .is_some_and(|(_, t, _)| t.winner == p.seat && !p.game.is_trump(t.cards[0]));
        if !ruffed_too {
            facts.push(Reason::LaterRuff {
                card,
                trumpf: own,
                suit: led.suit(),
            });
        }
    }
    if let (Some(was), Some(is)) = (p.chosen_line.first(), p.alternative_line.first())
        && (was.winner != is.winner || was.augen() != is.augen())
    {
        let better = if ours(is.winner) {
            !ours(was.winner) || is.augen() > was.augen()
        } else {
            !ours(was.winner) && is.augen() < was.augen()
        };
        if better {
            facts.push(Reason::ThisTrick {
                card,
                ours: ours(is.winner),
                turns: !ours(was.winner),
            });
        }
    }
    facts
}

/// A fact is offered when it holds in more than this share of the compared
/// deals in which the alternative is better.
const FACT_SUPPORT: f64 = 0.5;

/// A weighted distribution of the first divergent trick in paired worlds.
/// The bucket index is relative to the decision (zero is its current trick).
#[derive(Clone, Debug, PartialEq)]
pub struct SampledDivergences {
    /// Number of sampled or exhaustively enumerated worlds.
    pub worlds: usize,
    /// Sum of the bidding-evidence weights of all worlds.
    pub total_weight: f64,
    /// Sum of squared evidence weights, used for effective sample size.
    pub squared_weight: f64,
    /// Weight per first divergent trick. Worlds without a divergence are absent.
    pub by_trick: [f64; 10],
    /// Whether all consistent worlds were enumerated.
    pub enumerated: bool,
    /// Sum of the evidence weights of the worlds in which the alternative
    /// is better for the deciding side (#791). A pattern explains these
    /// worlds; the others show no gap to explain.
    pub gain_weight: f64,
    /// Sum of squared evidence weights of those worlds.
    pub gain_squared: f64,
    /// Weighted model support for each observed tactical pattern.
    pub patterns: Vec<(Reason, f64)>,
}

impl SampledDivergences {
    /// Selects a pattern only with at least 75% weighted support among the
    /// worlds where the alternative gains. Sampled (non-exhaustive) results
    /// also need 20 effective worlds and a 95% Wilson lower bound above 50%.
    /// A specific pattern wins over a general one. This is evidence for a
    /// model pattern, not a guarantee or proof of real-world causation.
    pub fn supported_pattern(&self) -> Option<Reason> {
        let (base, effective) = self.compared()?;
        let supported = |general: bool| {
            self.patterns
                .iter()
                .filter(|(reason, _)| reason.is_general() == general && !reason.is_fact())
                .filter_map(|&(reason, weight)| {
                    let p = weight / base;
                    if p < 0.75 || p > 1.0 + 1e-10 {
                        return None;
                    }
                    let p = p.min(1.0);
                    let z = 1.96_f64;
                    let lower = (p + z * z / (2.0 * effective)
                        - z * ((p * (1.0 - p) / effective
                            + z * z / (4.0 * effective * effective))
                            .sqrt()))
                        / (1.0 + z * z / effective);
                    (self.enumerated || lower > 0.5).then_some((reason, weight))
                })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(reason, _)| reason)
        };
        supported(false).or_else(|| supported(true))
    }

    /// The fact about an own card or this trick that holds in most of the
    /// deals where the alternative is better (#895): what the review says
    /// where no specific pattern is supported. A fact about a card goes
    /// before one about the current trick; ties go to the earlier world.
    pub fn supported_fact(&self) -> Option<Reason> {
        let (base, _) = self.compared()?;
        let best = |trick: bool| {
            let mut found: Option<(Reason, f64)> = None;
            for &(reason, weight) in &self.patterns {
                if reason.is_fact()
                    && matches!(reason, Reason::ThisTrick { .. }) == trick
                    && weight / base > FACT_SUPPORT
                    && found.is_none_or(|(_, w)| weight > w)
                {
                    found = Some((reason, weight));
                }
            }
            found.map(|(reason, _)| reason)
        };
        best(false).or_else(|| best(true))
    }

    /// The weight and effective number of the worlds a reason has to explain:
    /// those in which the alternative gains, all of them if it gains in none.
    /// `None` with too few sampled worlds.
    fn compared(&self) -> Option<(f64, f64)> {
        if self.total_weight <= 0.0 || self.squared_weight <= 0.0 {
            return None;
        }
        let effective = self.total_weight.powi(2) / self.squared_weight;
        if !self.enumerated && effective < 20.0 {
            return None;
        }
        // The reason has to explain the worlds in which the alternative
        // gains; worlds without a gap are no counter-evidence.
        Some(if self.gain_weight > 0.0 && self.gain_squared > 0.0 {
            (
                self.gain_weight,
                self.gain_weight.powi(2) / self.gain_squared,
            )
        } else {
            (self.total_weight, effective)
        })
    }
}

/// Why the paired comparison could not be completed.
#[derive(Clone, Debug, PartialEq)]
pub enum SampleError {
    /// The view cannot be used to construct valid worlds.
    InvalidView(Vec<Diagnostic>),
    /// The two cards must be legal at a card-play decision.
    InvalidCards,
    /// A world failed to produce both full continuations. No partial result is returned.
    Trace(TraceError),
}

/// Trace two cards in the same worlds used by a regular seeded analysis.
///
/// This is separate from the live analysis: the card actually played is
/// known only afterwards. It reproduces its sampler and evidence weights.
/// Every world must finish within its own node budget, otherwise the result
/// is unavailable. Neither worlds nor their private cards are returned.
pub fn sampled_divergences(
    view: &PlayerView,
    chosen: Card,
    alternative: Card,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Result<SampledDivergences, SampleError> {
    if view.phase != Phase::Spiel
        || !view.legal_actions.contains(&Action::Play(chosen))
        || !view.legal_actions.contains(&Action::Play(alternative))
    {
        return Err(SampleError::InvalidCards);
    }
    let (Some(contract), Some(declarer)) = (view.contract, view.declarer) else {
        return Err(SampleError::InvalidView(vec![Diagnostic::InvalidHistory]));
    };
    let hidden = HiddenCards::from_view(view).map_err(SampleError::InvalidView)?;
    let (worlds, enumerated) = own_worlds_for(
        view,
        &hidden,
        budget.samples.max(1) as usize,
        seed,
        HiddenModel::default(),
    );
    let won: Vec<_> = view
        .tricks
        .iter()
        .filter(|t| t.winner == declarer)
        .collect();
    let mut result = SampledDivergences {
        worlds: worlds.len(),
        total_weight: 0.0,
        squared_weight: 0.0,
        by_trick: [0.0; 10],
        enumerated,
        gain_weight: 0.0,
        gain_squared: 0.0,
        patterns: Vec::new(),
    };
    let evidence = crate::evidence::Evidence::new(view);
    for world in worlds {
        let weight = evidence.weight(&world);
        let position = Position {
            game: contract.game,
            declarer,
            hands: world.hands,
            skat: world.skat,
            trick: view.current_trick,
            declarer_augen: won.iter().map(|t| t.augen()).sum(),
            declarer_tricks: won.len() as u8,
            tricks_played: view.tricks.len() as u8,
        };
        let mut meter = Meter::new(budget.nodes_per_task, cancel.cloned());
        let chosen_line = trace(&position, chosen, &mut meter).map_err(SampleError::Trace)?;
        let alternative_line =
            trace(&position, alternative, &mut meter).map_err(SampleError::Trace)?;
        let outcomes = |line: &[CompletedTrick]| {
            line.iter()
                .map(|t| TrickOutcome {
                    winner: t.winner,
                    augen: t.augen(),
                })
                .collect::<Vec<_>>()
        };
        let divergence = first_divergence(&outcomes(&chosen_line), &outcomes(&alternative_line));
        let known_points = view
            .tricks
            .iter()
            .filter(|t| (t.winner == declarer) == (view.seat == declarer))
            .map(CompletedTrick::augen)
            .sum::<u8>()
            + if view.seat == declarer {
                view.own_skat.map_or(0, |s| s.augen())
            } else {
                0
            };
        let public_cards: CardSet = view
            .tricks
            .iter()
            .flat_map(|t| t.cards)
            .chain(view.current_trick.cards.iter().flatten().copied())
            .collect();
        let unseen = CardSet::ALL - view.hand - public_cards;
        let declarer_possible = view.declarer_cards.unwrap_or_else(|| {
            CardSet::ALL - view.hand - public_cards - view.own_skat.unwrap_or(CardSet::EMPTY)
        });
        let input = PatternInput {
            game: contract.game,
            seat: view.seat,
            declarer,
            own: view.hand,
            chosen,
            alternative,
            led: view.current_trick.led(),
            declarer_possible: Some(declarer_possible),
            known_points,
            chosen_line: &chosen_line,
            alternative_line: &alternative_line,
        };
        let pattern = detect_lead_position(&input, unseen).or_else(|| detect_pattern(&input));
        let pattern = pattern.filter(|reason| {
            // In a Hand game the declarer does not know the Skat points;
            // an exact "points still needed" statement would be misleading.
            !matches!(reason, Reason::CountPoints { .. })
                || view.seat != declarer
                || view.own_skat.is_some()
        });
        result.total_weight += weight;
        result.squared_weight += weight * weight;
        if alternative_improves(&input) {
            result.gain_weight += weight;
            result.gain_squared += weight * weight;
        }
        if let Some(d) = divergence {
            result.by_trick[d.trick] += weight;
        }
        for pattern in pattern
            .into_iter()
            .chain(detect_general(&input))
            .chain(detect_facts(&input))
        {
            if let Some((_, sum)) = result.patterns.iter_mut().find(|(p, _)| *p == pattern) {
                *sum += weight;
            } else {
                result.patterns.push((pattern, weight));
            }
        }
    }
    Ok(result)
}

/// Failure to produce a complete, legal witness line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceError {
    /// The position or first card is invalid, or the game is already over.
    InvalidPosition,
    /// The search was interrupted; the partial line must not be used.
    Interrupted(Interrupted),
    /// The solver did not identify a continuation preserving its value.
    NoContinuation,
}

/// One deterministic double-dummy witness in a *hypothetical* world.
///
/// The first card is forced. At later turns the first legal card preserving
/// the solver's value is selected. Equal-valued lines can have different
/// intermediate tricks; this is one witness, not a unique predicted line.
/// Cards in this result are private to the simulation and must not be
/// presented as known facts about opponents. Work is charged to `meter`.
pub fn trace(
    position: &Position,
    first: Card,
    meter: &mut Meter,
) -> Result<Vec<CompletedTrick>, TraceError> {
    if position.check().is_err() || position.is_over() || !position.legal_cards().contains(first) {
        return Err(TraceError::InvalidPosition);
    }
    let mut p = *position;
    let mut solver = Solver::new(p.game, p.declarer);
    let mut next = Some(first);
    let mut tricks = Vec::new();
    while !p.is_over() {
        meter.check_cancel().map_err(TraceError::Interrupted)?;
        let card = if let Some(first) = next.take() {
            first
        } else {
            let value = solver.solve(&p, meter).map_err(TraceError::Interrupted)?;
            let mut selected = None;
            for card in p.legal_cards() {
                let mut child = p;
                child.play(card);
                if solver
                    .solve(&child, meter)
                    .map_err(TraceError::Interrupted)?
                    == value
                {
                    selected = Some(card);
                    break;
                }
            }
            selected.ok_or(TraceError::NoContinuation)?
        };
        let before = p.trick;
        p.play(card);
        if before.len() == 2 {
            tricks.push(CompletedTrick {
                leader: before.leader.expect("a two-card trick has a leader"),
                cards: [before.cards[0].unwrap(), before.cards[1].unwrap(), card],
                winner: p.trick.leader.expect("a completed trick has a winner"),
            });
        }
    }
    Ok(tricks)
}

/// Compare two forced cards on the same hypothetical position. Both lines
/// must finish inside the shared budget; a partial comparison is discarded.
/// The result contains only trick outcomes, never the simulated cards.
pub fn compare_world(
    position: &Position,
    chosen: Card,
    alternative: Card,
    meter: &mut Meter,
) -> Result<Option<Divergence>, TraceError> {
    let chosen = trace(position, chosen, meter)?;
    let alternative = trace(position, alternative, meter)?;
    let outcomes = |line: Vec<CompletedTrick>| {
        line.into_iter()
            .map(|trick| TrickOutcome {
                winner: trick.winner,
                augen: trick.augen(),
            })
            .collect::<Vec<_>>()
    };
    Ok(first_divergence(&outcomes(chosen), &outcomes(alternative)))
}

/// The result of one completed trick in a hypothetical continuation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrickOutcome {
    /// Seat winning the trick in this world.
    pub winner: Seat,
    /// Card points won in the trick.
    pub augen: u8,
}

/// The first point at which the two continuations give different results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divergence {
    /// Zero-based trick index relative to the decision.
    pub trick: usize,
    /// Result after the card actually played.
    pub chosen: TrickOutcome,
    /// Result after the candidate alternative.
    pub alternative: TrickOutcome,
}

/// Finds the first difference in winner or points, not merely different
/// cards. A shorter line (for instance after Null ends) is not invented as a
/// trick; the caller must handle the missing continuation separately.
pub fn first_divergence(
    chosen: &[TrickOutcome],
    alternative: &[TrickOutcome],
) -> Option<Divergence> {
    chosen
        .iter()
        .zip(alternative)
        .enumerate()
        .find_map(|(trick, (&chosen, &alternative))| {
            (chosen != alternative).then_some(Divergence {
                trick,
                chosen,
                alternative,
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_difference_is_about_trick_outcome() {
        let same = TrickOutcome {
            winner: Seat::Vorhand,
            augen: 11,
        };
        let lost = TrickOutcome {
            winner: Seat::Mittelhand,
            augen: 11,
        };
        let fed = TrickOutcome {
            winner: Seat::Vorhand,
            augen: 21,
        };
        assert_eq!(
            first_divergence(&[same, lost, same], &[same, fed, lost]),
            Some(Divergence {
                trick: 1,
                chosen: lost,
                alternative: fed
            })
        );
        assert_eq!(first_divergence(&[same], &[same, lost]), None);
        assert_eq!(first_divergence(&[], &[]), None);
        assert_eq!(first_divergence(&[same], &[fed]).unwrap().trick, 0);
    }
}
