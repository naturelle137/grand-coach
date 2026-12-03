// SPDX-License-Identifier: EUPL-1.2

//! Null suit-exposure family: the non-Ouvert Null declarer before the lead
//! names a held suit and judges whether a defender can hold an unseen card
//! lower than every own card of it. The reference answers are written by hand
//! in `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::NullExposure,
    text_key: "focus-null-exposure",
    ids: &[
        "null-exposure.intro",
        "null-exposure.changed",
        "null-exposure.boundary",
        "null-exposure.transfer",
    ],
    seed_base: 568,
    fresh: Some((
        "fresh-null-exposure",
        crate::practice_deals_null_more::null_exposure_position,
    )),
    definition: Some(definition),
};
use skat_analysis::null_exposure::{SuitExposure, null_low_lead_exposure};

/// Adapter to the shared analysis: the exposure of the named suit, from the
/// permitted view only. None for a suit or position it refuses.
pub(super) fn exposure(view: &PlayerView, suit: Suit) -> Option<SuitExposure> {
    null_low_lead_exposure(view)?
        .into_iter()
        .find(|e| e.suit == suit)
}

/// The four positions: Vorhand is the Null declarer and leads the first trick.
/// Only the declarer's cards and the discard are anchored; everything else
/// comes from the seed and never enters the view. The Null order is
/// 7 8 9 10 Bube Dame König Ass.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let set = |cards: &[(Suit, Rank)]| -> CardSet {
        cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
    };
    d.declarer = Vorhand;
    d.game = GameType::Null;
    // The declarer takes the Skat and discards `d.skat`; the discard is known.
    let take = |d: &mut Definition| {
        d.preplay = Some(vec![
            Action::Pass,
            Action::Pass,
            Action::Bid(18),
            Action::TakeSkat,
            Action::Discard(d.skat),
            Action::Announce(Announcement::plain(GameType::Null)),
        ]);
    };
    let suit = match index {
        // Skat known (Pik Ass, Herz Ass discarded). Lowest own Karo is the 9;
        // Karo 7 and 8 are unseen and so lie in the defenders' hands.
        68 => {
            d.anchors[0] = set(&[
                (Karo, Neun),
                (Karo, Dame),
                (Kreuz, Sieben),
                (Kreuz, Zehn),
                (Kreuz, Ass),
                (Pik, Acht),
                (Pik, Bube),
                (Herz, Sieben),
                (Herz, Neun),
                (Herz, Koenig),
            ]);
            d.skat = set(&[(Pik, Ass), (Herz, Ass)]);
            take(&mut d);
            Karo
        }
        // Skat known (Karo 7 and 8 discarded). Lowest own Karo is the 9 and
        // both lower Karo are the declarer's own discard: nothing is lower.
        69 => {
            d.anchors[0] = set(&[
                (Karo, Neun),
                (Karo, Koenig),
                (Kreuz, Acht),
                (Kreuz, Zehn),
                (Kreuz, Dame),
                (Pik, Neun),
                (Pik, Bube),
                (Pik, Ass),
                (Herz, Sieben),
                (Herz, Dame),
            ]);
            d.skat = set(&[(Karo, Sieben), (Karo, Acht)]);
            take(&mut d);
            Karo
        }
        // Null Hand, Skat unknown. Lowest own Kreuz is the 8; only the Kreuz 7
        // is lower, and it may lie in the Skat.
        70 => {
            d.anchors[0] = set(&[
                (Kreuz, Acht),
                (Kreuz, Neun),
                (Kreuz, Bube),
                (Pik, Sieben),
                (Pik, Zehn),
                (Pik, Dame),
                (Herz, Neun),
                (Herz, Koenig),
                (Karo, Acht),
                (Karo, Ass),
            ]);
            Kreuz
        }
        // Null Hand, Skat unknown, another suit. Lowest own Pik is the 10;
        // Pik 7, 8 and 9 are lower and the Skat holds at most two of them.
        _ => {
            d.anchors[0] = set(&[
                (Pik, Zehn),
                (Pik, Koenig),
                (Pik, Ass),
                (Karo, Sieben),
                (Karo, Dame),
                (Kreuz, Acht),
                (Kreuz, Bube),
                (Herz, Neun),
                (Herz, Zehn),
                (Herz, Ass),
            ]);
            Pik
        }
    };
    d.question = PracticeQuestion::NullExposure { suit };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use skat_core::{Rank::*, Seat::*, Suit::*};

    /// Every placement of the unseen cards the view allows: the unknown Skat
    /// takes any two (none when the own Skat is known), the defenders hold the
    /// rest. Returns the fewest and most cards of `lower` in a defender hand.
    fn enumerate(view: &PlayerView, lower: CardSet) -> (u8, u8) {
        let seen: CardSet = view
            .hand
            .iter()
            .chain(view.own_skat.iter().flat_map(|s| s.iter()))
            .chain(view.tricks.iter().flat_map(|t| t.cards))
            .collect();
        let unseen: Vec<Card> = CardSet::ALL.iter().filter(|c| !seen.contains(*c)).collect();
        let (mut fewest, mut most) = (u8::MAX, 0);
        let mut visit = |skat: &[Card]| {
            let in_skat = skat.iter().filter(|c| lower.contains(**c)).count() as u8;
            let held = lower.len() as u8 - in_skat;
            (fewest, most) = (fewest.min(held), most.max(held));
        };
        if view.own_skat.is_some() {
            visit(&[]);
        } else {
            for i in 0..unseen.len() {
                for j in i + 1..unseen.len() {
                    visit(&[unseen[i], unseen[j]]);
                }
            }
        }
        (fewest, most)
    }

    // Independent reference (docs/practice-catalogue.md, Null suit-exposure
    // family): written by hand, checked against an enumeration of every
    // compatible distribution and against the real hidden deals.
    #[test]
    fn null_exposure_cases_match_reference_and_enumeration() {
        // (index, id, suit, lowest own card, lower unseen cards, answer, Skat known)
        let reference = [
            (
                68u8,
                "null-exposure.intro",
                Karo,
                Card::new(Karo, Neun),
                vec![Card::new(Karo, Sieben), Card::new(Karo, Acht)],
                FocusAnswer::Certain,
                true,
            ),
            (
                69,
                "null-exposure.changed",
                Karo,
                Card::new(Karo, Neun),
                vec![],
                FocusAnswer::Absent,
                true,
            ),
            (
                70,
                "null-exposure.boundary",
                Kreuz,
                Card::new(Kreuz, Acht),
                vec![Card::new(Kreuz, Sieben)],
                FocusAnswer::Possible,
                false,
            ),
            (
                71,
                "null-exposure.transfer",
                Pik,
                Card::new(Pik, Zehn),
                vec![
                    Card::new(Pik, Sieben),
                    Card::new(Pik, Acht),
                    Card::new(Pik, Neun),
                ],
                FocusAnswer::Certain,
                false,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, suit, lowest, lower, answer, known) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::NullExposure));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!(d.question, PracticeQuestion::NullExposure { suit });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (Vorhand, Phase::Spiel));
            assert_eq!(view.own_skat.is_some(), known, "{id}");
            let PracticeFeedback::NullExposure(Some(found)) = p.feedback() else {
                panic!("{id}: supported")
            };
            let lower: CardSet = lower.into_iter().collect();
            assert_eq!(
                (found.suit, found.lowest, found.lower),
                (suit, lowest, lower)
            );
            assert_eq!(focus_expected(&p.feedback()), Some(answer), "{id}");
            assert!(p.accepted_observations().is_empty(), "{id}: no step");
            // The enumeration of compatible distributions gives the answer.
            let (fewest, most) = enumerate(view, lower);
            let expected = match (fewest, most) {
                (1.., _) => FocusAnswer::Certain,
                (0, 1..) => FocusAnswer::Possible,
                _ => FocusAnswer::Absent,
            };
            assert_eq!(expected, answer, "{id}");

            let (mut checked, mut lowest_n, mut highest_n) = (0, u8::MAX, 0);
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(real) = d.replay_deal(deal) else {
                    continue;
                };
                // Alternate hidden deals with the same view: same prompt and feedback.
                assert_eq!(real.view(Vorhand), *view);
                let twin = PracticePosition {
                    view: real.view(Vorhand),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                let held = [Mittelhand, Hinterhand]
                    .into_iter()
                    .flat_map(|s| deal.hand(s))
                    .filter(|c| lower.contains(*c))
                    .count() as u8;
                assert!((fewest..=most).contains(&held), "{id}: seed {seed}");
                (lowest_n, highest_n) = (lowest_n.min(held), highest_n.max(held));
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            // Every defender count the enumeration allows occurs among the deals.
            assert_eq!((lowest_n, highest_n), (fewest, most), "{id}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // Another held suit of the same view is a different question.
        let p = PracticeCase { index: 70 }.position().unwrap();
        let ask = PracticePosition {
            view: p.view.clone(),
            question: PracticeQuestion::NullExposure { suit: Herz },
        };
        let PracticeFeedback::NullExposure(Some(found)) = ask.feedback() else {
            panic!("Herz is held")
        };
        assert_eq!(found.suit, Herz);
    }
}
