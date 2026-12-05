// SPDX-License-Identifier: EUPL-1.2

//! Null defender family: a defender of a non-Ouvert Null game, playing before
//! the declarer, names a legal card and judges whether the declarer can still
//! stay under (possible, certain or absent). The reference answers are written
//! by hand in `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::NullDefender,
    text_key: "focus-null-defender",
    ids: &[
        "null-defender.intro",
        "null-defender.changed",
        "null-defender.boundary",
        "null-defender.transfer",
    ],
    seed_base: 560,
    fresh: Some((
        "fresh-null-defender",
        crate::practice_deals_null_more::null_stay_under_position,
    )),
    definition: Some(definition),
};
use skat_analysis::mechanism::null_stay_under;

/// Adapter to the shared analysis: the declarer's ability to stay under after
/// the named card, from the permitted view only. None for a card, game or
/// position it refuses.
pub(super) fn stay(view: &PlayerView, action: Action) -> Option<NullStayUnder> {
    match action {
        Action::Play(card) => null_stay_under(view, card),
        _ => None,
    }
}

/// What the observation step may name: the seat order, the own cards of the
/// led suit, the led suit's cards on the table and the cards that prove a void.
/// Exactly the evidence the exact analysis uses; empty where it refuses.
pub(super) fn observations(p: &PracticePosition, card: Card) -> Vec<Observation> {
    let v = &p.view;
    let Some(game) = v.contract.map(|c| c.game) else {
        return Vec::new();
    };
    if null_stay_under(v, card).is_none() {
        return Vec::new();
    }
    let class = game.follow(card);
    let mut found = vec![Observation::SeatOrder];
    if !(v.hand & game.cards_of(class)).is_empty() {
        found.push(Observation::OwnHand);
    }
    found.extend(
        p.table_cards()
            .into_iter()
            .filter(|c| game.follow(*c) == class)
            .map(Observation::Card),
    );
    found.extend(p.void_evidence(class, [true; 3]));
    found
}

/// The four positions of the family (Null Hand, the Skat stays unknown). Only
/// the cards the question needs are anchored; the rest comes from the seed and
/// never enters the view.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    d.game = GameType::Null;
    d.declarer = Hinterhand;
    // V's side cards, the same in the Pik cases.
    let side = [
        (Kreuz, Sieben),
        (Kreuz, Neun),
        (Herz, Sieben),
        (Herz, Acht),
        (Herz, Zehn),
        (Karo, Acht),
        (Karo, Zehn),
    ];
    // Trick 1 of the Pik cases: V leads Pik 10, M shows a Pik void with Karo
    // 7 (all of M's ten cards are anchored, none a Pik), H follows with Pik 7.
    // V wins and leads again.
    let pik_trick = |d: &mut Definition| {
        d.anchors[1] = set(&[
            (Karo, Sieben),
            (Kreuz, Acht),
            (Kreuz, Zehn),
            (Kreuz, Bube),
            (Herz, Neun),
            (Herz, Dame),
            (Herz, Bube),
            (Karo, Neun),
            (Karo, Bube),
            (Karo, Dame),
        ]);
        d.anchors[2] = set(&[(Pik, Sieben)]);
        d.played = vec![c(Pik, Zehn), c(Karo, Sieben), c(Pik, Sieben)];
    };
    let card = match index {
        // V leads Pik 9. Unseen Pik: Bube, Dame, König, Ass, all higher; M is
        // void, so H holds at least two of them.
        60 => {
            d.anchors[0] = set(&side);
            d.anchors[0] |= set(&[(Pik, Zehn), (Pik, Acht), (Pik, Neun)]);
            pik_trick(&mut d);
            c(Pik, Neun)
        }
        // V leads the Pik Ass as first card: nothing can beat it.
        61 => {
            d.anchors[0] = set(&side);
            d.anchors[0] |= set(&[(Pik, Acht), (Pik, Neun), (Pik, Ass)]);
            c(Pik, Ass)
        }
        // V leads Pik 9 holding Bube and Dame. Unseen Pik: 8, König, Ass; the
        // one lower card may lie with H or in the Skat.
        62 => {
            d.anchors[0] = set(&side);
            d.anchors[0] |= set(&[(Pik, Zehn), (Pik, Neun), (Pik, Bube), (Pik, Dame)]);
            d.anchors[0] -= set(&[(Karo, Zehn)]);
            pik_trick(&mut d);
            c(Pik, Neun)
        }
        // M, the other defender, plays second in Herz. Trick 1: V leads Herz
        // 10, M follows Herz 9, H discards Pik 7 (void in Herz); V wins and
        // leads Herz 8.
        _ => {
            d.anchors[0] = set(&[(Herz, Zehn), (Herz, Acht)]);
            d.anchors[1] = set(&[
                (Herz, Neun),
                (Herz, Sieben),
                (Herz, Dame),
                (Kreuz, Acht),
                (Kreuz, Zehn),
                (Pik, Acht),
                (Pik, Neun),
                (Karo, Sieben),
                (Karo, Neun),
                (Karo, Dame),
            ]);
            d.anchors[2] = set(&[
                (Pik, Sieben),
                (Pik, Zehn),
                (Pik, Bube),
                (Kreuz, Sieben),
                (Kreuz, Neun),
                (Kreuz, Bube),
                (Kreuz, Dame),
                (Karo, Acht),
                (Karo, Zehn),
                (Karo, Bube),
            ]);
            d.played = vec![c(Herz, Zehn), c(Herz, Neun), c(Pik, Sieben), c(Herz, Acht)];
            c(Herz, Sieben)
        }
    };
    d.question = PracticeQuestion::NullStay {
        action: Action::Play(card),
    };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use skat_core::{Rank::*, Seat::*, Suit::*};

    /// Null order of the cards of a suit, written out by hand (7 lowest).
    fn height(card: Card) -> usize {
        [Sieben, Acht, Neun, Zehn, Bube, Dame, Koenig, Ass]
            .iter()
            .position(|&r| r == card.rank())
            .unwrap()
    }

    // Independent reference (docs/practice-catalogue.md, Null defender
    // family): written by hand and checked against an enumeration of every
    // placement of the led suit's unseen cards over the partner, the declarer
    // and the Skat (public voids and hand sizes respected), and against the
    // real hidden deals that complete the same anchors.
    #[test]
    fn null_defender_cases_match_reference_and_enumeration() {
        use Staying::{Certain, Never, Possible};
        // (index, id, viewer, declarer, card, answer, seats void in the suit,
        // partner plays between, step offered)
        let reference = [
            (
                60u8,
                "null-defender.intro",
                Vorhand,
                Hinterhand,
                Card::new(Pik, Neun),
                Never,
                vec![Mittelhand],
                true,
            ),
            (
                61,
                "null-defender.changed",
                Vorhand,
                Hinterhand,
                Card::new(Pik, Ass),
                Certain,
                vec![],
                true,
            ),
            (
                62,
                "null-defender.boundary",
                Vorhand,
                Hinterhand,
                Card::new(Pik, Neun),
                Possible,
                vec![Mittelhand],
                true,
            ),
            (
                63,
                "null-defender.transfer",
                Mittelhand,
                Hinterhand,
                Card::new(Herz, Sieben),
                Certain,
                vec![Hinterhand],
                false,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, viewer, declarer, card, answer, void, between) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::NullDefender));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!((d.game, d.declarer), (GameType::Null, declarer));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::NullStay { action });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (viewer, Phase::Spiel));
            assert_eq!(view.own_skat, None, "Hand game: Skat stays unknown");
            assert!(view.legal_actions.contains(&action) && view.legal_actions.len() > 1);
            let PracticeFeedback::NullStay(Some(found)) = p.feedback() else {
                panic!("{id}: supported")
            };
            assert_eq!(
                (found.outcome, found.partner_between),
                (answer, between),
                "{id}"
            );
            assert_eq!(found.outcome, found.outcome_some_reply, "{id}");
            assert_eq!(
                focus_expected(&p.feedback()),
                Some(match answer {
                    Never => FocusAnswer::Absent,
                    Possible => FocusAnswer::Possible,
                    Certain => FocusAnswer::Certain,
                })
            );

            // Enumeration over the led suit's unseen cards: the partner (0),
            // the declarer (1) or the Skat (2) holds each of them.
            let led = card.suit();
            let on_table: Vec<Card> = view
                .tricks
                .iter()
                .flat_map(|t| t.cards)
                .chain(view.current_trick.cards.iter().flatten().copied())
                .collect();
            let unseen: Vec<Card> = CardSet::ALL
                .iter()
                .filter(|c| c.suit() == led && !on_table.contains(c) && !view.hand.contains(*c))
                .collect();
            let partner = Seat::ALL
                .into_iter()
                .find(|&s| s != viewer && s != declarer)
                .unwrap();
            let best = on_table
                .iter()
                .skip(view.tricks.len() * 3)
                .chain([&card])
                .filter(|c| c.suit() == led)
                .map(|&c| height(c))
                .max()
                .unwrap();
            let cap = [
                usize::from(view.hand_sizes[partner.index()]),
                usize::from(view.hand_sizes[declarer.index()]),
                2,
            ];
            let (mut some, mut every, mut count) = (false, true, 0u32);
            for code in 0..3usize.pow(unseen.len() as u32) {
                let (mut left, mut ok, mut held) = (cap, true, Vec::new());
                for (i, c) in unseen.iter().enumerate() {
                    let slot = code / 3usize.pow(i as u32) % 3;
                    let seat = [partner, declarer][slot.min(1)];
                    if slot < 2 && void.contains(&seat) {
                        ok = false;
                    }
                    if left[slot] == 0 {
                        ok = false;
                    } else {
                        left[slot] -= 1;
                    }
                    if slot == 1 {
                        held.push(*c);
                    }
                }
                if ok {
                    let stays = held.iter().all(|&c| height(c) < best) || held.is_empty();
                    // A declarer who holds no card of the suit stays under.
                    count += 1;
                    some |= stays;
                    every &= stays;
                }
            }
            assert!(count > 0);
            let enumerated = match (some, every) {
                (false, _) => Never,
                (true, false) => Possible,
                (true, true) => Certain,
            };
            assert_eq!(
                enumerated, answer,
                "{id}: enumeration of {count} placements"
            );

            // Alternate hidden deals: identical view, prompt and feedback; the
            // real declarer hands show the same ability.
            let (mut stay, mut checked) = (0, 0);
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
                assert_eq!(twin.accepted_observations(), p.accepted_observations());
                let held: Vec<Card> = deal
                    .hand(declarer)
                    .iter()
                    .filter(|c| c.suit() == led && !on_table.contains(c))
                    .collect();
                stay += usize::from(held.iter().all(|&c| height(c) < best));
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            match answer {
                Certain => assert_eq!(stay, checked, "{id}: stays in every deal"),
                Never => assert_eq!(stay, 0, "{id}: stays in no deal"),
                Possible => assert!(0 < stay && stay < checked, "{id}: {stay}/{checked}"),
            }
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // The boundary: one unseen lower Pik (the 8) may lie with the declarer
        // or in the Skat; without it the declarer could not stay under.
        let p = PracticeCase { index: 62 }.position().unwrap();
        let PracticeFeedback::NullStay(Some(o)) = p.feedback() else {
            panic!()
        };
        assert_eq!(o.card, Card::new(Pik, Neun));
        // Not a legal card, a declarer's view or not a play has no deduction.
        let ask = |view: &PlayerView, action| PracticePosition {
            view: view.clone(),
            question: PracticeQuestion::NullStay { action },
        };
        for action in [Action::Pass, Action::Play(Card::new(Pik, Ass))] {
            assert_eq!(
                ask(&p.view, action).feedback(),
                PracticeFeedback::NullStay(None)
            );
        }
        let (d, deal) = {
            let d = PracticeCase { index: 62 }.definition().unwrap();
            let deal = d.deal(1).unwrap();
            (d.replay_deal(deal).unwrap(), deal)
        };
        let _ = deal;
        let declarer_view = d.view(Hinterhand);
        assert_eq!(
            ask(&declarer_view, Action::Play(Card::new(Pik, Ass))).feedback(),
            PracticeFeedback::NullStay(None)
        );
    }
}
