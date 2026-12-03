// SPDX-License-Identifier: EUPL-1.2

//! What-the-last-trick-proved family: the leading seat counts the other seats
//! about which the completed trick newly proved something. The reference
//! answers are written by hand in `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::TrickNews,
    text_key: "focus-trick-news",
    ids: &[
        "trick-news.intro",
        "trick-news.changed",
        "trick-news.boundary",
        "trick-news.transfer",
    ],
    seed_base: 572,
    fresh: Some((
        "fresh-trick-news",
        crate::practice_deals_reading::trick_news_position,
    )),
    definition: Some(definition),
};
use skat_analysis::trick_news::TrickNews;

/// The number of other seats the trick newly proved a void for or whose
/// Trumpf range moved beyond that seat's own Trumpf play. 0 is an explicit
/// answer: the trick proved nothing new.
pub(crate) fn seats_with_news(news: &TrickNews) -> u8 {
    news.trumpf
        .iter()
        .filter(|s| news.new_voids[s.seat.index()].is_some() || s.changed())
        .count() as u8
}

/// The four positions: the winner of the first trick leads the second; the
/// hands are Hand games, so the Skat stays unknown. Every card the trick and
/// the proven void need is anchored; the rest comes from the seed and never
/// enters the view.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    // (declarer, game, anchors V/M/H, the three cards of trick 1 in seat order)
    type Layout = (
        Seat,
        GameType,
        [&'static [(Suit, Rank)]; 3],
        [(Suit, Rank); 3],
    );
    let (declarer, game, hands, trick): Layout = match index {
        // Herz, V declarer leads the Kreuz Ass: M follows, H does not.
        72 => (
            Vorhand,
            Farbe(Herz),
            [
                &[
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Karo, Ass),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Pik, Bube),
                ],
                &[(Kreuz, Sieben), (Kreuz, Dame), (Kreuz, Neun), (Kreuz, Acht)],
                &[(Pik, Acht)],
            ],
            [(Kreuz, Ass), (Kreuz, Sieben), (Pik, Acht)],
        ),
        // Herz, V declarer leads the Herz Ass: M follows, H plays Kreuz 7. All
        // eleven Trumpf are anchored with V and M, so H holds none.
        73 => (
            Vorhand,
            Farbe(Herz),
            [
                &[
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Kreuz, Ass),
                    (Pik, Ass),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Pik, Zehn),
                    (Kreuz, Zehn),
                ],
                &[
                    (Herz, Koenig),
                    (Herz, Dame),
                    (Herz, Neun),
                    (Herz, Acht),
                    (Herz, Sieben),
                    (Herz, Bube),
                    (Karo, Bube),
                ],
                &[(Kreuz, Sieben)],
            ],
            [(Herz, Ass), (Herz, Koenig), (Kreuz, Sieben)],
        ),
        // Grand, V declarer leads the Kreuz Ass and both follow.
        74 => (
            Vorhand,
            Grand,
            [
                &[
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Kreuz, Bube),
                    (Pik, Bube),
                ],
                &[(Kreuz, Koenig)],
                &[(Kreuz, Sieben)],
            ],
            [(Kreuz, Ass), (Kreuz, Koenig), (Kreuz, Sieben)],
        ),
        // Karo, H declarer; V leads the Pik Ass, M (void in Pik) wins with Karo
        // 7 and leads, H discards Kreuz 7. All Pik are anchored with V and M.
        _ => (
            Hinterhand,
            Farbe(Karo),
            [
                &[
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Pik, Neun),
                    (Pik, Acht),
                    (Pik, Sieben),
                ],
                &[
                    (Karo, Sieben),
                    (Karo, Dame),
                    (Herz, Bube),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Karo, Neun),
                ],
                &[(Kreuz, Sieben)],
            ],
            [(Pik, Ass), (Karo, Sieben), (Kreuz, Sieben)],
        ),
    };
    d.declarer = declarer;
    d.game = game;
    d.anchors = hands.map(set);
    d.played = trick.iter().map(|&(s, r)| c(s, r)).collect();
    d.question = PracticeQuestion::TrickNews { completed: 1 };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use skat_analysis::trick_news::TrumpfRange;
    use skat_core::{
        GameType::{Farbe, Grand},
        Seat::*,
        Suit::*,
    };
    use std::collections::HashSet;

    /// Fewest and most Trumpf of the two seats `a` and `b` over every way to
    /// split `unseen` into the hands (`size_a`, `size_b`) and a Skat of two,
    /// where `a` and `b` hold none of `forbid_a` / `forbid_b`. Cards of the
    /// same kind (Trumpf or not, forbidden or not) are interchangeable, so
    /// they are counted by kind.
    fn ranges(
        unseen: &[Card],
        trumps: CardSet,
        (size_a, size_b): (u8, u8),
        (forbid_a, forbid_b): (CardSet, CardSet),
    ) -> [TrumpfRange; 2] {
        let mut kinds: Vec<((bool, bool, bool), u8)> = Vec::new();
        for &card in unseen {
            let kind = (
                trumps.contains(card),
                forbid_a.contains(card),
                forbid_b.contains(card),
            );
            match kinds.iter_mut().find(|k| k.0 == kind) {
                Some(k) => k.1 += 1,
                None => kinds.push((kind, 1)),
            }
        }
        // (cards of a, cards of b, Trumpf of a, Trumpf of b)
        let mut states: HashSet<(u8, u8, u8, u8)> = HashSet::from([(0, 0, 0, 0)]);
        for ((trump, no_a, no_b), n) in kinds {
            let mut next = HashSet::new();
            for &(ca, cb, ta, tb) in &states {
                for a in 0..=if no_a { 0 } else { n } {
                    for b in 0..=if no_b { 0 } else { n - a } {
                        let (ca, cb) = (ca + a, cb + b);
                        if ca <= size_a && cb <= size_b {
                            next.insert((
                                ca,
                                cb,
                                ta + u8::from(trump) * a,
                                tb + u8::from(trump) * b,
                            ));
                        }
                    }
                }
            }
            states = next;
        }
        let fits: Vec<_> = states
            .into_iter()
            .filter(|s| (s.0, s.1) == (size_a, size_b))
            .collect();
        assert!(!fits.is_empty());
        let range = |f: fn(&(u8, u8, u8, u8)) -> u8| TrumpfRange {
            min: fits.iter().map(f).min().unwrap(),
            max: fits.iter().map(f).max().unwrap(),
        };
        [range(|s| s.2), range(|s| s.3)]
    }

    /// The cards of one side suit that are not Trumpf in `game`.
    fn side(game: GameType, suit: Suit) -> CardSet {
        CardSet::ALL
            .iter()
            .filter(|c| c.suit() == suit && !game.trumps().contains(*c))
            .collect()
    }

    // Independent reference (docs/practice-catalogue.md, trick-news family):
    // the voids and the Trumpf ranges before and after the trick are written
    // by hand and checked against an enumeration of every distribution of the
    // unseen cards, and against the real hidden deals that complete the same
    // anchors.
    #[test]
    fn trick_news_cases_match_reference_enumeration_and_real_deals() {
        type Range = (u8, u8);
        type Reference = (u8, &'static str, Seat, GameType, Void, [Shift; 2], u8);
        type Void = (Seat, CardSet);
        type Shift = (Seat, Range, Range);
        // (index, id, viewer, game, void seat and class, [(seat, before, after)]
        // in seat order after the viewer, answer)
        let reference: [Reference; 4] = [
            (
                72,
                "trick-news.intro",
                Vorhand,
                Farbe(Herz),
                (Hinterhand, side(Farbe(Herz), Kreuz)),
                [(Mittelhand, (0, 7), (0, 7)), (Hinterhand, (0, 7), (0, 7))],
                1,
            ),
            (
                73,
                "trick-news.changed",
                Vorhand,
                Farbe(Herz),
                (Hinterhand, Farbe(Herz).trumps()),
                [(Mittelhand, (0, 7), (4, 6)), (Hinterhand, (0, 7), (0, 0))],
                2,
            ),
            (
                74,
                "trick-news.boundary",
                Vorhand,
                Grand,
                (Hinterhand, CardSet::EMPTY),
                [(Mittelhand, (0, 2), (0, 2)), (Hinterhand, (0, 2), (0, 2))],
                0,
            ),
            (
                75,
                "trick-news.transfer",
                Mittelhand,
                Farbe(Karo),
                (Hinterhand, side(Farbe(Karo), Pik)),
                [(Hinterhand, (0, 7), (2, 7)), (Vorhand, (0, 7), (0, 5))],
                2,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, viewer, game, (void_seat, void_cards), seats, answer) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::TrickNews));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!(d.question, PracticeQuestion::TrickNews { completed: 1 });
            assert_eq!(d.game, game);
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (viewer, Phase::Spiel));
            assert_eq!(view.hand.len(), 9);
            assert!(view.own_skat.is_none(), "{id}: Hand game");
            let PracticeFeedback::TrickNews(Some(news)) = p.feedback() else {
                panic!("{id}: supported")
            };
            assert_eq!(news.completed, 1);
            assert_eq!(
                focus_expected(&p.feedback()),
                Some(FocusAnswer::Count(answer))
            );
            assert_eq!(news.is_empty(), answer == 0, "{id}");
            assert!(p.accepted_observations().is_empty(), "{id}: no step");
            for (shift, (seat, before, after)) in news.trumpf.iter().zip(seats) {
                assert_eq!(shift.seat, seat, "{id}");
                assert_eq!(
                    (
                        (shift.before.min, shift.before.max),
                        (shift.after.min, shift.after.max)
                    ),
                    (before, after),
                    "{id} {seat:?}"
                );
            }
            assert_eq!(
                news.new_voids[void_seat.index()].is_some(),
                !void_cards.is_empty(),
                "{id}"
            );

            // Every distribution of the unseen cards over the other two hands
            // and the Skat, before and after the trick.
            let trumps = game.trumps();
            let others = [seats[0].0, seats[1].0];
            let table: Vec<Card> = view.tricks[0].cards.to_vec();
            let all: Vec<Card> = CardSet::ALL.iter().collect();
            let after_unseen: Vec<Card> = all
                .iter()
                .copied()
                .filter(|c| !view.hand.contains(*c) && !table.contains(c))
                .collect();
            assert_eq!(after_unseen.len(), 20);
            let own_played = table[(0..3)
                .find(|&i| view.tricks[0].seat_of(i) == viewer)
                .unwrap()];
            let before_unseen: Vec<Card> = all
                .iter()
                .copied()
                .filter(|c| !view.hand.contains(*c) && *c != own_played)
                .collect();
            assert_eq!(before_unseen.len(), 22, "{id}");
            let forbid = |seat: Seat| {
                if seat == void_seat {
                    void_cards
                } else {
                    CardSet::EMPTY
                }
            };
            let after = ranges(
                &after_unseen,
                trumps,
                (9, 9),
                (forbid(others[0]), forbid(others[1])),
            );
            let before = ranges(
                &before_unseen,
                trumps,
                (10, 10),
                (CardSet::EMPTY, CardSet::EMPTY),
            );
            for (i, (_, b, a)) in seats.iter().enumerate() {
                assert_eq!((before[i].min, before[i].max), *b, "{id} before");
                assert_eq!((after[i].min, after[i].max), *a, "{id} after");
            }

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
                for (i, (seat, _, (lo, hi))) in seats.iter().enumerate() {
                    let held = deal
                        .hand(*seat)
                        .iter()
                        .filter(|c| trumps.contains(*c))
                        .count() as u8
                        - u8::from(
                            trumps.contains(
                                table[(0..3)
                                    .find(|&k| view.tricks[0].seat_of(k) == *seat)
                                    .unwrap()],
                            ),
                        );
                    assert!(held >= *lo && held <= *hi, "{id}: seed {seed} seat {i}");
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
    }

    // A card on the table, no completed trick and no seat to move have no news.
    #[test]
    fn refuses_positions_that_are_not_a_lead_after_a_trick() {
        for pop in [true, false] {
            let mut d = PracticeCase { index: 72 }.definition().unwrap();
            if pop {
                d.played.pop();
            } else {
                d.played.clear();
            }
            let view = d.replay(572).unwrap().view(Vorhand);
            let ask = PracticePosition {
                view,
                question: PracticeQuestion::TrickNews { completed: 1 },
            };
            assert_eq!(ask.feedback(), PracticeFeedback::TrickNews(None));
            assert_eq!(focus_expected(&ask.feedback()), None);
        }
    }
}
