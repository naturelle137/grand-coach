// SPDX-License-Identifier: EUPL-1.2

//! The observation step of the three beat-or-hold families (#692): declarer
//! trick safety, partner lead and Null suit exposure. The catalogue cases are
//! checked in `tests/observation.rs`.
use super::*;

impl PracticePosition {
    /// What an answer about who can beat or undercut a card of `class` rests
    /// on: the seat order, the played cards and proven voids of the class and
    /// the own hand if it holds the class. `trumpf` adds the Trumpf not seen
    /// and every played Trumpf, where Trumpf is part of the answer (trumping
    /// or its proven absence, or a Trumpf lead).
    pub(super) fn class_observations(
        &self,
        game: GameType,
        class: Follow,
        trumpf: bool,
    ) -> Vec<Observation> {
        let v = &self.view;
        let mut found = vec![Observation::SeatOrder];
        if !(v.hand & game.cards_of(class)).is_empty() {
            found.push(Observation::OwnHand);
        }
        if trumpf {
            found.push(Observation::TrumpfCount);
        }
        found.extend(
            self.table_cards()
                .into_iter()
                .filter(|c| game.follow(*c) == class || (trumpf && game.is_trump(*c)))
                .map(Observation::Card),
        );
        found.extend(self.void_evidence(class, [true; 3]));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Observation::{OwnHand as H, SeatOrder as S, TrumpfCount as T};
    use skat_core::{Rank::*, Suit::*};

    /// The same rules in plain code, as an unordered list of observations.
    fn reference(p: &PracticePosition) -> Vec<Observation> {
        let view = p.view();
        let game = view.contract.unwrap().game;
        // 4 = Trumpf, otherwise the suit.
        let class = |card: Card| match game {
            GameType::Null => card.suit() as u8,
            GameType::Farbe(s) if card.suit() == s => 4,
            _ if card.rank() == Bube => 4,
            _ => card.suit() as u8,
        };
        let (asked, trumpf) = match p.question {
            PracticeQuestion::TrickSafety {
                action: Action::Play(card),
                aspect,
            } => {
                let led = view.current_trick.cards.iter().flatten().next();
                let led = view.current_trick.led().or(led.copied()).unwrap_or(card);
                (
                    class(led),
                    class(led) == 4 || aspect != SafetyAspect::Higher,
                )
            }
            PracticeQuestion::PartnerLead {
                action: Action::Play(card),
            } => (class(card), true),
            PracticeQuestion::NullExposure { suit } => (suit as u8, false),
            other => panic!("not a beat-or-hold question: {other:?}"),
        };
        let mut tricks: Vec<(Seat, Vec<Card>)> = view
            .tricks
            .iter()
            .map(|t| (t.leader, t.cards.to_vec()))
            .collect();
        if let Some(leader) = view.current_trick.leader {
            let cards = view.current_trick.cards.iter().flatten().copied().collect();
            tricks.push((leader, cards));
        }
        let mut found = vec![S];
        if view.hand.iter().any(|c| class(c) == asked) {
            found.push(H);
        }
        if trumpf {
            found.push(T);
        }
        for (_, cards) in &tricks {
            for (i, &card) in cards.iter().enumerate() {
                let proves_void = i > 0 && class(cards[0]) == asked && class(card) != asked;
                if class(card) == asked || (trumpf && class(card) == 4) || proves_void {
                    found.push(Observation::Card(card));
                }
            }
        }
        found
    }

    #[test]
    fn fresh_positions_match_the_reference() {
        for family in [
            PracticeFamily::TrickSafety,
            PracticeFamily::PartnerLead,
            PracticeFamily::NullExposure,
        ] {
            let (_, generate) = fresh_generator(family).unwrap();
            let (mut checked, mut cards) = (0, 0);
            for seed in 0..120 {
                let Some(fresh) = generate(seed) else {
                    continue;
                };
                let p = fresh.position();
                let expected = reference(p);
                let accepted = p.accepted_observations();
                assert!(
                    expected.iter().all(|o| accepted.contains(o))
                        && accepted.iter().all(|o| expected.contains(o)),
                    "{family:?} {seed}: {accepted:?} != {expected:?}"
                );
                let options = p.observation_options();
                assert!(accepted.iter().all(|o| options.contains(o)));
                let game = p.view().contract.unwrap().game;
                assert!(game != GameType::Null || !accepted.contains(&T));
                cards += u32::from(accepted.iter().any(|o| matches!(o, Observation::Card(_))));
                checked += 1;
            }
            assert!(checked >= 40, "{family:?}: {checked}");
            // A Null exposure is asked before the first lead: no table card.
            assert_eq!(cards > 0, family != PracticeFamily::NullExposure, "{cards}");
        }
    }

    /// The analysis also answers a later trick before its lead (the declarer
    /// then waits), where cards and voids of the suit are on the table.
    #[test]
    fn later_null_tricks_match_the_reference() {
        let case = PracticeCase::find("null-exposure.intro", 1).unwrap();
        let (mut checked, mut voids) = (0, 0);
        let definition = case.definition().unwrap();
        for seed in 0..200 {
            let Ok(deal) = definition.deal(seed) else {
                continue;
            };
            let Ok(mut game) = definition.replay_deal(deal) else {
                continue;
            };
            while let Some(seat) = game.current_seat() {
                let view = game.view(seat);
                let pick = seed as usize % view.legal_actions.len();
                game.apply(view.legal_actions[pick]).unwrap();
                let view = game.view(Seat::Vorhand);
                if view.phase != Phase::Spiel {
                    continue;
                }
                for suit in Suit::ALL {
                    let p = PracticePosition {
                        view: view.clone(),
                        question: PracticeQuestion::NullExposure { suit },
                    };
                    if null_exposure::exposure(&view, suit).is_none() {
                        continue;
                    }
                    let (expected, accepted) = (reference(&p), p.accepted_observations());
                    assert!(
                        expected.iter().all(|o| accepted.contains(o))
                            && accepted.iter().all(|o| expected.contains(o)),
                        "{seed} {suit:?}: {accepted:?} != {expected:?}"
                    );
                    checked += 1;
                    voids += u32::from(
                        accepted
                            .iter()
                            .any(|o| matches!(o, Observation::Card(card) if card.suit() != suit)),
                    );
                }
            }
        }
        assert!(checked > 0 && voids > 0, "{checked} {voids}");
    }

    #[test]
    fn unsupported_positions_name_nothing() {
        let view = |id| PracticeCase::find(id, 1).unwrap().position().unwrap().view;
        let safety = view("trick-safety.intro");
        // Not in the hand, so no legal lead; a Skat-game view is no Null.
        let foreign = Action::Play(Card::new(Karo, Sieben));
        for question in [
            PracticeQuestion::TrickSafety {
                action: foreign,
                aspect: SafetyAspect::Any,
            },
            PracticeQuestion::TrickSafety {
                action: Action::Pass,
                aspect: SafetyAspect::Any,
            },
            PracticeQuestion::PartnerLead { action: foreign },
            PracticeQuestion::NullExposure { suit: Herz },
        ] {
            let p = PracticePosition {
                view: safety.clone(),
                question,
            };
            assert!(p.accepted_observations().is_empty(), "{question:?}");
        }
    }
}
