// SPDX-License-Identifier: EUPL-1.2

//! The observation step of the two Augen families (#693): the Augen balance
//! after a last-seat card and the reachable Augen target. The catalogue cases
//! are checked in `tests/observation.rs`. No count is part of an observation.
use super::*;
use skat_analysis::augen_target::{Settled, THRESHOLDS, augen_target};

impl PracticePosition {
    /// The viewer's own discard, when the view knows it counts for the
    /// declarer: never the unknown Skat of a Hand game or of another seat.
    pub(super) fn known_skat(&self) -> Option<CardSet> {
        let v = &self.view;
        (v.declarer == Some(v.seat) && !v.contract?.hand)
            .then_some(v.own_skat)
            .flatten()
    }

    /// Every card of the completed tricks one side has won.
    fn won_cards(&self, declarer_side: bool) -> impl Iterator<Item = Observation> {
        let v = &self.view;
        v.tricks
            .iter()
            .filter(move |t| (Some(t.winner) == v.declarer) == declarer_side)
            .flat_map(|t| t.cards)
            .map(Observation::Card)
    }

    fn skat_cards(&self) -> impl Iterator<Item = Observation> {
        self.known_skat()
            .into_iter()
            .flat_map(|s| s.iter())
            .map(Observation::Card)
    }

    /// What the balance after `card` sums up: the tricks the asked side has
    /// won, the two table cards if the card leaves it the current trick too,
    /// and for the declarer the own known Skat.
    pub(super) fn balance_observations(
        &self,
        card: Card,
        target: BalanceTarget,
    ) -> Vec<Observation> {
        let Some(balance) = augen_balance(&self.view, card) else {
            return Vec::new();
        };
        let declarer_side = target == BalanceTarget::DeclarerTo61;
        let mut found: Vec<_> = self.won_cards(declarer_side).collect();
        if balance.declarer_wins == declarer_side {
            let table = self.view.current_trick.cards.iter().flatten();
            found.extend(table.copied().map(Observation::Card));
        }
        if declarer_side {
            found.extend(self.skat_cards());
        }
        found
    }

    /// What decides the status of the asked threshold. The smallest total
    /// (reached, open) is the asked side's tricks. The largest total (out of
    /// reach, open) is what the other side's tricks leave of the unplayed
    /// Augen, so the own hand belongs to it if it holds Augen. A known Skat
    /// counts with the declarer's tricks. Where proven voids force Augen into
    /// an unknown Skat and that changes the status, every played card and the
    /// own hand bound it.
    pub(super) fn target_observations(&self, side: TargetSide, threshold: u8) -> Vec<Observation> {
        let v = &self.view;
        let (Some(at), Some(target)) = (
            THRESHOLDS.iter().position(|&t| t == threshold),
            augen_target(v),
        ) else {
            return Vec::new();
        };
        let declarer_side = side == TargetSide::Declarer;
        let range = if declarer_side {
            target.declarer
        } else {
            target.defenders
        };
        let status = range.settled[at];
        let mut found = Vec::new();
        let mut tricks_of = |declarer: bool| {
            found.extend(self.won_cards(declarer));
            if declarer {
                found.extend(self.skat_cards());
            }
        };
        if status != Settled::Missed {
            tricks_of(declarer_side);
        }
        if status != Settled::Reached {
            tricks_of(!declarer_side);
            if v.hand.augen() > 0 {
                found.push(Observation::OwnHand);
            }
        }
        if self.known_skat().is_none() {
            let won: u8 = v
                .tricks
                .iter()
                .filter(|t| Some(t.winner) == v.declarer)
                .map(|t| t.augen())
                .sum();
            // The Augen the unknown Skat must hold at least.
            let forced = target.declarer.min - won;
            let decisive = if declarer_side {
                won < threshold && threshold <= won + forced
            } else {
                let without = 120 - won;
                without - forced < threshold && threshold <= without
            };
            if decisive {
                found.extend(self.table_cards().into_iter().map(Observation::Card));
                found.push(Observation::OwnHand);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Observation::OwnHand as H;
    use skat_core::{Rank::*, Seat::*, Suit::*};

    fn card(suit: skat_core::Suit, rank: skat_core::Rank) -> Observation {
        Observation::Card(Card::new(suit, rank))
    }

    fn same(found: &[Observation], expected: &[Observation], what: &str) {
        assert_eq!(found.len(), expected.len(), "{what}: {found:?}");
        assert!(
            expected.iter().all(|o| found.contains(o)),
            "{what}: {found:?}"
        );
    }

    /// The same rules in plain code, for positions whose unknown Skat need not
    /// hold any Augen. Also returns whether the view can answer at all.
    fn reference(p: &PracticePosition) -> Vec<Observation> {
        let v = p.view();
        let declarer = v.declarer.unwrap();
        let known = (v.seat == declarer && !v.contract.unwrap().hand)
            .then_some(v.own_skat)
            .flatten();
        let skat: Vec<Card> = known.into_iter().flat_map(|s| s.iter()).collect();
        let won = |side: bool| -> Vec<Card> {
            v.tricks
                .iter()
                .filter(|t| (t.winner == declarer) == side)
                .flat_map(|t| t.cards)
                .collect()
        };
        let augen = |cards: &[Card]| cards.iter().map(|c| c.augen()).sum::<u8>();
        let mut cards = Vec::new();
        let mut hand = false;
        match p.question {
            PracticeQuestion::Balance {
                action: Action::Play(played),
                target,
            } => {
                let side = target == BalanceTarget::DeclarerTo61;
                cards = won(side);
                // The winner as core decides it, from the completed trick
                // (the current trick is in play order).
                let leader = v.current_trick.leader.unwrap();
                let table = v.current_trick.cards;
                let order = [table[0].unwrap(), table[1].unwrap(), played];
                let game = v.contract.unwrap().game;
                let winner =
                    Seat::from_index(leader.index() + skat_core::trick_winner(game, order));
                if (winner == declarer) == side {
                    cards.extend(v.current_trick.cards.iter().flatten().copied());
                }
                if side {
                    cards.extend(&skat);
                }
            }
            PracticeQuestion::AugenTarget { side, threshold } => {
                let asked = side == TargetSide::Declarer;
                let proven = |s: bool| augen(&won(s)) + if s { augen(&skat) } else { 0 };
                let (min, max) = (proven(asked), 120 - proven(!asked));
                let mut tricks = |s: bool| {
                    cards.extend(won(s));
                    if s {
                        cards.extend(&skat);
                    }
                };
                if max >= threshold {
                    tricks(asked);
                }
                if min < threshold {
                    tricks(!asked);
                    hand = augen(&v.hand.iter().collect::<Vec<_>>()) > 0;
                }
            }
            _ => panic!("not an Augen question"),
        }
        let mut found: Vec<_> = cards.into_iter().map(Observation::Card).collect();
        if hand {
            found.push(H);
        }
        found
    }

    #[test]
    fn fresh_positions_match_the_reference() {
        for family in [PracticeFamily::AugenBalance, PracticeFamily::AugenTarget] {
            let (_, generate) = fresh_generator(family).unwrap();
            let mut checked = 0;
            for seed in 0..200 {
                let Some(fresh) = generate(seed) else {
                    continue;
                };
                let p = fresh.position();
                let forced = augen_target(p.view()).is_some_and(|t| {
                    let declarer = p.view().declarer;
                    let won: u8 = p
                        .view()
                        .tricks
                        .iter()
                        .filter(|t| Some(t.winner) == declarer)
                        .map(|t| t.augen())
                        .sum();
                    p.known_skat().is_none() && t.declarer.min > won
                });
                if forced {
                    continue;
                }
                same(
                    &p.accepted_observations(),
                    &reference(p),
                    &format!("{family:?} {seed}"),
                );
                checked += 1;
            }
            assert!(checked >= 40, "{family:?}: {checked}");
        }
    }

    /// Grand Hand: M and H discard a Zehn each on V's Kreuz 7, so the unseen
    /// Kreuz Ass can only lie in the Skat and 20 + 11 = 31 is reached.
    fn forced_skat() -> PracticePosition {
        let mut d = PracticeCase { index: 92 }.definition().unwrap();
        let c = Card::new;
        d.game = GameType::Grand;
        d.declarer = Vorhand;
        d.played = vec![c(Kreuz, Sieben), c(Pik, Zehn), c(Herz, Zehn)];
        d.anchors = [
            [
                c(Kreuz, Sieben),
                c(Kreuz, Acht),
                c(Kreuz, Neun),
                c(Kreuz, Dame),
                c(Kreuz, Koenig),
                c(Kreuz, Zehn),
                c(Karo, Sieben),
                c(Karo, Acht),
                c(Karo, Neun),
                c(Pik, Sieben),
            ]
            .into_iter()
            .collect(),
            CardSet::single(c(Pik, Zehn)),
            CardSet::single(c(Herz, Zehn)),
        ];
        d.skat = [c(Kreuz, Ass), c(Herz, Sieben)].into_iter().collect();
        let game = d.replay(1).unwrap();
        PracticePosition {
            view: game.view(Vorhand),
            question: PracticeQuestion::AugenTarget {
                side: TargetSide::Declarer,
                threshold: 31,
            },
        }
    }

    #[test]
    fn augen_forced_into_the_unknown_skat_rest_on_the_seen_cards() {
        let mut p = forced_skat();
        assert!(p.view.own_skat.is_none());
        let tricks = [card(Kreuz, Sieben), card(Pik, Zehn), card(Herz, Zehn), H];
        same(&p.accepted_observations(), &tricks, "declarer 31");
        // Without the forced Ass the defenders could still reach 90.
        p.question = PracticeQuestion::AugenTarget {
            side: TargetSide::Defenders,
            threshold: 90,
        };
        same(&p.accepted_observations(), &tricks, "defenders 90");
    }

    #[test]
    fn nothing_won_and_unsupported_positions_name_nothing() {
        // The defenders take the first trick: the declarer of a Hand game has
        // nothing proven to count.
        let intro = PracticeCase::find("augen-balance.intro", 1)
            .unwrap()
            .position()
            .unwrap();
        let ask = |question| PracticePosition {
            view: intro.view.clone(),
            question,
        };
        let play = Action::Play(Card::new(Herz, Sieben));
        for question in [
            PracticeQuestion::Balance {
                action: play,
                target: BalanceTarget::DeclarerTo61,
            },
            PracticeQuestion::Balance {
                action: Action::Pass,
                target: BalanceTarget::DefendersTo60,
            },
            // Not at a lead.
            PracticeQuestion::AugenTarget {
                side: TargetSide::Declarer,
                threshold: 61,
            },
        ] {
            assert!(ask(question).accepted_observations().is_empty());
        }
        let mut other = forced_skat();
        other.question = PracticeQuestion::AugenTarget {
            side: TargetSide::Declarer,
            threshold: 60,
        };
        assert!(other.accepted_observations().is_empty());
    }
}
