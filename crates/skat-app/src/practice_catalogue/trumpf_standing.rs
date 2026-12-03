// SPDX-License-Identifier: EUPL-1.2

//! Higher-Trumpf-still-out family: the leading declarer names an own Trumpf and
//! counts the higher Trumpf that can still be in the other two hands. The
//! reference answers are written by hand in `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::TrumpfStanding,
    text_key: "focus-trumpf-standing",
    ids: &[
        "trumpf-standing.intro",
        "trumpf-standing.changed",
        "trumpf-standing.boundary",
        "trumpf-standing.transfer",
    ],
    seed_base: 552,
    fresh: Some((
        "fresh-trumpf-standing",
        crate::practice_deals_trumpf::trump_standing_position,
    )),
    definition: Some(definition),
};
use skat_analysis::standing::Standing;
use skat_analysis::trump_standing::outstanding_higher_trump;

/// Adapter to the shared analysis: the exact bounds for the named own Trumpf,
/// from the permitted view only. None for a card or position it refuses.
pub(super) fn standing(view: &PlayerView, action: Action) -> Option<Standing> {
    match action {
        Action::Play(card) => outstanding_higher_trump(view, card),
        _ => None,
    }
}

/// The four positions: the declarer leads and names one own Trumpf. Only the
/// declarer's hand and the cards the prefix needs are anchored; everything else
/// comes from the seed and never enters the view.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    // The declarer takes the Skat and discards `skat` (a known own Skat).
    let take = |declarer: Seat, game: GameType, skat: CardSet, plays: &[Card]| {
        let mut actions = match declarer {
            Vorhand => vec![Action::Pass, Action::Pass, Action::Bid(18)],
            Mittelhand => vec![Action::Bid(18), Action::Pass, Action::Pass],
            Hinterhand => vec![Action::Pass, Action::Bid(18), Action::Pass],
        };
        actions.extend([
            Action::TakeSkat,
            Action::Discard(skat),
            Action::Announce(Announcement::plain(game)),
        ]);
        actions.extend(plays.iter().copied().map(Action::Play));
        actions
    };
    let card = match index {
        // Grand, V declarer discards Kreuz 7 and Pik 7 and leads. Own Herz
        // Bube; the Kreuz and Pik Bube are higher and unseen.
        52 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Herz, Bube),
                (Karo, Bube),
                (Kreuz, Ass),
                (Kreuz, Koenig),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
                (Herz, Zehn),
                (Karo, Ass),
                (Karo, Koenig),
            ]);
            d.skat = set(&[(Kreuz, Sieben), (Pik, Sieben)]);
            d.preplay = Some(take(Vorhand, Grand, d.skat, &[]));
            c(Herz, Bube)
        }
        // Herz, V declarer discards Karo 7 and Pik 7. V wins the first trick
        // with the Kreuz Bube over the Karo and Pik Bube. Own Herz 10; of the
        // higher Trumpf only the Herz Bube is still unseen.
        53 => {
            d.game = Farbe(Herz);
            d.anchors[0] = set(&[
                (Kreuz, Bube),
                (Herz, Ass),
                (Herz, Zehn),
                (Herz, Koenig),
                (Karo, Ass),
                (Karo, Zehn),
                (Pik, Ass),
                (Pik, Koenig),
                (Kreuz, Ass),
                (Kreuz, Zehn),
            ]);
            d.anchors[1] = set(&[(Karo, Bube)]);
            d.anchors[2] = set(&[(Pik, Bube)]);
            d.skat = set(&[(Karo, Sieben), (Pik, Sieben)]);
            d.preplay = Some(take(
                Vorhand,
                Farbe(Herz),
                d.skat,
                &[c(Kreuz, Bube), c(Karo, Bube), c(Pik, Bube)],
            ));
            c(Herz, Zehn)
        }
        // Grand Hand game of V, no Skat seen: only the Kreuz Bube is above the
        // own Pik Bube, and it may be in the other hands or in the Skat.
        54 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Pik, Bube),
                (Herz, Bube),
                (Karo, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Kreuz, Koenig),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
                (Herz, Zehn),
            ]);
            c(Pik, Bube)
        }
        // Pik, H declarer discards Herz 7 and Herz 8. V leads Karo 7, M plays
        // Karo 8, H (void in Karo) takes the trick with Pik 9. H leads the Pik
        // 10 and holds the Pik Ass and the Kreuz Bube: the Pik, Herz and Karo
        // Bube are higher and unseen.
        _ => {
            d.declarer = Hinterhand;
            d.game = Farbe(Pik);
            d.anchors[0] = set(&[(Karo, Sieben)]);
            d.anchors[1] = set(&[(Karo, Acht)]);
            d.anchors[2] = set(&[
                (Kreuz, Bube),
                (Pik, Ass),
                (Pik, Zehn),
                (Pik, Neun),
                (Herz, Ass),
                (Herz, Zehn),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Herz, Koenig),
                (Pik, Koenig),
            ]);
            d.skat = set(&[(Herz, Sieben), (Herz, Acht)]);
            d.preplay = Some(take(
                Hinterhand,
                Farbe(Pik),
                d.skat,
                &[c(Karo, Sieben), c(Karo, Acht), c(Pik, Neun)],
            ));
            c(Pik, Zehn)
        }
    };
    d.question = PracticeQuestion::TrumpfStanding {
        action: Action::Play(card),
    };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use skat_core::{Rank::*, Seat::*, Suit::*};

    /// Trumpf above `card`, written out by hand from the ISkO order (Buben
    /// Kreuz, Pik, Herz, Karo, then the trump suit Ass, 10, König, Dame, 9, 8,
    /// 7 in Farbspiel; Grand has only the Buben).
    fn above(game: GameType, card: Card) -> Vec<Card> {
        let mut ladder: Vec<Card> = [Suit::Kreuz, Suit::Pik, Suit::Herz, Suit::Karo]
            .into_iter()
            .map(|s| Card::new(s, Rank::Bube))
            .collect();
        if let GameType::Farbe(trump) = game {
            ladder.extend(
                [
                    Rank::Ass,
                    Rank::Zehn,
                    Rank::Koenig,
                    Rank::Dame,
                    Rank::Neun,
                    Rank::Acht,
                    Rank::Sieben,
                ]
                .into_iter()
                .map(|r| Card::new(trump, r)),
            );
        }
        let at = ladder.iter().position(|&l| l == card).unwrap();
        ladder[..at].to_vec()
    }

    // Independent reference (docs/practice-catalogue.md, Trumpf standing
    // family): written by hand and checked against the real hidden deals that
    // complete the same anchors; the count in the two other hands is read from
    // those real hands, the played cards removed.
    #[test]
    fn trumpf_standing_cases_match_reference_and_real_deals() {
        // (index, id, declarer, game, card, answer, fewest, may be in the Skat)
        let reference = [
            (
                52u8,
                "trumpf-standing.intro",
                Vorhand,
                GameType::Grand,
                Card::new(Herz, Bube),
                2u8,
                2u8,
                false,
            ),
            (
                53,
                "trumpf-standing.changed",
                Vorhand,
                GameType::Farbe(Herz),
                Card::new(Herz, Zehn),
                1,
                1,
                false,
            ),
            (
                54,
                "trumpf-standing.boundary",
                Vorhand,
                GameType::Grand,
                Card::new(Pik, Bube),
                1,
                0,
                true,
            ),
            (
                55,
                "trumpf-standing.transfer",
                Hinterhand,
                GameType::Farbe(Pik),
                Card::new(Pik, Zehn),
                3,
                3,
                false,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, declarer, game, card, answer, fewest, in_skat) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::TrumpfStanding));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::TrumpfStanding { action });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (declarer, Phase::Spiel));
            assert_eq!(view.own_skat.is_none(), in_skat, "{id}");
            let PracticeFeedback::TrumpfStanding(Some(found)) = p.feedback() else {
                panic!("{id}: supported")
            };
            assert_eq!((found.max, found.min), (answer, fewest), "{id}");
            assert_eq!(
                focus_expected(&p.feedback()),
                Some(FocusAnswer::Count(answer))
            );
            assert!(p.accepted_observations().is_empty(), "{id}: no step");
            let named = above(game, card);

            let (mut checked, mut lowest, mut highest) = (0, u8::MAX, 0);
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(real) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(real.view(declarer), *view);
                let twin = PracticePosition {
                    view: real.view(declarer),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                let played: Vec<Card> = view.tricks.iter().flat_map(|t| t.cards).collect();
                let others = Seat::ALL.into_iter().filter(|&s| s != declarer);
                let out = others
                    .flat_map(|s| deal.hand(s))
                    .filter(|c| named.contains(c) && !played.contains(c))
                    .count() as u8;
                assert!(out <= answer && out >= fewest, "{id}: seed {seed}");
                (lowest, highest) = (lowest.min(out), highest.max(out));
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            // Every count the hands can show occurs among the alternate deals.
            assert_eq!((lowest, highest), (fewest, answer), "{id}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // No Trumpf of the hand, a side card or no card has no standing.
        let p = PracticeCase { index: 54 }.position().unwrap();
        for action in [
            Action::Pass,
            Action::Play(Card::new(Kreuz, Ass)),
            Action::Play(Card::new(Karo, Ass)),
        ] {
            let ask = PracticePosition {
                view: p.view.clone(),
                question: PracticeQuestion::TrumpfStanding { action },
            };
            assert_eq!(ask.feedback(), PracticeFeedback::TrumpfStanding(None));
            assert_eq!(focus_expected(&ask.feedback()), None);
        }
    }
}
