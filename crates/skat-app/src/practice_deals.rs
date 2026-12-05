// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for the side-Ass theme (#584): a legal deal drawn
//! from a seed and played with the deterministic baseline opponent until the
//! declarer leads a side Ass. Contract: `docs/practice-catalogue.md`.
//! No session, history or catalogue format is touched.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use serde::{Deserialize, Serialize};
use skat_ai::BaselineOpponent;
use skat_analysis::mechanism::{MechanismKind, absence, mechanisms};
use skat_core::{Action, Card, Game, GameType, Phase, PlayerView, Rank, RuleConfig, Suit};

/// Revision of the meaning of [`side_ass_position`] and the other generators
/// a fresh session offers. A stored fresh entry reopens only under the
/// revision it was made with; change it with any change of the position a
/// seed gives.
pub const FRESH_REVISION: u16 = 1;

/// Deals tried per request: `seed`, `seed + 1`, and so on.
pub const ATTEMPTS: u64 = 64;

/// A fresh position: the deciding seat's permitted view, the family question
/// and its family. No answer, seed or hidden card is stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreshPosition {
    position: PracticePosition,
    family: PracticeFamily,
}

impl FreshPosition {
    pub(crate) fn new(position: PracticePosition, family: PracticeFamily) -> Self {
        Self { position, family }
    }

    /// The permitted view and the question; feedback is a separate call.
    pub fn position(&self) -> &PracticePosition {
        &self.position
    }

    /// The practice theme of the question.
    pub fn family(&self) -> PracticeFamily {
        self.family
    }
}

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]), play it
/// with the baseline opponent on every seat and return a moment the
/// declarer, in Farbspiel or Grand, leads a side Ass of that game that is
/// supported (an Abstich is possible or certain, or its absence is proven);
/// among such leads of a deal the seed picks one.
/// `trump` restricts the game to that Farbspiel. `None` when no attempt
/// yields a position; nothing is guessed. Deterministic in the arguments.
pub fn side_ass_position(seed: u64, trump: Option<Suit>) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| from_deal(seed.wrapping_add(i), trump))
}

fn from_deal(seed: u64, trump: Option<Suit>) -> Option<FreshPosition> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if let Some(card) = leading_ass(&view, trump) {
            found.push((view.clone(), card));
        }
        let action = BaselineOpponent.decide(&view)?;
        game.apply(action).ok()?;
    }
    // Every declarer lead of the deal with a supported side Ass is a
    // candidate (late leads can make the answer certain); the seed picks one.
    let n = found.len();
    let (view, card) = found
        .into_iter()
        .nth(usize::try_from(seed % n.max(1) as u64).ok()?)?;
    Some(FreshPosition {
        position: PracticePosition::live(view, card, MechanismKind::Abstich),
        family: PracticeFamily::SideCardVulnerability,
    })
}

/// The first legal side Ass the declarer can lead in `view` whose Abstich
/// question has an answer (a mechanism or a proven absence).
fn leading_ass(view: &PlayerView, trump: Option<Suit>) -> Option<Card> {
    let contract = view.contract?;
    let wanted = match (contract.game, trump) {
        (GameType::Grand, None) => true,
        (GameType::Farbe(s), t) => t.is_none_or(|t| t == s),
        _ => false,
    };
    if !wanted
        || contract.ouvert
        || view.phase != Phase::Spiel
        || view.current_seat != Some(view.seat)
        || view.declarer != Some(view.seat)
        || !view.current_trick.is_empty()
    {
        return None;
    }
    view.legal_actions.iter().find_map(|&action| {
        let Action::Play(card) = action else {
            return None;
        };
        let side_ass = card.rank() == Rank::Ass && !contract.game.trumps().contains(card);
        (side_ass && (!mechanisms(view, action).is_empty() || absence(view, card).is_some()))
            .then_some(card)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
    use skat_analysis::mechanism::{Certainty, Mechanism};
    use skat_analysis::sampling::HiddenCards;
    use skat_core::Seat;
    use std::collections::BTreeSet;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Answer {
        Absent,
        Possible,
        Certain,
    }

    /// Specification in plain code: over every compatible distribution, can a
    /// later defender (void in the led suit, holding Trumpf) trump the Ass?
    fn reference(view: &PlayerView, card: Card) -> Option<Answer> {
        let game = view.contract?.game;
        let worlds = HiddenCards::from_view(view).ok()?.enumerate(200_000)?;
        let class = game.follow(card);
        let trumps = game.trumps();
        let later = [1, 2].map(|i| Seat::from_index(view.seat.index() + i));
        let trumps_in = |w: &skat_analysis::sampling::World| {
            later.iter().any(|s| {
                let h = w.hands[s.index()];
                h.iter().all(|c| game.follow(c) != class) && !(h & trumps).is_empty()
            })
        };
        let n = worlds.iter().filter(|w| trumps_in(w)).count();
        Some(match n {
            0 => Answer::Absent,
            n if n == worlds.len() => Answer::Certain,
            _ => Answer::Possible,
        })
    }

    fn tool(p: &FreshPosition) -> Answer {
        let PracticeQuestion::Consequence {
            action: Action::Play(card),
            ..
        } = p.position().question()
        else {
            panic!("question")
        };
        let PracticeFeedback::Consequences(found) = p.position().feedback() else {
            panic!("feedback")
        };
        let mut best = Answer::Absent;
        for m in &found {
            let Mechanism::Abstich(a) = m else { panic!() };
            best = best.max(match a.certainty {
                Certainty::Possible => Answer::Possible,
                Certainty::Certain => Answer::Certain,
            });
        }
        if found.is_empty() {
            assert!(absence(p.position().view(), card).is_some());
        }
        best
    }

    #[test]
    fn same_seed_same_position_and_only_the_permitted_view() {
        for seed in 0..20 {
            let a = side_ass_position(seed, None);
            assert_eq!(a, side_ass_position(seed, None));
            let Some(p) = a else { continue };
            assert_eq!(p.family(), PracticeFamily::SideCardVulnerability);
            let v = p.position().view();
            assert_eq!(v.declarer, Some(v.seat));
            assert!(v.declarer_cards.is_none());
            assert!(serde_json::to_string(&p).is_ok());
        }
    }

    #[test]
    fn requested_trump_suit_is_honoured_or_refused() {
        for suit in Suit::ALL {
            let mut found = 0;
            for seed in 0..40 {
                if let Some(p) = side_ass_position(seed * 100, Some(suit)) {
                    found += 1;
                    assert_eq!(
                        p.position().view().contract.unwrap().game,
                        GameType::Farbe(suit)
                    );
                }
            }
            assert!(found > 0, "{suit:?}");
        }
    }

    #[test]
    fn answers_match_enumeration_and_cover_all_three() {
        let (mut answers, mut games) = (BTreeSet::new(), BTreeSet::new());
        for seed in 0..120 {
            let Some(p) = side_ass_position(seed * 64, None) else {
                continue;
            };
            let PracticeQuestion::Consequence {
                action: Action::Play(card),
                ..
            } = p.position().question()
            else {
                panic!()
            };
            let Some(expected) = reference(p.position().view(), card) else {
                continue; // too many distributions to enumerate
            };
            assert_eq!(tool(&p), expected, "seed {seed}");
            answers.insert(expected);
            games.insert(format!("{:?}", p.position().view().contract.unwrap().game));
        }
        assert_eq!(answers.len(), 3, "{answers:?}");
        assert!(games.iter().filter(|g| g.starts_with("Farbe")).count() >= 2);
    }
}
