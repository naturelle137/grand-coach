// SPDX-License-Identifier: EUPL-1.2

//! Public-reading family: for a named side suit, what the public cards alone
//! prove about whether a named seat can still follow, and which seats' answers
//! the viewer's own cards sharpen. The reference answers are written by hand
//! in `docs/practice-catalogue.md`; feedback reports evidence only.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::PublicReading,
    text_key: "focus-public-reading",
    ids: &[
        "public-reading.intro",
        "public-reading.changed",
        "public-reading.boundary",
        "public-reading.transfer",
    ],
    seed_base: 564,
    fresh: Some((
        "fresh-public-reading",
        crate::practice_deals_public::public_following_position,
    )),
    definition: Some(definition),
};
use serde::{Deserialize, Serialize};
use skat_analysis::public_reading::{Following, public_following, sharpened_by_own_cards};

/// What the public cards prove about a side suit and what the viewer's own
/// cards add. Plain data, from the permitted view only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicEvidence {
    /// The side suit asked about.
    pub suit: Suit,
    /// The seat the question names.
    pub seat: Seat,
    /// Cards of the suit not yet played.
    pub unplayed: CardSet,
    /// Per seat (by seat index): what public cards alone settle.
    pub public: [Following; 3],
    /// Per seat (by seat index): what the viewer's own cards settle.
    pub private: [Following; 3],
    /// Per seat: whether the own cards change the public answer.
    pub sharpened: [bool; 3],
}

impl PublicEvidence {
    /// The answer to the question: the named seat's public status.
    pub fn answer(&self) -> Following {
        self.public[self.seat.index()]
    }
}

/// Adapter to the shared analysis; None for a suit or position it refuses.
pub(super) fn evidence(view: &PlayerView, suit: Suit, seat: Seat) -> Option<PublicEvidence> {
    let public = public_following(view, suit)?;
    let sharper = sharpened_by_own_cards(view, suit)?;
    Some(PublicEvidence {
        suit,
        seat,
        unplayed: public.unplayed,
        public: public.seats,
        private: sharper.private,
        sharpened: sharper.sharpened,
    })
}

/// The four positions, all Hand games (the Skat is unseen for every seat). The
/// leading seat's hand is anchored; every unplayed card of the asked suit is
/// anchored too, so a hidden completion never breaks a shown void.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    let (suit, seat) = match index {
        // Grand, V declarer leads Pik Ass; M discards Karo 8, H plays Pik 8.
        // M is publicly void in Pik; V's Pik 10, Queen and 9 leave only the
        // König and the 7 unseen, which fit the Skat: only V itself is sharpened.
        64 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Pik, Ass),
                (Pik, Zehn),
                (Pik, Neun),
                (Pik, Dame),
                (Kreuz, Bube),
                (Herz, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Herz, Ass),
                (Herz, Zehn),
            ]);
            d.anchors[1] = set(&[(Karo, Acht)]);
            d.anchors[2] = set(&[(Pik, Acht), (Pik, Sieben)]);
            d.skat = set(&[(Pik, Koenig)]);
            d.played = vec![c(Pik, Ass), c(Karo, Acht), c(Pik, Acht)];
            (Pik, Mittelhand)
        }
        // Herz, V declarer leads Karo Ass; M discards Pik 8, H plays Karo 7.
        // H may or may not hold the unseen Karo 10 and 8: public and own
        // cards agree for H.
        65 => {
            d.game = Farbe(Herz);
            d.anchors[0] = set(&[
                (Karo, Ass),
                (Karo, Koenig),
                (Karo, Dame),
                (Karo, Neun),
                (Kreuz, Bube),
                (Pik, Bube),
                (Herz, Ass),
                (Herz, Zehn),
                (Kreuz, Ass),
                (Pik, Ass),
            ]);
            d.anchors[1] = set(&[(Pik, Acht)]);
            d.anchors[2] = set(&[(Karo, Sieben), (Karo, Zehn)]);
            d.skat = set(&[(Karo, Acht)]);
            d.played = vec![c(Karo, Ass), c(Pik, Acht), c(Karo, Sieben)];
            (Karo, Hinterhand)
        }
        // Kreuz, V declarer leads Pik Ass; M plays Pik König, H Pik 7. V holds
        // the four unplayed Pik: only V's own hand settles M's answer.
        66 => {
            d.game = Farbe(Kreuz);
            d.anchors[0] = set(&[
                (Pik, Ass),
                (Pik, Zehn),
                (Pik, Dame),
                (Pik, Neun),
                (Pik, Acht),
                (Kreuz, Bube),
                (Herz, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Herz, Ass),
            ]);
            d.anchors[1] = set(&[(Pik, Koenig)]);
            d.anchors[2] = set(&[(Pik, Sieben)]);
            d.played = vec![c(Pik, Ass), c(Pik, Koenig), c(Pik, Sieben)];
            (Pik, Mittelhand)
        }
        // Pik, V declarer leads Karo 7; defender M wins with Karo Ass, H
        // discards Kreuz 8 and is publicly void in Karo. M holds the other
        // Karo, which settles V for M alone.
        _ => {
            d.game = Farbe(Pik);
            d.anchors[0] = set(&[(Karo, Sieben)]);
            d.anchors[1] = set(&[
                (Karo, Ass),
                (Karo, Zehn),
                (Karo, Koenig),
                (Karo, Dame),
                (Karo, Neun),
                (Karo, Acht),
                (Herz, Bube),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
            ]);
            d.anchors[2] = set(&[(Kreuz, Acht)]);
            d.played = vec![c(Karo, Sieben), c(Karo, Ass), c(Kreuz, Acht)];
            (Karo, Hinterhand)
        }
    };
    d.question = PracticeQuestion::PublicReading { suit, seat };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use Following::{Absent, Certain, Possible};
    use skat_core::{Rank::*, Seat::*, Suit::*};
    use std::collections::HashMap;

    /// Plain counting over every placement of `unseen` into hands of the given
    /// sizes (V, M, H, Skat) that respects the voids: per seat, whether some or
    /// all placements give it a card of `class`. `own` is a seat whose hand is
    /// fixed and already removed from `unseen`.
    fn enumerate(
        unseen: &[Card],
        sizes: [usize; 4],
        voids: [CardSet; 3],
        class: CardSet,
        own: Option<(usize, bool)>,
    ) -> [Following; 3] {
        // State: cards left to place per place, and which seats got a class card.
        let mut states: HashMap<([usize; 4], [bool; 3]), u128> = HashMap::new();
        states.insert((sizes, [false; 3]), 1);
        for &card in unseen {
            let mut next = HashMap::new();
            for ((left, got), n) in states {
                for place in 0..4 {
                    if left[place] == 0 || (place < 3 && voids[place].contains(card)) {
                        continue;
                    }
                    let (mut left, mut got) = (left, got);
                    left[place] -= 1;
                    if place < 3 && class.contains(card) {
                        got[place] = true;
                    }
                    *next.entry((left, got)).or_insert(0) += n;
                }
            }
            states = next;
        }
        let total: u128 = states.values().sum();
        assert!(total > 0, "no compatible distribution");
        let mut with = [0u128; 3];
        for ((_, got), n) in &states {
            for seat in 0..3 {
                if got[seat] {
                    with[seat] += n;
                }
            }
        }
        let mut out = with.map(|n| match n {
            0 => Absent,
            n if n == total => Certain,
            _ => Possible,
        });
        if let Some((seat, holds)) = own {
            out[seat] = if holds { Certain } else { Absent };
        }
        out
    }

    // Independent reference (docs/practice-catalogue.md, public-reading
    // family): written by hand, then compared with plain counting over every
    // compatible distribution and with the real hidden deals of the anchors.
    #[test]
    fn public_reading_cases_match_reference_and_enumeration() {
        use Following::*;
        // (index, id, game, viewer, suit, asked seat, unplayed cards of the
        // suit, public answers V M H, answers from the own cards V M H)
        type Row<'a> = (
            u8,
            &'a str,
            GameType,
            Seat,
            Suit,
            Seat,
            &'a [(Suit, Rank)],
            [Following; 3],
            [Following; 3],
        );
        let reference: [Row; 4] = [
            (
                64,
                "public-reading.intro",
                GameType::Grand,
                Vorhand,
                Pik,
                Mittelhand,
                &[
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Pik, Neun),
                    (Pik, Sieben),
                ],
                [Possible, Absent, Possible],
                [Certain, Absent, Possible],
            ),
            (
                65,
                "public-reading.changed",
                GameType::Farbe(Herz),
                Vorhand,
                Karo,
                Hinterhand,
                &[
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Karo, Dame),
                    (Karo, Neun),
                    (Karo, Acht),
                ],
                [Possible, Absent, Possible],
                [Certain, Absent, Possible],
            ),
            (
                66,
                "public-reading.boundary",
                GameType::Farbe(Kreuz),
                Vorhand,
                Pik,
                Mittelhand,
                &[(Pik, Zehn), (Pik, Dame), (Pik, Neun), (Pik, Acht)],
                [Possible, Possible, Possible],
                [Certain, Absent, Absent],
            ),
            (
                67,
                "public-reading.transfer",
                GameType::Farbe(Pik),
                Mittelhand,
                Karo,
                Hinterhand,
                &[
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Karo, Dame),
                    (Karo, Neun),
                    (Karo, Acht),
                ],
                [Possible, Possible, Absent],
                [Absent, Certain, Absent],
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, game, viewer, suit, seat, unplayed, public, private) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::PublicReading));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!(d.question, PracticeQuestion::PublicReading { suit, seat });
            assert_eq!(d.game, game);
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (viewer, Phase::Spiel));
            assert!(view.own_skat.is_none(), "{id}: Hand game");
            let PracticeFeedback::PublicReading(Some(found)) = p.feedback() else {
                panic!("{id}: supported")
            };
            // The unplayed cards of the suit, as named by hand.
            let named: CardSet = unplayed.iter().map(|&(s, r)| Card::new(s, r)).collect();
            assert_eq!(found.unplayed, named, "{id}");
            assert_eq!(found.public, public, "{id}");
            assert_eq!(found.private, private, "{id}");
            assert_eq!(
                found.sharpened,
                [0, 1, 2].map(|i| public[i] != private[i]),
                "{id}"
            );
            let answer = match public[seat.index()] {
                Absent => FocusAnswer::Absent,
                Possible => FocusAnswer::Possible,
                Certain => FocusAnswer::Certain,
            };
            assert_eq!(focus_expected(&p.feedback()), Some(answer), "{id}");
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            // Every distribution that fits the view, counted independently.
            let played: CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
            let class = game.cards_of(Follow::Farbe(suit));
            let sizes = view.hand_sizes.map(usize::from);
            let all: Vec<Card> = (CardSet::ALL - played).iter().collect();
            let voids = view.proven_voids();
            assert_eq!(
                enumerate(&all, [sizes[0], sizes[1], sizes[2], 2], voids, class, None),
                public,
                "{id}: public"
            );
            let mine = viewer.index();
            let others: Vec<Card> = all
                .iter()
                .copied()
                .filter(|c| !view.hand.contains(*c))
                .collect();
            let mut own_sizes = [sizes[0], sizes[1], sizes[2], 2];
            own_sizes[mine] = 0;
            assert_eq!(
                enumerate(
                    &others,
                    own_sizes,
                    voids,
                    class,
                    Some((mine, !(view.hand & class).is_empty()))
                ),
                private,
                "{id}: own cards"
            );

            // Alternate hidden deals with the same view: same prompt, same
            // feedback, and the real hands agree with every proof.
            let mut checked = 0;
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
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
                for s in Seat::ALL {
                    let holds = !(deal.hand(s) & class & !played).is_empty();
                    match (found.public[s.index()], found.private[s.index()]) {
                        (Absent, _) | (_, Absent) => assert!(!holds, "{id}: {s:?} seed {seed}"),
                        (Certain, _) | (_, Certain)
                            if s == viewer || found.public[s.index()] == Certain =>
                        {
                            assert!(holds, "{id}: {s:?} seed {seed}")
                        }
                        _ => {}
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
        // Not a lead, or a Trumpf suit, has no public reading.
        let p = PracticeCase { index: 65 }.position().unwrap();
        let ask = PracticePosition {
            view: p.view.clone(),
            question: PracticeQuestion::PublicReading {
                suit: Herz,
                seat: Mittelhand,
            },
        };
        assert_eq!(ask.feedback(), PracticeFeedback::PublicReading(None));
        assert_eq!(focus_expected(&ask.feedback()), None);
    }
}
