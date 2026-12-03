// SPDX-License-Identifier: EUPL-1.2

//! Reachable-Augen-target family: the seat that is to lead says whether 31, 61
//! or 90 Augen are already reached, still open or out of reach for a named
//! side. The reference answers are written by hand in
//! `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::AugenTarget,
    text_key: "focus-augen-target",
    ids: &[
        "augen-target.intro",
        "augen-target.changed",
        "augen-target.boundary",
        "augen-target.transfer",
    ],
    seed_base: 592,
    fresh: Some((
        "fresh-augen-target",
        crate::practice_deals_ranges::augen_target_position,
    )),
    definition: Some(definition),
};
use skat_analysis::augen_target::{AugenRange, THRESHOLDS, augen_target};

/// Adapter to the shared analysis: the asked side's counting bound, from the
/// permitted view only. None for a threshold other than 31, 61 or 90 and for
/// a position the analysis refuses.
pub(super) fn range(view: &PlayerView, side: TargetSide, threshold: u8) -> Option<AugenRange> {
    THRESHOLDS.contains(&threshold).then_some(())?;
    let target = augen_target(view)?;
    Some(match side {
        TargetSide::Declarer => target.declarer,
        TargetSide::Defenders => target.defenders,
    })
}

/// The four positions. Every case is a Hand game of Vorhand (the Skat stays
/// unknown); the viewer's whole hand and every played card are anchored,
/// everything else comes from the seed and never enters the view. Nobody
/// shows a void, so any two unseen cards can form the Skat.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    let cards =
        |plays: &[(Suit, Rank)]| -> Vec<Card> { plays.iter().map(|&(s, r)| c(s, r)).collect() };
    d.declarer = Seat::Vorhand;
    let (side, threshold) = match index {
        // Grand: V wins four tricks with an Ass each (44 Augen) and leads.
        92 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Kreuz, Ass),
                (Pik, Ass),
                (Herz, Ass),
                (Karo, Ass),
                (Kreuz, Bube),
                (Kreuz, Zehn),
                (Pik, Zehn),
                (Herz, Koenig),
                (Karo, Neun),
                (Herz, Neun),
            ]);
            d.played = cards(&[
                (Kreuz, Ass),
                (Kreuz, Sieben),
                (Kreuz, Acht),
                (Pik, Ass),
                (Pik, Sieben),
                (Pik, Acht),
                (Herz, Ass),
                (Herz, Sieben),
                (Herz, Acht),
                (Karo, Ass),
                (Karo, Sieben),
                (Karo, Acht),
            ]);
            d.anchors[1] = set(&[
                (Kreuz, Sieben),
                (Pik, Sieben),
                (Herz, Sieben),
                (Karo, Sieben),
            ]);
            d.anchors[2] = set(&[(Kreuz, Acht), (Pik, Acht), (Herz, Acht), (Karo, Acht)]);
            (TargetSide::Declarer, 61)
        }
        // Grand: the defenders won three tricks with Ass and 10 (63 Augen),
        // V took the fourth with the Karo Ass (11) and leads.
        93 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Kreuz, Sieben),
                (Pik, Sieben),
                (Herz, Sieben),
                (Karo, Ass),
                (Kreuz, Bube),
                (Pik, Bube),
                (Karo, Zehn),
                (Karo, Koenig),
                (Kreuz, Neun),
                (Pik, Koenig),
            ]);
            d.anchors[1] = set(&[(Kreuz, Ass), (Pik, Ass), (Herz, Ass), (Karo, Sieben)]);
            d.anchors[2] = set(&[(Kreuz, Zehn), (Pik, Zehn), (Herz, Zehn), (Karo, Acht)]);
            d.played = cards(&[
                (Kreuz, Sieben),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Pik, Ass),
                (Pik, Zehn),
                (Pik, Sieben),
                (Herz, Ass),
                (Herz, Zehn),
                (Herz, Sieben),
                (Karo, Sieben),
                (Karo, Acht),
                (Karo, Ass),
            ]);
            (TargetSide::Declarer, 61)
        }
        // Grand: V holds exactly 60 Augen from four tricks (25 + 25 + 10 + 0)
        // and leads; only the unknown Skat can still lift or keep the total.
        94 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Kreuz, Ass),
                (Pik, Ass),
                (Herz, Zehn),
                (Karo, Neun),
                (Karo, Ass),
                (Karo, Bube),
                (Kreuz, Sieben),
                (Pik, Acht),
                (Pik, Dame),
                (Herz, Neun),
            ]);
            d.anchors[1] = set(&[(Kreuz, Zehn), (Pik, Zehn), (Herz, Sieben), (Karo, Sieben)]);
            d.anchors[2] = set(&[(Kreuz, Koenig), (Pik, Koenig), (Herz, Acht), (Karo, Acht)]);
            d.played = cards(&[
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Kreuz, Koenig),
                (Pik, Ass),
                (Pik, Zehn),
                (Pik, Koenig),
                (Herz, Zehn),
                (Herz, Sieben),
                (Herz, Acht),
                (Karo, Neun),
                (Karo, Sieben),
                (Karo, Acht),
            ]);
            (TargetSide::Declarer, 61)
        }
        // Karo, not used elsewhere in the family, and a defender: H leads the
        // third trick after taking the second; the defenders hold 21 + 11.
        _ => {
            d.game = Farbe(Karo);
            d.anchors[0] = set(&[(Pik, Sieben), (Herz, Acht)]);
            d.anchors[1] = set(&[(Pik, Ass), (Herz, Sieben)]);
            d.anchors[2] = set(&[
                (Pik, Zehn),
                (Herz, Ass),
                (Herz, Bube),
                (Karo, Ass),
                (Karo, Neun),
                (Karo, Acht),
                (Kreuz, Koenig),
                (Kreuz, Dame),
                (Kreuz, Sieben),
                (Kreuz, Neun),
            ]);
            d.played = cards(&[
                (Pik, Sieben),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Sieben),
                (Herz, Ass),
                (Herz, Acht),
            ]);
            (TargetSide::Defenders, 31)
        }
    };
    d.question = PracticeQuestion::AugenTarget { side, threshold };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use skat_analysis::augen_target::Settled;
    use skat_core::Seat::*;

    /// Independent enumeration: every pair of unseen cards may be the Skat
    /// (no case shows a void). Per pair the declarer ends with between
    /// `won_d + skat` and `120 - won_f`, the defenders between `won_f` and
    /// `120 - won_d - skat`; the status follows from all pairs together.
    fn enumerate(view: &PlayerView, side: TargetSide, threshold: u8) -> (u8, u8, Settled) {
        let (mut won_d, mut won_f) = (0u8, 0u8);
        for trick in &view.tricks {
            if trick.winner == view.declarer.unwrap() {
                won_d += trick.augen();
            } else {
                won_f += trick.augen();
            }
        }
        let seen: CardSet = view
            .tricks
            .iter()
            .flat_map(|t| t.cards)
            .chain(view.hand.iter())
            .collect();
        let unseen: Vec<Card> = (CardSet::ALL - seen).iter().collect();
        let (mut low, mut high) = (u8::MAX, 0u8);
        let (mut every_low_reaches, mut every_high_misses) = (true, true);
        for (i, a) in unseen.iter().enumerate() {
            for b in &unseen[i + 1..] {
                let skat = a.augen() + b.augen();
                let (lo, hi) = match side {
                    TargetSide::Declarer => (won_d + skat, 120 - won_f),
                    TargetSide::Defenders => (won_f, 120 - won_d - skat),
                };
                low = low.min(lo);
                high = high.max(hi);
                every_low_reaches &= lo >= threshold;
                every_high_misses &= hi < threshold;
            }
        }
        let status = if every_low_reaches {
            Settled::Reached
        } else if every_high_misses {
            Settled::Missed
        } else {
            Settled::Open
        };
        (low, high, status)
    }

    // Independent reference (docs/practice-catalogue.md, Augen target
    // family): written by hand, checked against an enumeration of every
    // compatible Skat and against the real hidden deals of the same anchors.
    #[test]
    fn augen_target_cases_match_reference_enumeration_and_real_deals() {
        // (index, id, viewer, side, threshold, proven, min, max, status)
        let reference = [
            (
                92u8,
                "augen-target.intro",
                Vorhand,
                TargetSide::Declarer,
                61u8,
                44u8,
                44u8,
                120u8,
                Settled::Open,
            ),
            (
                93,
                "augen-target.changed",
                Vorhand,
                TargetSide::Declarer,
                61,
                11,
                11,
                57,
                Settled::Missed,
            ),
            (
                94,
                "augen-target.boundary",
                Vorhand,
                TargetSide::Declarer,
                61,
                60,
                60,
                120,
                Settled::Open,
            ),
            (
                95,
                "augen-target.transfer",
                Hinterhand,
                TargetSide::Defenders,
                31,
                32,
                32,
                120,
                Settled::Reached,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, viewer, side, threshold, proven, min, max, status) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::AugenTarget));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!(
                d.question,
                PracticeQuestion::AugenTarget { side, threshold }
            );
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (viewer, Phase::Spiel));
            assert!(view.own_skat.is_none(), "{id}: Hand game");
            let PracticeFeedback::AugenTarget { range: Some(r), .. } = p.feedback() else {
                panic!("{id}: supported")
            };
            let at = THRESHOLDS.iter().position(|&t| t == threshold).unwrap();
            assert_eq!(
                (r.proven, r.min, r.max, r.settled[at]),
                (proven, min, max, status),
                "{id}"
            );
            assert_eq!(enumerate(view, side, threshold), (min, max, status), "{id}");
            let expected = match status {
                Settled::Reached => FocusAnswer::Certain,
                Settled::Open => FocusAnswer::Possible,
                Settled::Missed => FocusAnswer::Absent,
            };
            assert_eq!(focus_expected(&p.feedback()), Some(expected), "{id}");
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            let (mut checked, mut lowest, mut highest) = (0, u8::MAX, 0);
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
                // The real final Augen of the side lie inside the bound.
                let skat = deal.skat().augen();
                let (lo, hi) = match side {
                    TargetSide::Declarer => (proven + skat, max),
                    TargetSide::Defenders => (proven, max - skat),
                };
                assert!(lo >= min && hi <= max, "{id}: seed {seed}");
                (lowest, highest) = (lowest.min(lo), highest.max(hi));
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            // The two extremes of the Skat both occur among the alternate deals.
            assert_eq!(lowest, min, "{id}");
            assert_eq!(highest, max, "{id}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // A threshold the analysis does not report has no answer.
        let p = PracticeCase { index: 92 }.position().unwrap();
        let ask = PracticePosition {
            view: p.view.clone(),
            question: PracticeQuestion::AugenTarget {
                side: TargetSide::Declarer,
                threshold: 60,
            },
        };
        assert_eq!(
            ask.feedback(),
            PracticeFeedback::AugenTarget {
                side: TargetSide::Declarer,
                threshold: 60,
                range: None
            }
        );
        assert_eq!(focus_expected(&ask.feedback()), None);
    }
}
