// SPDX-License-Identifier: EUPL-1.2

//! Partner-lead family (#609): can the partner take a named lead of the
//! leading defender (`skat_analysis::partner_takes`)? The class (possible,
//! certain or absent) states ability only; no card is recommended. Positions
//! have six played tricks so that the hidden cards can be enumerated in tests.
use super::*;

/// This family's registry entry: the only place its cases are declared.
pub(super) const ENTRY: Entry = Entry {
    family: PracticeFamily::PartnerLead,
    text_key: "focus-partner-lead",
    ids: &[
        "partner-lead.intro",
        "partner-lead.changed",
        "partner-lead.boundary",
        "partner-lead.transfer",
    ],
    seed_base: 580,
    fresh: Some((
        "fresh-partner-lead",
        crate::practice_deals_safety::partner_lead_position,
    )),
    definition: Some(definition),
};
use skat_analysis::partner_takes::{PartnerTakes, partner_takes};

/// The partner's ability for a named lead; `None` for anything but a legal
/// lead of the leading defender in a non-Ouvert Farbspiel or Grand.
pub(super) fn feedback(view: &PlayerView, action: Action) -> Option<PartnerTakes> {
    match action {
        Action::Play(card) => partner_takes(view, card),
        _ => None,
    }
}

/// Hands are anchored for the played cards and the acting seat; the rest comes
/// from the seed and never enters the view. Reference answers are written by
/// hand in `docs/practice-catalogue.md`.
pub(super) fn definition(index: u8, mut d: Definition) -> Definition {
    use GameType::{Farbe, Grand};
    use Rank::*;
    use Seat::*;
    use Suit::*;
    let c = Card::new;
    let set = |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
    let card = match index {
        80 => {
            d.game = Grand;
            d.declarer = Mittelhand;
            d.anchors[0] = set(&[
                (Pik, Neun),
                (Kreuz, Neun),
                (Pik, Sieben),
                (Herz, Neun),
                (Karo, Dame),
                (Karo, Sieben),
            ]);
            d.anchors[1] = set(&[
                (Pik, Dame),
                (Kreuz, Sieben),
                (Pik, Zehn),
                (Herz, Ass),
                (Karo, Acht),
                (Karo, Zehn),
            ]);
            d.anchors[2] = set(&[
                (Pik, Koenig),
                (Kreuz, Zehn),
                (Pik, Ass),
                (Herz, Sieben),
                (Karo, Neun),
                (Karo, Ass),
                (Herz, Zehn),
                (Herz, Koenig),
                (Kreuz, Acht),
                (Kreuz, Dame),
            ]);
            d.played = vec![
                c(Pik, Neun),
                c(Pik, Dame),
                c(Pik, Koenig),
                c(Kreuz, Zehn),
                c(Kreuz, Neun),
                c(Kreuz, Sieben),
                c(Pik, Ass),
                c(Pik, Sieben),
                c(Pik, Zehn),
                c(Herz, Sieben),
                c(Herz, Neun),
                c(Herz, Ass),
                c(Karo, Acht),
                c(Karo, Neun),
                c(Karo, Dame),
                c(Karo, Sieben),
                c(Karo, Zehn),
                c(Karo, Ass),
            ];
            c(Kreuz, Acht)
        }
        81 => {
            d.game = Farbe(Karo);
            d.declarer = Hinterhand;
            d.anchors[0] = set(&[
                (Herz, Ass),
                (Pik, Acht),
                (Kreuz, Neun),
                (Kreuz, Bube),
                (Karo, Dame),
                (Pik, Ass),
                (Karo, Sieben),
                (Kreuz, Ass),
                (Pik, Neun),
                (Pik, Bube),
            ]);
            d.anchors[1] = set(&[
                (Herz, Sieben),
                (Pik, Dame),
                (Kreuz, Zehn),
                (Karo, Zehn),
                (Karo, Neun),
                (Pik, Sieben),
            ]);
            d.anchors[2] = set(&[
                (Herz, Koenig),
                (Pik, Koenig),
                (Kreuz, Dame),
                (Karo, Ass),
                (Kreuz, Koenig),
                (Pik, Zehn),
            ]);
            // Pinned: the declarer's last four cards, so that no seed gives it
            // a Trumpf it has publicly not played.
            d.anchors[2] |= set(&[(Herz, Zehn), (Herz, Dame), (Kreuz, Sieben), (Kreuz, Acht)]);
            d.played = vec![
                c(Herz, Ass),
                c(Herz, Sieben),
                c(Herz, Koenig),
                c(Pik, Acht),
                c(Pik, Dame),
                c(Pik, Koenig),
                c(Kreuz, Dame),
                c(Kreuz, Neun),
                c(Kreuz, Zehn),
                c(Karo, Zehn),
                c(Karo, Ass),
                c(Kreuz, Bube),
                c(Karo, Dame),
                c(Karo, Neun),
                c(Kreuz, Koenig),
                c(Pik, Ass),
                c(Pik, Sieben),
                c(Pik, Zehn),
            ];
            c(Karo, Sieben)
        }
        82 => {
            d.game = Farbe(Pik);
            d.declarer = Hinterhand;
            d.anchors[0] = set(&[
                (Karo, Sieben),
                (Pik, Ass),
                (Kreuz, Neun),
                (Herz, Zehn),
                (Pik, Acht),
                (Pik, Neun),
            ]);
            d.anchors[1] = set(&[
                (Karo, Ass),
                (Karo, Bube),
                (Kreuz, Acht),
                (Herz, Koenig),
                (Kreuz, Bube),
                (Pik, Koenig),
                (Kreuz, Zehn),
                (Kreuz, Ass),
                (Pik, Zehn),
                (Pik, Sieben),
            ]);
            d.anchors[2] = set(&[
                (Karo, Zehn),
                (Herz, Bube),
                (Kreuz, Koenig),
                (Herz, Ass),
                (Pik, Dame),
                (Herz, Neun),
            ]);
            // Pinned: the declarer's last four cards, so that no seed gives it
            // a Trumpf it has publicly not played.
            d.anchors[2] |= set(&[(Herz, Acht), (Herz, Sieben), (Karo, Acht), (Kreuz, Sieben)]);
            d.played = vec![
                c(Karo, Sieben),
                c(Karo, Ass),
                c(Karo, Zehn),
                c(Karo, Bube),
                c(Herz, Bube),
                c(Pik, Ass),
                c(Kreuz, Koenig),
                c(Kreuz, Neun),
                c(Kreuz, Acht),
                c(Herz, Ass),
                c(Herz, Zehn),
                c(Herz, Koenig),
                c(Pik, Dame),
                c(Pik, Acht),
                c(Kreuz, Bube),
                c(Pik, Koenig),
                c(Herz, Neun),
                c(Pik, Neun),
            ];
            c(Pik, Zehn)
        }
        83 => {
            d.game = Farbe(Herz);
            d.declarer = Mittelhand;
            d.anchors[0] = set(&[
                (Herz, Zehn),
                (Pik, Zehn),
                (Karo, Acht),
                (Pik, Acht),
                (Kreuz, Acht),
                (Kreuz, Bube),
                (Herz, Neun),
                (Karo, Zehn),
                (Karo, Sieben),
                (Karo, Dame),
            ]);
            d.anchors[1] = set(&[
                (Herz, Ass),
                (Pik, Ass),
                (Karo, Koenig),
                (Pik, Sieben),
                (Kreuz, Ass),
                (Herz, Bube),
            ]);
            d.anchors[2] = set(&[
                (Pik, Bube),
                (Pik, Neun),
                (Karo, Ass),
                (Pik, Dame),
                (Kreuz, Sieben),
                (Kreuz, Koenig),
            ]);
            // Pinned: the partner's last four cards, so that no seed gives it
            // a Trumpf it has publicly not played; the only other card that
            // is no Trumpf stays with the declarer, so hands can still be swapped.
            d.anchors[2] |= set(&[(Kreuz, Zehn), (Kreuz, Neun), (Kreuz, Dame), (Pik, Koenig)]);
            d.anchors[1].insert(c(Karo, Neun));
            d.played = vec![
                c(Herz, Zehn),
                c(Herz, Ass),
                c(Pik, Bube),
                c(Pik, Neun),
                c(Pik, Zehn),
                c(Pik, Ass),
                c(Karo, Koenig),
                c(Karo, Ass),
                c(Karo, Acht),
                c(Pik, Dame),
                c(Pik, Acht),
                c(Pik, Sieben),
                c(Kreuz, Sieben),
                c(Kreuz, Acht),
                c(Kreuz, Ass),
                c(Herz, Bube),
                c(Kreuz, Koenig),
                c(Kreuz, Bube),
            ];
            c(Herz, Neun)
        }
        _ => unreachable!("partner-lead cases are 80..=83"),
    };
    d.question = PracticeQuestion::PartnerLead {
        action: Action::Play(card),
    };
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_core::{Rank::*, Seat::*, Suit::*, trick_winner};

    /// Every distribution of the unseen cards compatible with the view alone:
    /// hand sizes, proven voids and the unknown two-card Skat.
    fn worlds(
        view: &PlayerView,
        partner: Seat,
        declarer: Seat,
    ) -> Vec<(CardSet, CardSet, CardSet)> {
        let seen = view
            .tricks
            .iter()
            .flat_map(|t| t.cards)
            .fold(view.hand, |all, c| all | CardSet::single(c));
        let unseen: Vec<Card> = CardSet::ALL.difference(seen).iter().collect();
        let voids = view.proven_voids();
        let size = |s: Seat| usize::from(view.hand_sizes[s.index()]);
        let pick = |from: &[Card], n: usize| -> Vec<(CardSet, CardSet)> {
            (0u32..1 << from.len())
                .filter(|m| m.count_ones() as usize == n)
                .map(|m| {
                    let (mut taken, mut left) = (CardSet::EMPTY, CardSet::EMPTY);
                    for (i, &c) in from.iter().enumerate() {
                        if m >> i & 1 == 1 {
                            taken.insert(c)
                        } else {
                            left.insert(c)
                        };
                    }
                    (taken, left)
                })
                .collect()
        };
        let mut out = Vec::new();
        for (p, rest) in pick(&unseen, size(partner)) {
            if !p.is_disjoint(voids[partner.index()]) {
                continue;
            }
            let rest: Vec<Card> = rest.iter().collect();
            for (d, skat) in pick(&rest, size(declarer)) {
                if d.is_disjoint(voids[declarer.index()]) {
                    out.push((p, d, skat));
                }
            }
        }
        out
    }

    /// (partner can win, partner can fail to win) over every legal pair of
    /// plays of the two later seats against the lead.
    fn abilities(
        game: GameType,
        lead: Card,
        declarer_second: bool,
        p: CardSet,
        d: CardSet,
    ) -> (bool, bool) {
        let class = game.cards_of(game.follow(lead));
        let legal = |h: CardSet| if (h & class).is_empty() { h } else { h & class };
        let (mut wins, mut loses) = (false, false);
        for pc in legal(p).iter() {
            for dc in legal(d).iter() {
                let cards = if declarer_second {
                    [lead, dc, pc]
                } else {
                    [lead, pc, dc]
                };
                let partner_wins = trick_winner(game, cards) == if declarer_second { 2 } else { 1 };
                wins |= partner_wins;
                loses |= !partner_wins;
            }
        }
        (wins, loses)
    }

    fn class_of(flags: (bool, bool)) -> Option<PartnerTakes> {
        match flags {
            (true, true) => Some(PartnerTakes::Possible),
            (true, false) => Some(PartnerTakes::Certain),
            (false, true) => Some(PartnerTakes::Absent),
            _ => None,
        }
    }

    // Independent reference (docs/practice-catalogue.md, partner-lead family):
    // the answers are written by hand and checked against an enumeration of
    // every distribution of the unseen cards compatible with the view, and
    // against alternate hidden deals that complete the same anchors.
    #[test]
    fn partner_lead_cases_match_reference_and_enumeration() {
        use PartnerTakes::{Absent, Certain, Possible};
        // (index, id, game, declarer, acting seat, lead, hand-written answer)
        let reference = [
            (
                80u8,
                "partner-lead.intro",
                GameType::Grand,
                Mittelhand,
                Hinterhand,
                Card::new(Kreuz, Acht),
                Possible,
                CaseRole::Introduction,
            ),
            (
                81,
                "partner-lead.changed",
                GameType::Farbe(Karo),
                Hinterhand,
                Vorhand,
                Card::new(Karo, Sieben),
                Certain,
                CaseRole::Changed,
            ),
            (
                82,
                "partner-lead.boundary",
                GameType::Farbe(Pik),
                Hinterhand,
                Mittelhand,
                Card::new(Pik, Zehn),
                Possible,
                CaseRole::Boundary,
            ),
            (
                83,
                "partner-lead.transfer",
                GameType::Farbe(Herz),
                Mittelhand,
                Vorhand,
                Card::new(Herz, Neun),
                Absent,
                CaseRole::Changed,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, game, declarer, acting, lead, answer, role) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(
                (case.family(), case.role()),
                (Some(PracticeFamily::PartnerLead), role)
            );
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!((d.game, d.declarer), (game, declarer));
            let action = Action::Play(lead);
            assert_eq!(d.question, PracticeQuestion::PartnerLead { action });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (acting, Phase::Spiel));
            assert_eq!((view.hand.len(), view.tricks.len()), (4, 6));
            assert_eq!(view.own_skat, None, "Hand game: the Skat stays unknown");
            assert!(view.current_trick.is_empty() && view.legal_actions.contains(&action));
            assert_eq!(
                p.feedback(),
                PracticeFeedback::PartnerLead(Some(answer)),
                "{id}"
            );
            assert!(
                p.accepted_observations().is_empty(),
                "{id}: no observation step"
            );

            let partner = Seat::ALL
                .into_iter()
                .find(|&s| s != acting && s != declarer)
                .unwrap();
            let declarer_second = acting.next() == declarer;
            let worlds = worlds(view, partner, declarer);
            assert!(!worlds.is_empty());
            // Every legal lead agrees with the enumeration, not only the named one.
            for card in view.hand.iter() {
                let flags = worlds.iter().fold((false, false), |(w, l), &(pc, dc, _)| {
                    let (a, b) = abilities(game, card, declarer_second, pc, dc);
                    (w | a, l | b)
                });
                assert_eq!(
                    feedback(view, Action::Play(card)),
                    class_of(flags),
                    "{id}: {card:?}"
                );
                if card == lead {
                    assert_eq!(
                        class_of(flags),
                        Some(answer),
                        "{id}: {} worlds",
                        worlds.len()
                    );
                }
            }

            // Alternate hidden deals with the same anchors: identical view,
            // prompt and feedback; the real hands show a consistent ability.
            let played = view
                .tricks
                .iter()
                .flat_map(|t| t.cards)
                .collect::<CardSet>();
            let (mut checked, mut real) = (0, (false, false));
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(game_state) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(game_state.view(acting), *view);
                let twin = PracticePosition {
                    view: game_state.view(acting),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                assert_eq!(twin.accepted_observations(), p.accepted_observations());
                let (p_hand, d_hand) = (
                    deal.hand(partner).difference(played),
                    deal.hand(declarer).difference(played),
                );
                let (a, b) = abilities(game, lead, declarer_second, p_hand, d_hand);
                real = (real.0 | a, real.1 | b);
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            assert_eq!(
                class_of(real),
                Some(answer),
                "{id}: real hands over {checked} deals"
            );
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
    }

    // Boundary: the lead is Pik Zehn and the declarer is proven trump-free; the
    // Pik Bube is the one unseen Trumpf. Held by the partner (its only Trumpf,
    // so forced) it takes the trick; in the unknown Skat it does not exist for
    // the partner. The class is Possible only because of that one card.
    #[test]
    fn boundary_is_decided_by_one_unseen_card_in_the_skat() {
        let case = PracticeCase { index: 82 };
        let p = case.position().unwrap();
        let view = p.view();
        let game = GameType::Farbe(Pik);
        let lead = Card::new(Pik, Zehn);
        let unseen_trumps: CardSet = worlds(view, Vorhand, Hinterhand)
            .iter()
            .flat_map(|&(a, b, c)| [a, b, c])
            .fold(CardSet::EMPTY, |all, s| all | s)
            & game.trumps();
        assert_eq!(unseen_trumps, CardSet::single(Card::new(Pik, Bube)));
        let flags = |in_skat: bool| {
            let f = worlds(view, Vorhand, Hinterhand)
                .into_iter()
                .filter(|&(_, _, skat)| skat.contains(Card::new(Pik, Bube)) == in_skat)
                .fold((false, false), |(w, l), (pc, dc, _)| {
                    let (a, b) = abilities(game, lead, false, pc, dc);
                    (w | a, l | b)
                });
            class_of(f)
        };
        assert_eq!(flags(true), Some(PartnerTakes::Absent));
        assert_eq!(flags(false), Some(PartnerTakes::Certain));
        assert_eq!(
            feedback(view, Action::Play(lead)),
            Some(PartnerTakes::Possible)
        );
    }

    #[test]
    fn unsupported_questions_have_no_class() {
        let p = PracticeCase { index: 80 }.position().unwrap();
        let view = p.view();
        assert_eq!(feedback(view, Action::Pass), None);
        // Not in the hand, so not a legal lead.
        assert_eq!(feedback(view, Action::Play(Card::new(Kreuz, Ass))), None);
        // The declarer's own view and a trick already begun have no class.
        let case = PracticeCase { index: 81 };
        let d = case.definition().unwrap();
        let game = d.replay(case.seed()).unwrap();
        assert_eq!(
            feedback(&game.view(Mittelhand), Action::Play(Card::new(Pik, Neun))),
            None
        );
        assert_eq!(
            feedback(&game.view(Hinterhand), Action::Play(Card::new(Pik, Neun))),
            None
        );
    }
}
