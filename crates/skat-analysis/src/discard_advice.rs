// SPDX-License-Identifier: EUPL-1.2

//! Checkable effects of a proposed discard in a proposed game.
//!
//! These facts do not establish that an option is better, or that a
//! guarded ten will win a trick. They use only the declarer's own cards.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use skat_core::{
    Action, Announcement, Call, Card, CardSet, Contract, Deal, Game, GameType, Phase, PlayerView,
    Rank, Suit,
};

use crate::{Cancel, baseline, evidence, sampling::HiddenCards};

/// A fact about the cards left after a discard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DiscardReason {
    /// The pair removes the last cards of a side suit.
    Void {
        /// The suit made void.
        suit: Suit,
    },
    /// Points put in the Skat count for the declarer in a trump game.
    SecuredPoints {
        /// The points in the pair.
        points: u8,
    },
    /// A ten and its ace are both kept in a side suit.
    GuardedTen {
        /// The ten.
        ten: Card,
        /// Its ace.
        guard: Card,
    },
    /// An unguarded side-suit ten is put in the Skat.
    LooseTen {
        /// The discarded ten.
        ten: Card,
    },
    /// No trump was discarded and this many remain in hand.
    KeptTrumps {
        /// The remaining trump count.
        count: u8,
    },
    /// A discarded Null card is higher than a retained card of that suit.
    NullHigher {
        /// The discarded card.
        card: Card,
        /// The retained, lower Null card.
        lower: Card,
    },
}

impl DiscardReason {
    /// Stable identifier of the fact detector.
    pub const fn detector_id(&self) -> &'static str {
        match self {
            Self::Void { .. } => "discard-void",
            Self::SecuredPoints { .. } => "discard-secured-points",
            Self::GuardedTen { .. } => "discard-guarded-ten",
            Self::LooseTen { .. } => "discard-loose-ten",
            Self::KeptTrumps { .. } => "discard-kept-trumps",
            Self::NullHigher { .. } => "discard-null-higher",
        }
    }
}

/// A pair and declaration evaluated on the same sampled distributions as
/// the other candidates, using the shared baseline continuation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiscardCandidate {
    /// Two discarded cards.
    pub cards: CardSet,
    /// Game announced after the discard.
    pub game: GameType,
    /// Whether Null is announced Ouvert.
    pub ouvert: bool,
    /// Evidence-weighted mean Seeger-Fabian score for the declarer.
    pub mean: f64,
    /// Two standard errors of the paired difference from the best candidate.
    /// `None` when fewer than two effective sampled worlds are available.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paired_margin: Option<f64>,
    /// Effective sample size after weighting the sampled worlds.
    #[cfg_attr(feature = "serde", serde(default))]
    pub effective_samples: f64,
    /// Exact, independently checkable features of the option.
    pub reasons: Vec<DiscardReason>,
}

/// Evaluate each legal pair with each legal pickup announcement on identical sampled worlds.
/// Every seat plays the shared baseline using its own view. `None` means the
/// view or its public history was invalid, the budget was zero, or the work
/// was cancelled; incomplete comparisons are never returned as a ranking.
pub fn rank(
    view: &PlayerView,
    samples: u32,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<Vec<DiscardCandidate>> {
    if samples == 0
        || view.phase != Phase::Druecken
        || view.current_seat != Some(view.seat)
        || view.declarer != Some(view.seat)
        || view.hand.len() != 12
    {
        return None;
    }
    let pairs: Vec<_> = view
        .legal_actions
        .iter()
        .map(|a| match a {
            Action::Discard(c) if c.len() == 2 && c.is_subset(view.hand) => Some(*c),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if pairs.len() != 66
        || pairs
            .iter()
            .enumerate()
            .any(|(i, p)| pairs[..i].contains(p))
    {
        return None;
    }
    let hidden = HiddenCards::from_view(view).ok()?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let games: Vec<_> = Announcement::all(false)
        .into_iter()
        .filter(|&a| {
            Contract::new(a, false)
                .null_value()
                .is_none_or(|value| value >= view.bid)
        })
        .collect();
    let mut candidates: Vec<_> = pairs
        .iter()
        .flat_map(|&cards| {
            games
                .iter()
                .copied()
                .map(move |announcement| DiscardCandidate {
                    cards,
                    game: announcement.game,
                    ouvert: announcement.ouvert,
                    mean: 0.0,
                    paired_margin: None,
                    effective_samples: 0.0,
                    reasons: reasons(view.hand, cards, announcement.game).unwrap_or_default(),
                })
        })
        .collect();
    let mut weights = 0.0;
    let mut worlds: Vec<(f64, Vec<f64>)> = Vec::new();
    for _ in 0..samples {
        if cancel.is_some_and(Cancel::is_cancelled) {
            return None;
        }
        let world = hidden.sample(&mut rng);
        let weight = evidence::weight(view, &world);
        let skat: CardSet = view.hand.iter().take(2).collect();
        let mut hands = world.hands;
        hands[view.seat.index()] = view.hand - skat;
        let deal = Deal::new(hands, skat).ok()?;
        let mut start = Game::from_deal(deal, view.config);
        for record in &view.bidding {
            let action = match record.call {
                Call::Bid(v) => Action::Bid(v),
                Call::Hold(_) => Action::Hold,
                Call::Pass => Action::Pass,
            };
            start.apply(action).ok()?;
        }
        start.apply(Action::TakeSkat).ok()?;
        if start.phase() != Phase::Druecken || start.current_seat() != Some(view.seat) {
            return None;
        }
        let mut outcomes = Vec::with_capacity(candidates.len());
        for candidate in &mut candidates {
            if cancel.is_some_and(Cancel::is_cancelled) {
                return None;
            }
            let mut game = start.clone();
            game.apply(Action::Discard(candidate.cards)).ok()?;
            game.apply(Action::Announce(Announcement {
                ouvert: candidate.ouvert,
                ..Announcement::plain(candidate.game)
            }))
            .ok()?;
            while let Some(seat) = game.current_seat() {
                let player = game.view(seat);
                let action = baseline::play(&player);
                game.apply(action).ok()?;
            }
            let score = f64::from(game.result()?.seeger_fabian()[view.seat.index()]);
            candidate.mean += weight * score;
            outcomes.push(score);
        }
        weights += weight;
        worlds.push((weight, outcomes));
    }
    if weights <= 0.0 {
        return None;
    }
    for candidate in &mut candidates {
        candidate.mean /= weights;
    }
    let best = candidates
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.mean.total_cmp(&b.1.mean).then_with(|| b.0.cmp(&a.0)))?
        .0;
    let weight_squares: f64 = worlds.iter().map(|(weight, _)| weight * weight).sum();
    let effective = weights * weights / weight_squares;
    for candidate in &mut candidates {
        candidate.effective_samples = effective;
    }
    if effective >= 2.0 {
        for (index, candidate) in candidates.iter_mut().enumerate() {
            candidate.paired_margin = paired_margin(&worlds, best, index);
        }
    }
    candidates.sort_by(|a, b| b.mean.total_cmp(&a.mean));
    Some(candidates)
}

fn paired_margin(worlds: &[(f64, Vec<f64>)], best: usize, index: usize) -> Option<f64> {
    let weights: f64 = worlds.iter().map(|(weight, _)| weight).sum();
    let squares: f64 = worlds.iter().map(|(weight, _)| weight * weight).sum();
    if weights <= 0.0 || squares <= 0.0 {
        return None;
    }
    let effective = weights * weights / squares;
    if effective < 2.0 {
        return None;
    }
    let gap = worlds
        .iter()
        .map(|(w, scores)| w * (scores[best] - scores[index]))
        .sum::<f64>()
        / weights;
    let variance = worlds
        .iter()
        .map(|(w, scores)| {
            let delta = scores[best] - scores[index] - gap;
            w * delta * delta
        })
        .sum::<f64>()
        / weights;
    Some(2.0 * (variance / (effective - 1.0)).sqrt())
}

/// Facts for a two-card subset of the held cards. Does not rank options.
pub fn reasons(hand: CardSet, pair: CardSet, game: GameType) -> Option<Vec<DiscardReason>> {
    if pair.len() != 2 || !pair.is_subset(hand) {
        return None;
    }
    let remaining = hand - pair;
    let mut facts = Vec::new();
    for suit in Suit::ALL {
        let side = if game == GameType::Null {
            suit.cards()
        } else {
            suit.cards() - game.trumps()
        };
        if !(hand & side).is_empty() && (remaining & side).is_empty() {
            facts.push(DiscardReason::Void { suit });
        }
    }
    if game != GameType::Null {
        for ten in pair
            .iter()
            .filter(|c| c.rank() == Rank::Zehn && !game.trumps().contains(*c))
        {
            if !hand.contains(Card::new(ten.suit(), Rank::Ass)) {
                facts.push(DiscardReason::LooseTen { ten });
            }
        }
        if pair.augen() > 0 {
            facts.push(DiscardReason::SecuredPoints {
                points: pair.augen(),
            });
        }
        for suit in Suit::ALL {
            let ten = Card::new(suit, Rank::Zehn);
            let guard = Card::new(suit, Rank::Ass);
            if !game.trumps().contains(ten) && remaining.contains(ten) && remaining.contains(guard)
            {
                facts.push(DiscardReason::GuardedTen { ten, guard });
            }
        }
        let trumps = game.trumps();
        let count = (remaining & trumps).len();
        if (pair & trumps).is_empty() && count > 0 {
            facts.push(DiscardReason::KeptTrumps { count: count as u8 });
        }
    } else {
        // Null rank is 7, 8, 9, 10, J, Q, K, A, matching Rank's order.
        for card in pair.iter() {
            if let Some(lower) = remaining
                .iter()
                .find(|c| c.suit() == card.suit() && c.rank() < card.rank())
            {
                facts.push(DiscardReason::NullHigher { card, lower });
            }
        }
    }
    Some(facts)
}

#[cfg(test)]
mod paired_tests {
    use super::paired_margin;

    #[test]
    fn paired_differences_respect_weights_and_require_more_than_one_world() {
        assert_eq!(paired_margin(&[(1.0, vec![10.0, 0.0])], 0, 1), None);
        // Differences 10, 14 and 18, weights 1, 2 and 1: mean 14,
        // variance 8, effective sample size 16/6.
        let worlds = vec![
            (1.0, vec![20.0, 10.0]),
            (2.0, vec![30.0, 16.0]),
            (1.0, vec![40.0, 22.0]),
        ];
        let expected = 2.0 * (8.0_f64 / (16.0 / 6.0 - 1.0)).sqrt();
        assert!((paired_margin(&worlds, 0, 1).unwrap() - expected).abs() < 1e-12);
        assert_eq!(paired_margin(&worlds, 0, 0), Some(0.0));
    }
}
