// SPDX-License-Identifier: EUPL-1.2

//! The observation step of the three Trumpf-bound families (#690): higher
//! Trumpf still out, opposing Trumpf after a Trumpf lead and a defender's
//! Trumpf range. The catalogue cases are checked in `tests/observation.rs`.
use super::*;

impl PracticePosition {
    /// What an exact bound on unseen Trumpf rests on: the Trumpf not seen, the
    /// own hand if it holds Trumpf, every played Trumpf and the cards of other
    /// seats that failed to follow Trumpf. All hands are bounded alike, so the
    /// seat order does not matter.
    pub(super) fn trumpf_observations(&self, game: GameType) -> Vec<Observation> {
        let v = &self.view;
        let mut found = vec![Observation::TrumpfCount];
        if !(v.hand & game.trumps()).is_empty() {
            found.push(Observation::OwnHand);
        }
        found.extend(
            self.table_cards()
                .into_iter()
                .filter(|c| game.is_trump(*c))
                .map(Observation::Card),
        );
        found.extend(self.void_evidence(Follow::Trumpf, Seat::ALL.map(|s| s != v.seat)));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Observation::{OwnHand as H, TrumpfCount as T};
    use skat_core::{Rank::*, Suit::*};

    /// The same rules in plain code: a Bube or a card of the Trumpf suit is
    /// Trumpf; another seat that played something else on a Trumpf lead is void.
    fn reference(view: &PlayerView) -> Vec<Observation> {
        let game = view.contract.unwrap().game;
        let trumpf = |card: Card| {
            card.rank() == Bube || matches!(game, GameType::Farbe(s) if card.suit() == s)
        };
        let mut found = Vec::new();
        for trick in &view.tricks {
            for (i, &card) in trick.cards.iter().enumerate() {
                let seat = Seat::from_index(trick.leader.index() + i);
                let proves_void =
                    |card, seat| trumpf(trick.cards[0]) && !trumpf(card) && seat != view.seat;
                if trumpf(card) || (i > 0 && proves_void(card, seat)) {
                    found.push(Observation::Card(card));
                }
            }
        }
        if view.hand.iter().any(trumpf) {
            found.push(H);
        }
        found.push(T);
        found
    }

    #[test]
    fn fresh_positions_match_the_reference() {
        for family in [
            PracticeFamily::TrumpfStanding,
            PracticeFamily::OpposingTrumpf,
            PracticeFamily::TrumpfRange,
        ] {
            let (_, generate) = fresh_generator(family).unwrap();
            let (mut checked, mut voids, mut without_hand) = (0, 0, 0);
            for seed in 0..120 {
                let Some(fresh) = generate(seed) else {
                    continue;
                };
                let p = fresh.position();
                let expected = reference(p.view());
                assert_eq!(p.accepted_observations(), expected, "{family:?} {seed}");
                voids += u32::from(expected.iter().any(|o| {
                    matches!(o, Observation::Card(card) if !p.view().contract.unwrap().game.is_trump(*card))
                }));
                without_hand += u32::from(!expected.contains(&H));
                checked += 1;
            }
            assert!(checked >= 40, "{family:?}: {checked}");
            assert!(voids > 0, "{family:?}: no void seen ({without_hand})");
        }
    }

    #[test]
    fn unsupported_positions_name_nothing() {
        let standing = PracticeCase::find("trumpf-standing.boundary", 1)
            .unwrap()
            .position()
            .unwrap();
        let side = Action::Play(Card::new(Kreuz, Ass));
        for question in [
            PracticeQuestion::TrumpfStanding { action: side },
            PracticeQuestion::Opposing {
                action: side,
                bound: TrumpfBound::Most,
            },
            // A declarer does not ask a defender's range.
            PracticeQuestion::TrumpfRange {
                whose: RangeSeat::Declarer,
                seat: standing.view.seat,
                bound: RangeBound::Largest,
            },
        ] {
            let p = PracticePosition {
                view: standing.view.clone(),
                question,
            };
            assert!(p.accepted_observations().is_empty(), "{question:?}");
        }
    }
}
