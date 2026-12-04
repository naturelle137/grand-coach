// SPDX-License-Identifier: EUPL-1.2

//! Follow-suit family: before the viewer leads, whether a named seat can still
//! follow a named side suit, from the viewer's whole permitted view (own hand,
//! earlier tricks, proven voids and the unknown Skat). The reference answers
//! are written by hand in `docs/practice-catalogue.md`; feedback reports
//! evidence only and recommends no lead.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::FollowSuit,
    text_key: "focus-follow-suit",
    ids: &[
        "follow-suit.intro",
        "follow-suit.changed",
        "follow-suit.boundary",
        "follow-suit.transfer",
    ],
    seed_base: 576,
    fresh: Some((
        "fresh-follow-suit",
        crate::practice_deals_reading::follow_suit_position,
    )),
    definition: Some(definition),
};
use serde::{Deserialize, Serialize};
use skat_analysis::following::{Following, can_follow};

/// What the view proves about a side suit. Plain data, from the permitted view
/// only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowEvidence {
    /// The side suit asked about.
    pub suit: Suit,
    /// The seat the question names.
    pub seat: Seat,
    /// Cards of the suit the viewer has not seen (they may lie in the Skat).
    pub unseen: CardSet,
    /// The two other seats after the viewer and their status.
    pub seats: [(Seat, Following); 2],
}

impl FollowEvidence {
    /// The answer to the question: the named seat's status.
    pub fn answer(&self) -> Following {
        self.seats
            .iter()
            .find(|(s, _)| *s == self.seat)
            .map_or(Following::Absent, |(_, f)| *f)
    }
}

/// Adapter to the shared analysis; None for a suit or position it refuses, or
/// when the named seat is the viewer.
pub(crate) fn evidence(view: &PlayerView, suit: Suit, seat: Seat) -> Option<FollowEvidence> {
    let found = can_follow(view, suit)?;
    found.seats.iter().any(|(s, _)| *s == seat).then_some(())?;
    Some(FollowEvidence {
        suit,
        seat,
        unseen: found.unseen,
        seats: found.seats,
    })
}

/// The four positions, all Hand games (the Skat is unseen for every seat). Every
/// unplayed card of the asked suit is anchored, so a hidden completion never
/// breaks a shown void.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    let (suit, seat) = match index {
        // Grand, V declarer leads Kreuz Ass; M plays Kreuz 7, H discards Herz 7.
        // V holds the 10, König and Dame; the 9 (M) and the 8 (Skat) are unseen.
        // H is publicly void: absent; M could hold both or neither: possible.
        76 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Kreuz, Koenig),
                (Kreuz, Dame),
                (Kreuz, Bube),
                (Herz, Bube),
                (Pik, Bube),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
            ]);
            d.anchors[1] = set(&[(Kreuz, Sieben), (Kreuz, Neun)]);
            d.anchors[2] = set(&[(Herz, Sieben)]);
            d.skat = set(&[(Kreuz, Acht)]);
            d.played = vec![c(Kreuz, Ass), c(Kreuz, Sieben), c(Herz, Sieben)];
            (Kreuz, Hinterhand)
        }
        // Herz, V declarer leads Pik Ass; M discards Karo 8, H plays Pik 7. V
        // holds the 10 and König; Dame, 9 and 8 are unseen. M is void, the Skat
        // holds at most two: H must hold one: certain.
        77 => {
            d.game = Farbe(Herz);
            d.anchors[0] = set(&[
                (Pik, Ass),
                (Pik, Zehn),
                (Pik, Koenig),
                (Kreuz, Bube),
                (Pik, Bube),
                (Herz, Ass),
                (Herz, Zehn),
                (Kreuz, Ass),
                (Karo, Ass),
                (Karo, Zehn),
            ]);
            d.anchors[1] = set(&[(Karo, Acht)]);
            d.anchors[2] = set(&[(Pik, Sieben), (Pik, Dame), (Pik, Neun)]);
            d.skat = set(&[(Pik, Acht)]);
            d.played = vec![c(Pik, Ass), c(Karo, Acht), c(Pik, Sieben)];
            (Pik, Hinterhand)
        }
        // Kreuz, V declarer leads Karo Ass; M discards Pik 8, H plays Karo 7. V
        // holds Ass, 10, König, Dame and 9: only the 8 is unseen. M is void, so
        // the 8 lies with H or in the Skat: possible, not certain.
        78 => {
            d.game = Farbe(Kreuz);
            d.anchors[0] = set(&[
                (Karo, Ass),
                (Karo, Zehn),
                (Karo, Koenig),
                (Karo, Dame),
                (Karo, Neun),
                (Kreuz, Bube),
                (Pik, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Herz, Ass),
            ]);
            d.anchors[1] = set(&[(Pik, Acht)]);
            d.anchors[2] = set(&[(Karo, Sieben), (Karo, Acht)]);
            d.played = vec![c(Karo, Ass), c(Pik, Acht), c(Karo, Sieben)];
            (Karo, Hinterhand)
        }
        // Pik, V declarer leads Karo 7; defender M wins with Karo Ass, H
        // discards Kreuz 8. M holds Ass, 10 and König; Dame, 9 and 8 are
        // unseen. H is void and M's hand is known: V must hold one: certain.
        _ => {
            d.game = Farbe(Pik);
            d.anchors[0] = set(&[
                (Karo, Sieben),
                (Karo, Dame),
                (Karo, Neun),
                (Karo, Acht),
                (Kreuz, Bube),
                (Pik, Bube),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
                (Herz, Zehn),
            ]);
            d.anchors[1] = set(&[
                (Karo, Ass),
                (Karo, Zehn),
                (Karo, Koenig),
                (Herz, Bube),
                (Karo, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Pik, Koenig),
                (Herz, Koenig),
                (Herz, Dame),
            ]);
            d.anchors[2] = set(&[(Kreuz, Acht)]);
            d.played = vec![c(Karo, Sieben), c(Karo, Ass), c(Kreuz, Acht)];
            (Karo, Vorhand)
        }
    };
    d.question = PracticeQuestion::FollowSuit { suit, seat };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use Following::{Absent, Certain, Possible};
    use skat_core::{Rank::*, Seat::*, Suit::*};
    use std::collections::HashMap;

    /// Plain counting over every placement of the unseen cards into the hands
    /// of the two other seats and the Skat, respecting the proven voids: per
    /// other seat, whether some or all placements give it a card of `class`.
    fn enumerate(
        unseen: &[Card],
        sizes: [usize; 3],
        voids: [CardSet; 2],
        class: CardSet,
    ) -> [Following; 2] {
        // State: cards left to place per place (two seats, Skat) and which
        // seats got a class card.
        let mut states: HashMap<([usize; 3], [bool; 2]), u128> = HashMap::new();
        states.insert((sizes, [false; 2]), 1);
        for &card in unseen {
            let mut next = HashMap::new();
            for ((left, got), n) in states {
                for place in 0..3 {
                    if left[place] == 0 || (place < 2 && voids[place].contains(card)) {
                        continue;
                    }
                    let (mut left, mut got) = (left, got);
                    left[place] -= 1;
                    if place < 2 && class.contains(card) {
                        got[place] = true;
                    }
                    *next.entry((left, got)).or_insert(0) += n;
                }
            }
            states = next;
        }
        let total: u128 = states.values().sum();
        assert!(total > 0, "no compatible distribution");
        let mut with = [0u128; 2];
        for ((_, got), n) in &states {
            for seat in 0..2 {
                if got[seat] {
                    with[seat] += n;
                }
            }
        }
        with.map(|n| match n {
            0 => Absent,
            n if n == total => Certain,
            _ => Possible,
        })
    }

    // Independent reference (docs/practice-catalogue.md, follow-suit family):
    // written by hand, then compared with plain counting over every compatible
    // distribution and with the real hidden deals of the anchors.
    #[test]
    fn follow_suit_cases_match_reference_and_enumeration() {
        // (index, id, game, viewer, suit, asked seat, unseen cards of the
        // suit, status of the two seats after the viewer)
        type Row<'a> = (
            u8,
            &'a str,
            GameType,
            Seat,
            Suit,
            Seat,
            &'a [(Suit, Rank)],
            [Following; 2],
        );
        let reference: [Row; 4] = [
            (
                76,
                "follow-suit.intro",
                GameType::Grand,
                Vorhand,
                Kreuz,
                Hinterhand,
                &[(Kreuz, Neun), (Kreuz, Acht)],
                [Possible, Absent],
            ),
            (
                77,
                "follow-suit.changed",
                GameType::Farbe(Herz),
                Vorhand,
                Pik,
                Hinterhand,
                &[(Pik, Dame), (Pik, Neun), (Pik, Acht)],
                [Absent, Certain],
            ),
            (
                78,
                "follow-suit.boundary",
                GameType::Farbe(Kreuz),
                Vorhand,
                Karo,
                Hinterhand,
                &[(Karo, Acht)],
                [Absent, Possible],
            ),
            (
                79,
                "follow-suit.transfer",
                GameType::Farbe(Pik),
                Mittelhand,
                Karo,
                Vorhand,
                &[(Karo, Dame), (Karo, Neun), (Karo, Acht)],
                [Absent, Certain],
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, game, viewer, suit, seat, unseen, status) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::FollowSuit));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!(d.question, PracticeQuestion::FollowSuit { suit, seat });
            assert_eq!(d.game, game);
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (viewer, Phase::Spiel));
            assert!(view.own_skat.is_none(), "{id}: Hand game");
            let PracticeFeedback::FollowSuit(Some(found)) = p.feedback() else {
                panic!("{id}: supported")
            };
            let named: CardSet = unseen.iter().map(|&(s, r)| Card::new(s, r)).collect();
            assert_eq!(found.unseen, named, "{id}");
            let after = [
                Seat::from_index(viewer.index() + 1),
                Seat::from_index(viewer.index() + 2),
            ];
            assert_eq!(found.seats.map(|(s, _)| s), after, "{id}");
            assert_eq!(found.seats.map(|(_, f)| f), status, "{id}");
            let answer = match status[after.iter().position(|s| *s == seat).unwrap()] {
                Absent => FocusAnswer::Absent,
                Possible => FocusAnswer::Possible,
                Certain => FocusAnswer::Certain,
            };
            assert_eq!(focus_expected(&p.feedback()), Some(answer), "{id}");
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            // Every distribution that fits the view, counted independently.
            let class = game.cards_of(Follow::Farbe(suit));
            let played: CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
            let others: Vec<Card> = (CardSet::ALL - played - view.hand).iter().collect();
            let sizes = view.hand_sizes.map(usize::from);
            let voids = view.proven_voids();
            assert_eq!(
                enumerate(
                    &others,
                    [sizes[after[0].index()], sizes[after[1].index()], 2],
                    [voids[after[0].index()], voids[after[1].index()]],
                    class
                ),
                status,
                "{id}: enumeration"
            );

            // Alternate hidden deals with the same view: same prompt, same
            // feedback, and the real hands agree with every proof.
            let mut checked = 0;
            for hidden in 0..300 {
                let Ok(deal) = d.deal(hidden) else { continue };
                let Ok(real) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(real.view(viewer), *view);
                let twin = PracticePosition {
                    view: real.view(viewer),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                assert_eq!(
                    serde_json::to_value(&twin).unwrap(),
                    serde_json::to_value(&p).unwrap()
                );
                for (s, f) in found.seats {
                    let holds = !(deal.hand(s) & class & !played).is_empty();
                    match f {
                        Absent => assert!(!holds, "{id}: {s:?} seed {hidden}"),
                        Certain => assert!(holds, "{id}: {s:?} seed {hidden}"),
                        Possible => {}
                    }
                }
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // The viewer itself, a Trumpf suit and a Skat-owning view have no answer.
        let p = PracticeCase { index: 77 }.position().unwrap();
        for (suit, seat) in [(Pik, Vorhand), (Herz, Hinterhand)] {
            let ask = PracticePosition {
                view: p.view.clone(),
                question: PracticeQuestion::FollowSuit { suit, seat },
            };
            assert_eq!(ask.feedback(), PracticeFeedback::FollowSuit(None));
            assert_eq!(focus_expected(&ask.feedback()), None);
        }
    }
}
