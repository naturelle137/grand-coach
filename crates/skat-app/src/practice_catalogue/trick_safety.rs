// SPDX-License-Identifier: EUPL-1.2

//! Declarer-trick-safety family: the declarer names a legal own card and asks
//! whether a later defender can still beat it, by a higher card of the led
//! class or by Stechen. The reference answers are written by hand in
//! `docs/practice-catalogue.md`.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::TrickSafety,
    text_key: "focus-trick-safety",
    ids: &[
        "trick-safety.intro",
        "trick-safety.changed",
        "trick-safety.boundary",
        "trick-safety.transfer",
    ],
    seed_base: 588,
    fresh: Some((
        "fresh-trick-safety",
        crate::practice_deals_safety::trick_safety_position,
    )),
    definition: Some(definition),
};
use skat_analysis::trick_safety::{Safety, trick_safety};

/// What a [`PracticeQuestion::TrickSafety`] asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SafetyAspect {
    /// Either way of beating the card.
    Any,
    /// A higher card of the led class.
    Higher,
    /// A Trumpf played by a defender who cannot follow the led class.
    Trumping,
}

/// The exact answers and the unseen cards that could beat the named card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafetyFacts {
    /// Either way of beating the card.
    pub any: Facet,
    /// A higher card of the led class.
    pub higher: Facet,
    /// A Trumpf of a defender who cannot follow.
    pub trumping: Facet,
    /// Unseen higher cards of the led class.
    pub higher_unseen: CardSet,
    /// Unseen Trumpf that beat a side-suit card (empty for a Trumpf lead).
    pub trumps_unseen: CardSet,
}

/// Frequency over the distributions consistent with the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facet {
    /// No distribution permits it.
    Absent,
    /// Some, but not all, distributions permit it.
    Possible,
    /// Every distribution permits it.
    Certain,
}

impl From<Safety> for Facet {
    fn from(s: Safety) -> Self {
        match s {
            Safety::Absent => Self::Absent,
            Safety::Possible => Self::Possible,
            Safety::Certain => Self::Certain,
        }
    }
}

impl SafetyFacts {
    /// The facet a question asks for.
    pub fn of(&self, aspect: SafetyAspect) -> Facet {
        match aspect {
            SafetyAspect::Any => self.any,
            SafetyAspect::Higher => self.higher,
            SafetyAspect::Trumping => self.trumping,
        }
    }
}

/// Adapter to the shared analysis, from the permitted view only. None for a
/// card or position the analysis refuses.
pub(super) fn facts(view: &PlayerView, action: Action) -> Option<SafetyFacts> {
    let Action::Play(card) = action else {
        return None;
    };
    let safety = trick_safety(view, card)?;
    let game = view.contract?.game;
    let mut seen = view.hand | view.own_skat.unwrap_or_default();
    for trick in &view.tricks {
        seen |= trick.cards.iter().copied().collect::<CardSet>();
    }
    seen |= view
        .current_trick
        .cards
        .iter()
        .flatten()
        .copied()
        .collect::<CardSet>();
    let unseen = CardSet::ALL - seen;
    let led = view.current_trick.led().unwrap_or(card);
    let class = game.cards_of(game.follow(led));
    let beating = |from: CardSet| -> CardSet {
        (from & unseen)
            .iter()
            .filter(|&c| game.beats(c, card, led))
            .collect()
    };
    Some(SafetyFacts {
        any: safety.any.into(),
        higher: safety.higher.into(),
        trumping: safety.trumping.into(),
        higher_unseen: beating(class),
        trumps_unseen: if game.is_trump(led) {
            CardSet::EMPTY
        } else {
            beating(game.trumps())
        },
    })
}

/// The four positions. Only the cards of the acting declarer and what the
/// prefix needs are anchored; everything else comes from the seed and never
/// enters the view.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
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
    let (card, aspect) = match index {
        // Grand, V declarer discards Karo 7 and Karo 8, holds all four Buben
        // and leads the Kreuz Ass: nothing is higher, no Trumpf is outside.
        88 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Kreuz, Bube),
                (Pik, Bube),
                (Herz, Bube),
                (Karo, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
                (Karo, Ass),
            ]);
            d.skat = set(&[(Karo, Sieben), (Karo, Acht)]);
            d.preplay = Some(take(Vorhand, Grand, d.skat, &[]));
            (c(Kreuz, Ass), SafetyAspect::Any)
        }
        // Herz, V declarer discards Kreuz 7 and Pik 7 and leads the Karo Ass
        // with Karo Zehn, König, Dame and 9 in the hand: nothing in Karo is
        // higher, but only the Karo 8 and 7 are outside, so a defender may be
        // void and Stechen with a Herz or a Bube.
        89 => {
            d.game = Farbe(Herz);
            d.anchors[0] = set(&[
                (Karo, Ass),
                (Karo, Zehn),
                (Karo, Koenig),
                (Karo, Dame),
                (Karo, Neun),
                (Herz, Ass),
                (Herz, Zehn),
                (Kreuz, Bube),
                (Kreuz, Ass),
                (Pik, Ass),
            ]);
            d.skat = set(&[(Kreuz, Sieben), (Pik, Sieben)]);
            d.preplay = Some(take(Vorhand, Farbe(Herz), d.skat, &[]));
            (c(Karo, Ass), SafetyAspect::Trumping)
        }
        // Grand Hand game of V, no Skat seen: all Buben are own, so only a
        // higher card of the led class can beat the Karo Zehn; the Karo Ass is
        // the one unseen beating card and may lie in the unknown Skat.
        90 => {
            d.game = Grand;
            d.anchors[0] = set(&[
                (Kreuz, Bube),
                (Pik, Bube),
                (Herz, Bube),
                (Karo, Bube),
                (Kreuz, Ass),
                (Kreuz, Zehn),
                (Pik, Ass),
                (Pik, Zehn),
                (Herz, Ass),
                (Karo, Zehn),
            ]);
            (c(Karo, Zehn), SafetyAspect::Higher)
        }
        // Karo, M declarer discards Kreuz 7 and Herz 7. V leads Pik 7 and M
        // plays the Pik Zehn: only H still plays. The Pik Ass may be in H's
        // hand, and H may be void in Pik and trump.
        _ => {
            d.declarer = Mittelhand;
            d.game = Farbe(Karo);
            d.anchors[0] = set(&[(Pik, Sieben)]);
            d.anchors[1] = set(&[
                (Kreuz, Bube),
                (Pik, Bube),
                (Karo, Ass),
                (Karo, Zehn),
                (Karo, Koenig),
                (Pik, Zehn),
                (Pik, Dame),
                (Herz, Ass),
                (Herz, Zehn),
                (Kreuz, Ass),
            ]);
            d.skat = set(&[(Kreuz, Sieben), (Herz, Sieben)]);
            d.preplay = Some(take(Mittelhand, Farbe(Karo), d.skat, &[c(Pik, Sieben)]));
            (c(Pik, Zehn), SafetyAspect::Any)
        }
    };
    d.question = PracticeQuestion::TrickSafety {
        action: Action::Play(card),
        aspect,
    };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusAnswer, focus_expected};
    use skat_core::{Rank::*, Seat::*, Suit::*};

    // Independent reference (docs/practice-catalogue.md, Trick safety family):
    // written by hand and checked against the real hidden deals that complete
    // the same anchors. For each real deal the later defenders' own cards say
    // whether a legal beating play existed; every outcome must be allowed by
    // the reference and every kind the reference allows must occur.
    #[test]
    fn trick_safety_cases_match_reference_and_real_deals() {
        use Facet::{Absent, Possible};
        // (index, id, declarer, card, aspect, answer, may be in the Skat)
        let reference = [
            (
                88u8,
                "trick-safety.intro",
                Vorhand,
                Card::new(Kreuz, Ass),
                SafetyAspect::Any,
                Absent,
                false,
            ),
            (
                89,
                "trick-safety.changed",
                Vorhand,
                Card::new(Karo, Ass),
                SafetyAspect::Trumping,
                Possible,
                false,
            ),
            (
                90,
                "trick-safety.boundary",
                Vorhand,
                Card::new(Karo, Zehn),
                SafetyAspect::Higher,
                Possible,
                true,
            ),
            (
                91,
                "trick-safety.transfer",
                Mittelhand,
                Card::new(Pik, Zehn),
                SafetyAspect::Any,
                Possible,
                false,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, declarer, card, aspect, answer, in_skat) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::TrickSafety));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::TrickSafety { action, aspect });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (declarer, Phase::Spiel));
            assert_eq!(view.own_skat.is_none(), in_skat, "{id}");
            let PracticeFeedback::TrickSafety { facts: Some(f), .. } = p.feedback() else {
                panic!("{id}: supported")
            };
            assert_eq!(f.of(aspect), answer, "{id}");
            let given = match answer {
                Absent => FocusAnswer::Absent,
                Possible => FocusAnswer::Possible,
                Facet::Certain => FocusAnswer::Certain,
            };
            assert_eq!(focus_expected(&p.feedback()), Some(given));
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            let game = view.contract.unwrap().game;
            let before = view.current_trick.len();
            let leader = if before == 0 {
                declarer
            } else {
                view.current_trick.leader.unwrap()
            };
            let later: Vec<Seat> = (before + 1..3)
                .map(|i| Seat::from_index(leader.index() + i))
                .collect();
            let led = view.current_trick.led().unwrap_or(card);
            let class = game.cards_of(game.follow(led));
            let played: CardSet = view
                .tricks
                .iter()
                .flat_map(|t| t.cards)
                .chain(view.current_trick.cards.iter().flatten().copied())
                .collect();
            let (mut seen_higher, mut seen_trump, mut seen_any) =
                ([false; 2], [false; 2], [false; 2]);
            let mut checked = 0;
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
                let (mut higher, mut trump) = (false, false);
                for &s in &later {
                    let hand = deal.hand(s) - played;
                    let follow = hand & class;
                    higher |= follow.iter().any(|c| game.beats(c, card, led));
                    trump |= follow.is_empty()
                        && !game.is_trump(led)
                        && hand
                            .iter()
                            .any(|c| game.is_trump(c) && game.beats(c, card, led));
                }
                seen_higher[usize::from(higher)] = true;
                seen_trump[usize::from(trump)] = true;
                seen_any[usize::from(higher || trump)] = true;
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            let seen = match aspect {
                SafetyAspect::Any => seen_any,
                SafetyAspect::Higher => seen_higher,
                SafetyAspect::Trumping => seen_trump,
            };
            // Absent: never in a real deal; Possible: both occur.
            match answer {
                Absent => assert_eq!(seen, [true, false], "{id}"),
                Possible => assert_eq!(seen, [true, true], "{id}"),
                Facet::Certain => assert_eq!(seen, [false, true], "{id}"),
            }
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // A card that cannot win the trick, an unplayable card or no card has
        // no answer.
        let p = PracticeCase { index: 91 }.position().unwrap();
        for action in [
            Action::Pass,
            Action::Play(Card::new(Karo, Ass)),
            Action::Play(Card::new(Herz, Ass)),
        ] {
            let ask = PracticePosition {
                view: p.view.clone(),
                question: PracticeQuestion::TrickSafety {
                    action,
                    aspect: SafetyAspect::Any,
                },
            };
            if let PracticeFeedback::TrickSafety { facts, .. } = ask.feedback() {
                assert!(facts.is_none() || action == Action::Play(Card::new(Karo, Ass)));
            }
        }
    }
}
