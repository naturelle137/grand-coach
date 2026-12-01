// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for partner overtaking (#600): a legal deal drawn
//! from a seed and played with the deterministic baseline opponent until a
//! defender answers the declarer's lead and the exact
//! [`mechanisms`] function settles whether the partner, who plays last, can
//! beat the declarer's card. Contract: `docs/practice-catalogue.md`.
//! No session, history or catalogue format is touched.
//!
//! Supported answers are all three of the family: *possible* and *certain*
//! come from [`Mechanism::Overtake`]; *absent* is the structural
//! complement: the defender's card does not beat the declarer's card, so the
//! overtake position applies, and the exact function lists no overtake
//! because no unseen card of the led class beats it and the partner cannot
//! trump. Tests compare all three with an enumeration of the compatible
//! distributions.

use crate::practice_catalogue::{PracticeFamily, PracticePosition};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::mechanism::{Mechanism, MechanismKind, mechanisms};
use skat_core::{Action, Card, Game, GameType, Phase, PlayerView, RuleConfig, Suit};

pub use crate::practice_deals::ATTEMPTS;

/// Draw a deal from `seed` (then `seed + 1`, ... up to [`ATTEMPTS`]), play it
/// with the baseline opponent on every seat and return a moment a defender,
/// in Farbspiel or Grand, answers the declarer's lead with a legal card that
/// does not beat it, so that the question whether the partner behind can
/// still overtake has a proven answer (possible, certain or absent). Among
/// all such defender decisions of a deal the seed picks one. The family is
/// [`PracticeFamily::PartnerOvertaking`].
/// `trump` restricts the game to that Farbspiel. `None` when no attempt
/// yields a position; nothing is guessed. Deterministic in the arguments.
pub fn partner_overtaking_position(seed: u64, trump: Option<Suit>) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| from_deal(seed.wrapping_add(i), trump))
}

fn from_deal(seed: u64, trump: Option<Suit>) -> Option<FreshPosition> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        for card in answers(&view, trump) {
            found.push((view.clone(), card));
        }
        let action = BaselineOpponent.decide(&view)?;
        game.apply(action).ok()?;
    }
    let n = found.len();
    let (view, card) = found
        .into_iter()
        .nth(usize::try_from(seed % n.max(1) as u64).ok()?)?;
    Some(FreshPosition::new(
        PracticePosition::live(view, card, MechanismKind::Overtake),
        PracticeFamily::PartnerOvertaking,
    ))
}

/// The legal cards of a defender second to the declarer's lead that leave
/// the lead winning and whose overtake question is settled.
fn answers(view: &PlayerView, trump: Option<Suit>) -> Vec<Card> {
    let Some(contract) = view.contract else {
        return Vec::new();
    };
    let wanted = match (contract.game, trump) {
        (GameType::Grand, None) => true,
        (GameType::Farbe(s), t) => t.is_none_or(|t| t == s),
        _ => false,
    };
    let Some(declarer) = view.declarer else {
        return Vec::new();
    };
    let lead = view.current_trick.cards.into_iter().flatten().next();
    let (true, Some(lead)) = (
        wanted
            && !contract.ouvert
            && view.phase == Phase::Spiel
            && view.current_seat == Some(view.seat)
            && declarer != view.seat
            && view.declarer_cards.is_none()
            && view.current_trick.len() == 1
            && view.current_trick.leader == Some(declarer),
        lead,
    ) else {
        return Vec::new();
    };
    view.legal_actions
        .iter()
        .filter_map(|&action| {
            let Action::Play(card) = action else {
                return None;
            };
            // The lead must still win, else no overtake question exists.
            let still_best = !contract.game.beats(card, lead, lead);
            let listed = mechanisms(view, action)
                .iter()
                .any(|m| matches!(m, Mechanism::Overtake(_)));
            // An unlisted overtake with the lead still winning is proven
            // absent: the exact function lists it whenever a higher unseen
            // card or trumping is feasible for the partner.
            (still_best || listed).then_some(card)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice_catalogue::{PracticeFeedback, PracticeQuestion};
    use skat_analysis::mechanism::Certainty;
    use skat_analysis::sampling::{HiddenCards, World};
    use skat_core::Seat;
    use std::collections::BTreeSet;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Answer {
        Absent,
        Possible,
        Certain,
    }

    fn card_of(p: &FreshPosition) -> Card {
        let PracticeQuestion::Consequence {
            action: Action::Play(card),
            kind: MechanismKind::Overtake,
        } = p.position().question()
        else {
            panic!("question")
        };
        card
    }

    /// Specification in plain code: over every compatible distribution, can
    /// the partner (the seat after the deciding one) beat the lead, by a
    /// higher card of its class or by trumping a side suit while void?
    fn reference(view: &PlayerView, card: Card) -> Option<Answer> {
        let game = view.contract?.game;
        let lead = view.current_trick.cards.into_iter().flatten().next()?;
        let worlds = HiddenCards::from_view(view).ok()?.enumerate(200_000)?;
        let class = game.follow(lead);
        let partner = Seat::from_index(view.seat.index() + 1);
        assert!(!game.beats(card, lead, lead));
        let beats = |w: &World| {
            let h = w.hands[partner.index()];
            let own = h.iter().filter(|&c| game.follow(c) == class);
            let mut own = own.peekable();
            if own.peek().is_none() {
                return class != skat_core::Follow::Trumpf && !(h & game.trumps()).is_empty();
            }
            own.any(|c| game.beats(c, lead, lead))
        };
        let n = worlds.iter().filter(|w| beats(w)).count();
        Some(match n {
            0 => Answer::Absent,
            n if n == worlds.len() => Answer::Certain,
            _ => Answer::Possible,
        })
    }

    fn tool(p: &FreshPosition) -> Answer {
        let PracticeFeedback::Consequences(found) = p.position().feedback() else {
            panic!("feedback")
        };
        match found.as_slice() {
            [] => Answer::Absent,
            [Mechanism::Overtake(o)] => match o.certainty {
                Certainty::Possible => Answer::Possible,
                Certainty::Certain => Answer::Certain,
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn same_seed_same_position_and_only_the_permitted_view() {
        let mut found = 0;
        for seed in 0..20 {
            let a = partner_overtaking_position(seed, None);
            assert_eq!(a, partner_overtaking_position(seed, None));
            let Some(p) = a else { continue };
            found += 1;
            assert_eq!(p.family(), PracticeFamily::PartnerOvertaking);
            let v = p.position().view();
            assert_ne!(v.declarer, Some(v.seat));
            assert!(v.declarer_cards.is_none());
            assert!(serde_json::to_string(&p).is_ok());
        }
        assert!(found > 0);
    }

    #[test]
    fn requested_trump_suit_is_honoured() {
        for suit in Suit::ALL {
            let mut found = 0;
            for seed in 0..40 {
                if let Some(p) = partner_overtaking_position(seed * 100, Some(suit)) {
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
            let Some(p) = partner_overtaking_position(seed * 64, None) else {
                continue;
            };
            let Some(expected) = reference(p.position().view(), card_of(&p)) else {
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
