// SPDX-License-Identifier: EUPL-1.2

//! Trumpf range family (#610): for the leading defender, the smallest or
//! largest number of Trumpf the declarer or the partner can hold, from
//! `skat_analysis::mechanism::declarer_trumpf` and
//! `skat_analysis::partner_trumpf::partner_trumpf`. Cases 84..=87; the
//! reference answers are written by hand in `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::TrumpfRange,
    text_key: "focus-trumpf-range",
    ids: &[
        "trumpf-range.intro",
        "trumpf-range.changed",
        "trumpf-range.boundary",
        "trumpf-range.transfer",
    ],
    seed_base: 584,
    fresh: Some((
        "fresh-trumpf-range",
        crate::practice_deals_ranges::trumpf_range_position,
    )),
    definition: Some(|i, d| PracticeCase { index: i }.trumpf_range_definition(d)),
};
use skat_analysis::mechanism::declarer_trumpf;
use skat_analysis::partner_trumpf::partner_trumpf;

/// Whose Trumpf is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RangeSeat {
    /// The declarer.
    Declarer,
    /// The other defender.
    Partner,
}

/// Which end of the range is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RangeBound {
    /// The fewest Trumpf in any compatible distribution.
    Smallest,
    /// The most Trumpf in any compatible distribution.
    Largest,
}

/// The exact range and the public Trumpf evidence behind it: only what the
/// acting seat's permitted view shows, never a hidden hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrumpfEvidence {
    /// The seat the range belongs to.
    pub seat: Seat,
    /// Fewest Trumpf that seat can hold.
    pub min: u8,
    /// Most Trumpf that seat can hold.
    pub max: u8,
    /// Trumpf in the acting seat's own hand.
    pub own: u8,
    /// Trumpf already played.
    pub played: u8,
    /// Trumpf not seen: in the two other hands or the unknown Skat.
    pub unseen: u8,
    /// Seats (by `Seat::index`) that publicly showed no Trumpf.
    pub void: [bool; 3],
}

impl RangeBound {
    /// The asked end of `evidence`.
    pub fn count(self, evidence: &TrumpfEvidence) -> u8 {
        match self {
            Self::Smallest => evidence.min,
            Self::Largest => evidence.max,
        }
    }
}

impl TrumpfEvidence {
    /// The range of `seat` in the role `whose`, or None when the view is not a
    /// defender's lead of an empty trick in a Farbspiel or Grand or `seat`
    /// does not hold that role.
    pub(crate) fn of(view: &PlayerView, whose: RangeSeat, seat: Seat) -> Option<Self> {
        let declarer = view.declarer?;
        let (min, max) = match whose {
            RangeSeat::Declarer if seat == declarer => {
                let r = declarer_trumpf(view)?;
                (r.min, r.max)
            }
            RangeSeat::Partner if seat != declarer && seat != view.seat => {
                let r = partner_trumpf(view)?;
                (r.min, r.max)
            }
            _ => return None,
        };
        let k = Knowledge::from_view(view);
        let sets = k.trumpf_sets()?;
        Some(Self {
            seat,
            min,
            max,
            own: sets.own.len() as u8,
            played: sets.played.len() as u8,
            unseen: sets.unseen.len() as u8,
            void: Seat::ALL.map(|s| s != view.seat && (sets.total - k.voids[s.index()]).is_empty()),
        })
    }
}

impl PracticeCase {
    /// Positions where a defender leads. Hands the reference needs are
    /// anchored; the rest comes from the seed and never enters the view.
    pub(super) fn trumpf_range_definition(self, mut d: Definition) -> Definition {
        use GameType::Farbe;
        use Rank::*;
        use Seat::*;
        use Suit::*;
        let c = Card::new;
        let set =
            |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
        let (whose, seat, bound) = match self.index {
            // Herz, declarer H. V holds five Trumpf, so six are unseen; all of
            // them can be with the declarer.
            84 => {
                d.declarer = Hinterhand;
                d.game = Farbe(Herz);
                d.anchors[0] = set(&[
                    (Kreuz, Bube),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Dame),
                    (Herz, Sieben),
                    (Kreuz, Ass),
                    (Kreuz, Acht),
                    (Pik, Ass),
                    (Pik, Neun),
                    (Karo, Zehn),
                ]);
                (RangeSeat::Declarer, Hinterhand, RangeBound::Largest)
            }
            // Karo, declarer M. Six tricks, V won all and leads again: 7
            // Trumpf unseen, M and H hold four cards each and the Skat two.
            85 => {
                d.declarer = Mittelhand;
                d.game = Farbe(Karo);
                d.anchors[0] = set(&[
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Herz, Ass),
                    (Kreuz, Bube),
                    (Karo, Ass),
                    (Kreuz, Koenig),
                    (Pik, Koenig),
                    (Herz, Zehn),
                ]);
                d.anchors[1] = set(&[
                    (Kreuz, Sieben),
                    (Kreuz, Neun),
                    (Pik, Sieben),
                    (Pik, Neun),
                    (Herz, Sieben),
                    (Karo, Acht),
                ]);
                d.anchors[2] = set(&[
                    (Kreuz, Acht),
                    (Kreuz, Dame),
                    (Pik, Acht),
                    (Pik, Dame),
                    (Herz, Acht),
                    (Karo, Sieben),
                ]);
                d.played = vec![
                    c(Kreuz, Ass),
                    c(Kreuz, Sieben),
                    c(Kreuz, Acht),
                    c(Kreuz, Zehn),
                    c(Kreuz, Neun),
                    c(Kreuz, Dame),
                    c(Pik, Ass),
                    c(Pik, Sieben),
                    c(Pik, Acht),
                    c(Pik, Zehn),
                    c(Pik, Neun),
                    c(Pik, Dame),
                    c(Herz, Ass),
                    c(Herz, Sieben),
                    c(Herz, Acht),
                    c(Kreuz, Bube),
                    c(Karo, Acht),
                    c(Karo, Sieben),
                ];
                (RangeSeat::Partner, Hinterhand, RangeBound::Smallest)
            }
            // Kreuz, declarer M. V leads the Kreuz Bube; H plays Pik 7 and so
            // shows no Trumpf. Six Trumpf are unseen: only M or the Skat can
            // hold them.
            86 => {
                d.declarer = Mittelhand;
                d.game = Farbe(Kreuz);
                d.anchors[0] = set(&[
                    (Kreuz, Bube),
                    (Karo, Bube),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Ass),
                    (Pik, Neun),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Karo, Ass),
                    (Karo, Acht),
                ]);
                d.anchors[1] = set(&[(Kreuz, Sieben)]);
                d.anchors[2] = set(&[
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Pik, Dame),
                    (Pik, Koenig),
                    (Herz, Sieben),
                    (Herz, Koenig),
                    (Herz, Dame),
                    (Karo, Sieben),
                    (Karo, Neun),
                    (Karo, Koenig),
                ]);
                d.played = vec![c(Kreuz, Bube), c(Kreuz, Sieben), c(Pik, Sieben)];
                (RangeSeat::Declarer, Mittelhand, RangeBound::Smallest)
            }
            // Pik, declarer V. M wins the first trick without Trumpf and leads:
            // all 11 Trumpf are unseen, but H holds only nine cards.
            _ => {
                d.declarer = Vorhand;
                d.game = Farbe(Pik);
                d.anchors[0] = set(&[(Kreuz, Sieben)]);
                d.anchors[1] = set(&[
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Karo, Dame),
                ]);
                d.anchors[2] = set(&[(Kreuz, Acht)]);
                d.played = vec![c(Kreuz, Sieben), c(Kreuz, Ass), c(Kreuz, Acht)];
                (RangeSeat::Partner, Hinterhand, RangeBound::Largest)
            }
        };
        d.question = PracticeQuestion::TrumpfRange { whose, seat, bound };
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FocusAnswer;
    use skat_core::Seat::*;
    use std::collections::HashSet;

    /// Independent reference: every way to deal the unseen cards to the
    /// declarer's hand, the partner's hand and the two-card Skat, with a
    /// Trumpf-void seat receiving no Trumpf. Returns the fewest and most
    /// Trumpf `seat` can hold. Counts reachable (cards, Trumpf) states card by
    /// card; it shares no code with `skat-analysis`.
    fn enumerate(
        unseen: &[bool],
        sizes: [u8; 2],
        trumpf_void: [bool; 2],
        asked: usize,
    ) -> (u8, u8) {
        type State = (u8, u8, u8, u8);
        let mut states: HashSet<State> = HashSet::from([(0, 0, 0, 0)]);
        for &trumpf in unseen {
            let mut next = HashSet::new();
            for &(nd, np, td, tp) in &states {
                let t = u8::from(trumpf);
                if nd < sizes[0] && !(trumpf && trumpf_void[0]) {
                    next.insert((nd + 1, np, td + t, tp));
                }
                if np < sizes[1] && !(trumpf && trumpf_void[1]) {
                    next.insert((nd, np + 1, td, tp + t));
                }
                // The rest goes to the Skat; its size is checked at the end.
                next.insert((nd, np, td, tp));
            }
            states = next;
        }
        let skat = unseen.len() as u8 - sizes[0] - sizes[1];
        assert_eq!(skat, 2);
        let counts: Vec<u8> = states
            .iter()
            .filter(|s| s.0 == sizes[0] && s.1 == sizes[1])
            .map(|s| if asked == 0 { s.2 } else { s.3 })
            .collect();
        (*counts.iter().min().unwrap(), *counts.iter().max().unwrap())
    }

    // Hand-written reference answers (docs/practice-catalogue.md, Trumpf range
    // family), checked against the enumeration above and against the real
    // hidden deals that complete the same anchors.
    #[test]
    fn trumpf_range_cases_match_reference_and_real_deals() {
        use RangeBound::*;
        use RangeSeat::*;
        // (index, id, acting, declarer, partner, whose, seat, bound, answer,
        //  hand sizes [declarer, partner], Trumpf-void [declarer, partner],
        //  hand-written (own, played, unseen))
        #[allow(clippy::type_complexity)]
        let reference: [(
            u8,
            &str,
            Seat,
            Seat,
            Seat,
            RangeSeat,
            RangeBound,
            u8,
            [u8; 2],
            [bool; 2],
            (u8, u8, u8),
        ); 4] = [
            (
                84,
                "trumpf-range.intro",
                Vorhand,
                Hinterhand,
                Mittelhand,
                Declarer,
                Largest,
                6,
                [10, 10],
                [false; 2],
                (5, 0, 6),
            ),
            (
                85,
                "trumpf-range.changed",
                Vorhand,
                Mittelhand,
                Hinterhand,
                Partner,
                Smallest,
                1,
                [4, 4],
                [false; 2],
                (1, 3, 7),
            ),
            (
                86,
                "trumpf-range.boundary",
                Vorhand,
                Mittelhand,
                Hinterhand,
                Declarer,
                Smallest,
                4,
                [9, 9],
                [false, true],
                (3, 2, 6),
            ),
            (
                87,
                "trumpf-range.transfer",
                Mittelhand,
                Vorhand,
                Hinterhand,
                Partner,
                Largest,
                9,
                [9, 9],
                [false; 2],
                (0, 0, 11),
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, acting, declarer, partner, whose, bound, answer, sizes, voids, counts) in
            reference
        {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::TrumpfRange));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let seat = if whose == Declarer { declarer } else { partner };
            assert_eq!(
                d.question,
                PracticeQuestion::TrumpfRange { whose, seat, bound }
            );
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!(
                (view.seat, view.phase, view.declarer),
                (acting, Phase::Spiel, Some(declarer))
            );
            assert!(view.current_trick.is_empty());
            assert_eq!(view.own_skat, None);
            let PracticeFeedback::TrumpfRange {
                evidence: Some(e), ..
            } = p.feedback()
            else {
                panic!("{id}: supported")
            };
            assert_eq!(bound.count(&e), answer, "{id}");
            assert_eq!((e.own, e.played, e.unseen), counts, "{id}");
            assert_eq!(e.void, Seat::ALL.map(|s| s == partner && voids[1]), "{id}");
            assert_eq!(
                crate::focus_expected(&p.feedback()),
                Some(FocusAnswer::Count(answer))
            );
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            // The enumeration of compatible distributions of the unseen cards.
            let game = view.contract.unwrap().game;
            let k = Knowledge::from_view(view);
            let unseen: Vec<bool> = k.unseen().iter().map(|c| game.is_trump(c)).collect();
            let asked = usize::from(whose == Partner);
            let range = enumerate(&unseen, sizes, voids, asked);
            assert_eq!(range, (e.min, e.max), "{id}");
            assert_eq!(
                bound.count(&e),
                if bound == Smallest { range.0 } else { range.1 }
            );

            let mut checked = 0;
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(real) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(real.view(acting), *view);
                let twin = PracticePosition {
                    view: real.view(acting),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                for (who, seat) in [(0, declarer), (1, partner)] {
                    let held = ((deal.hand(seat) - k.played) & game.trumps()).len() as u8;
                    let (lo, hi) = enumerate(&unseen, sizes, voids, who);
                    assert!((lo..=hi).contains(&held), "{id}: seed {seed}");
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
        // Both seats and both ends are asked across the family.
        // A seat that does not hold the named role has no range.
        let p = PracticeCase { index: 84 }.position().unwrap();
        for (whose, seat) in [
            (Declarer, Vorhand),
            (Declarer, Mittelhand),
            (Partner, Hinterhand),
            (Partner, Vorhand),
        ] {
            let q = PracticePosition {
                view: p.view.clone(),
                question: PracticeQuestion::TrumpfRange {
                    whose,
                    seat,
                    bound: Smallest,
                },
            };
            assert_eq!(
                q.feedback(),
                PracticeFeedback::TrumpfRange {
                    whose,
                    bound: Smallest,
                    evidence: None
                }
            );
        }
    }
}
