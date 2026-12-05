// SPDX-License-Identifier: EUPL-1.2

//! The observation step of the three suit-reading families (#691): follow
//! suit, public reading and last-trick news. The catalogue cases are checked
//! in `tests/observation.rs`.
use super::*;

impl PracticePosition {
    /// What the status of a side suit rests on in public: the suit's cards on
    /// the table and, for the seats flagged in `seats`, the proofs of a void
    /// in it.
    pub(super) fn suit_observations(
        &self,
        game: GameType,
        suit: Suit,
        seats: [bool; 3],
    ) -> Vec<Observation> {
        let class = Follow::Farbe(suit);
        let mut found: Vec<Observation> = self
            .table_cards()
            .into_iter()
            .filter(|c| game.follow(*c) == class)
            .map(Observation::Card)
            .collect();
        found.extend(self.void_evidence(class, seats));
        found
    }

    /// The cards of the last completed trick.
    pub(super) fn last_trick_observations(&self) -> Vec<Observation> {
        self.view
            .tricks
            .last()
            .map_or_else(Vec::new, |t| t.cards.map(Observation::Card).to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use Observation::OwnHand as H;
    use skat_core::Rank;

    /// The same rules in plain code, from the view and the answer only.
    fn reference(p: &PracticePosition) -> Vec<Observation> {
        let view = p.view();
        let game = view.contract.unwrap().game;
        // A card of the side suit: its printed suit, unless it is Trumpf.
        let of = |card: Card, suit: Suit| {
            card.suit() == suit && card.rank() != Rank::Bube && game != GameType::Farbe(suit)
        };
        let suit_cards = |suit: Suit| {
            let mut found = Vec::new();
            for trick in &view.tricks {
                for (i, &card) in trick.cards.iter().enumerate() {
                    let seat = Seat::from_index(trick.leader.index() + i);
                    let proves = of(trick.cards[0], suit)
                        && !of(card, suit)
                        // The viewer's own void tells nothing about the others.
                        && (seat != view.seat
                            || matches!(p.question, PracticeQuestion::PublicReading { .. }));
                    if of(card, suit) || proves {
                        found.push(Observation::Card(card));
                    }
                }
            }
            found
        };
        match p.question {
            PracticeQuestion::FollowSuit { suit, .. } => suit_cards(suit),
            PracticeQuestion::PublicReading { suit, seat } => {
                let mut found = suit_cards(suit);
                let PracticeFeedback::PublicReading(Some(e)) = p.feedback() else {
                    panic!("supported")
                };
                if e.public[seat.index()] != e.private[seat.index()] {
                    found.push(H);
                }
                found
            }
            PracticeQuestion::TrickNews { .. } => {
                if focus_expected(&p.feedback()) == Some(FocusAnswer::Count(0)) {
                    return Vec::new();
                }
                let last = view.tricks.last().unwrap();
                last.cards.map(Observation::Card).to_vec()
            }
            other => panic!("{other:?}"),
        }
    }

    /// Equal as sets: the accepted list follows the order of the options.
    fn assert_same(p: &PracticePosition, context: &str) -> Vec<Observation> {
        let (accepted, expected) = (p.accepted_observations(), reference(p));
        assert!(
            expected.iter().all(|o| accepted.contains(o))
                && accepted.iter().all(|o| expected.contains(o)),
            "{context}: {accepted:?} != {expected:?}"
        );
        accepted
    }

    #[test]
    fn fresh_positions_match_the_reference() {
        for family in [
            PracticeFamily::FollowSuit,
            PracticeFamily::PublicReading,
            PracticeFamily::TrickNews,
        ] {
            let (_, generate) = fresh_generator(family).unwrap();
            let (mut checked, mut named, mut omitted, mut own) = (0, 0, 0, 0);
            for seed in 0..120 {
                let Some(fresh) = generate(seed) else {
                    continue;
                };
                let accepted = assert_same(fresh.position(), &format!("{family:?} {seed}"));
                named += u32::from(!accepted.is_empty());
                omitted += u32::from(accepted.is_empty());
                own += u32::from(accepted.contains(&H));
                checked += 1;
            }
            assert!(checked >= 40 && named > 0, "{family:?}: {checked} {named}");
            match family {
                PracticeFamily::PublicReading => assert!(own > 0 && own < named),
                _ => assert_eq!(own, 0, "{family:?}"),
            }
            if family == PracticeFamily::TrickNews {
                assert!(omitted > 0, "no zero answer seen");
            }
        }
    }

    #[test]
    fn unsupported_positions_name_nothing() {
        let case = |id| PracticeCase::find(id, 1).unwrap().position().unwrap();
        let follow = case("follow-suit.changed");
        let seat = follow.view.seat;
        // Herz is Trumpf there, and the viewer is no asked seat.
        for question in [
            PracticeQuestion::FollowSuit {
                suit: Suit::Pik,
                seat,
            },
            PracticeQuestion::FollowSuit {
                suit: Suit::Herz,
                seat: Seat::from_index(seat.index() + 1),
            },
            PracticeQuestion::PublicReading {
                suit: Suit::Herz,
                seat,
            },
        ] {
            let p = PracticePosition {
                view: follow.view.clone(),
                question,
            };
            assert!(p.accepted_observations().is_empty(), "{question:?}");
        }
    }
}
