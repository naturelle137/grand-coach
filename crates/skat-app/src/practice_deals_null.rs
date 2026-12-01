// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for the Null declarer's overtake question (#599):
//! a legal deal drawn from a seed, in which the first bidder plays a Null
//! Hand, played with the deterministic baseline opponent until the declarer
//! holds a card that wins the trick so far while a defender still plays
//! after it. Contract: `docs/practice-catalogue.md`.
//! No session, history or catalogue format is touched.
//!
//! The question is the Null overtake question of
//! [`PracticeFamily::NullOvertaking`]: in how many of the hidden
//! distributions consistent with the declarer's view can a later defender
//! take the trick from that card. All three answers (*absent*, *possible*,
//! *certain*) come from the exact [`null_overtake`]; a position is only
//! returned when that function supports the question. Tests compare all
//! three with an enumeration of the compatible distributions.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::mechanism::null_overtake;
use skat_core::{Action, Announcement, Card, Game, GameType, Phase, PlayerView, RuleConfig, Seat};

pub use crate::practice_deals::ATTEMPTS;

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]), let the
/// first bidder play a Null Hand, play every card with the baseline opponent
/// and return a moment the declarer, first or second in a trick, could play
/// a card that wins the trick so far, with that card as the question. Among
/// all such cards of a deal the seed picks one. The family is
/// [`PracticeFamily::NullOvertaking`]. `None` when no attempt yields a
/// position; nothing is guessed. Deterministic in the argument.
pub fn null_declarer_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| from_deal(seed.wrapping_add(i)))
}

fn from_deal(seed: u64) -> Option<FreshPosition> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    // The seed names the declarer's seat, so that the declarer sometimes
    // leads (two defenders later) and sometimes answers (one defender later).
    let target = Seat::from_index(usize::try_from(seed % 3).ok()?);
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let legal = &view.legal_actions;
        let action = match view.phase {
            Phase::Reizen if seat == target => bid(legal)?,
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(Announcement::plain(GameType::Null)),
            _ => {
                for card in supported(&view) {
                    found.push((view.clone(), card));
                }
                BaselineOpponent.decide(&view)?
            }
        };
        game.apply(action).ok()?;
    }
    let n = found.len();
    let (view, card) = found
        .into_iter()
        .nth(usize::try_from(seed % n.max(1) as u64).ok()?)?;
    Some(FreshPosition::new(
        PracticePosition::live_null_overtake(view, card),
        PracticeFamily::NullOvertaking,
    ))
}

/// The cheapest way for the chosen seat to keep or win the bidding.
pub(crate) fn bid(legal: &[Action]) -> Option<Action> {
    legal
        .contains(&Action::Hold)
        .then_some(Action::Hold)
        .or_else(|| {
            legal
                .iter()
                .filter_map(|a| match a {
                    Action::Bid(v) => Some(*v),
                    _ => None,
                })
                .min()
                .map(Action::Bid)
        })
}

/// The legal cards of the non-Ouvert Null declarer, first or second in the
/// trick, for which the exact overtake question has an answer.
fn supported(view: &PlayerView) -> Vec<Card> {
    let null = view
        .contract
        .is_some_and(|c| c.game == GameType::Null && !c.ouvert);
    if !null
        || view.phase != Phase::Spiel
        || view.declarer != Some(view.seat)
        || view.current_seat != Some(view.seat)
        || view.declarer_cards.is_some()
        || view.current_trick.len() > 1
    {
        return Vec::new();
    }
    view.legal_actions
        .iter()
        .filter_map(|&a| match a {
            Action::Play(card) => null_overtake(view, card).map(|_| card),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
    use skat_analysis::mechanism::Overtaking;
    use skat_analysis::sampling::HiddenCards;
    use skat_core::CardSet;
    use std::collections::BTreeSet;

    fn card_of(p: &FreshPosition) -> Card {
        let PracticeQuestion::NullOvertake {
            action: Action::Play(card),
        } = p.position().question()
        else {
            panic!("question")
        };
        card
    }

    /// Specification in plain code: over every compatible distribution, can
    /// a later defender follow the led suit with a card that beats `card`?
    fn reference(view: &PlayerView, card: Card) -> Option<Overtaking> {
        let Some(worlds) = HiddenCards::from_view(view)
            .ok()
            .and_then(|h| h.enumerate(200_000))
        else {
            return opening_lead_reference(view, card);
        };
        let led = view.current_trick.cards.iter().flatten().next().copied();
        let led = led.unwrap_or(card);
        let leader = view.current_trick.leader.unwrap_or(view.seat);
        let before = view.current_trick.len();
        let later: Vec<Seat> = (before + 1..3)
            .map(|i| Seat::from_index(leader.index() + i))
            .collect();
        let takes = |w: &skat_analysis::sampling::World| {
            later.iter().any(|x| {
                skat_core::legal_cards(GameType::Null, w.hands[x.index()], Some(led))
                    .iter()
                    .any(|h| GameType::Null.beats(h, card, led))
            })
        };
        let n = worlds.iter().filter(|w| takes(w)).count();
        Some(match n {
            0 => Overtaking::Never,
            n if n == worlds.len() => Overtaking::Certain,
            _ => Overtaking::Possible,
        })
    }

    /// The declarer's opening lead has no voids shown yet: the Skat is any two
    /// of the 22 unseen cards and the other 20 split into two hands of ten in
    /// every way, which never changes who holds a card of the led suit above
    /// `card`. So the answer is fixed by every possible Skat alone (too many
    /// full distributions to list: about 43 million).
    fn opening_lead_reference(view: &PlayerView, card: Card) -> Option<Overtaking> {
        if !view.current_trick.is_empty() || view.hand.len() != 10 {
            return None;
        }
        let game = GameType::Null;
        let unseen = CardSet::ALL - view.hand;
        let beats: CardSet = game
            .cards_of(game.follow(card))
            .iter()
            .filter(|&c| game.beats(c, card, card))
            .collect();
        let cards: Vec<Card> = unseen.iter().collect();
        let (mut with, mut total) = (0, 0);
        for (i, &a) in cards.iter().enumerate() {
            for &b in &cards[i + 1..] {
                let defenders = unseen - CardSet::single(a) - CardSet::single(b);
                total += 1;
                with += usize::from(!(defenders & beats).is_empty());
            }
        }
        Some(match with {
            0 => Overtaking::Never,
            n if n == total => Overtaking::Certain,
            _ => Overtaking::Possible,
        })
    }

    #[test]
    fn same_seed_same_position_and_only_the_permitted_view() {
        let mut found = 0;
        for seed in 0..20 {
            let a = null_declarer_position(seed);
            assert_eq!(a, null_declarer_position(seed));
            let Some(p) = a else { continue };
            found += 1;
            assert_eq!(p.family(), PracticeFamily::NullOvertaking);
            let v = p.position().view();
            assert_eq!(v.declarer, Some(v.seat));
            assert_eq!(v.contract.unwrap().game, GameType::Null);
            assert!(v.declarer_cards.is_none());
            assert!(serde_json::to_string(&p).is_ok());
        }
        assert!(found > 0);
    }

    #[test]
    fn answers_match_enumeration_and_cover_all_three() {
        let mut answers = BTreeSet::new();
        for seed in 0..300 {
            let Some(p) = null_declarer_position(seed * 64) else {
                continue;
            };
            let card = card_of(&p);
            let Some(expected) = reference(p.position().view(), card) else {
                continue; // too many distributions to enumerate
            };
            let PracticeFeedback::NullOvertake(Some(found)) = p.position().feedback() else {
                panic!("feedback")
            };
            assert_eq!(found.outcome, expected, "seed {seed}");
            answers.insert(expected as u8);
        }
        assert_eq!(answers.len(), 3, "{answers:?}");
    }
}
