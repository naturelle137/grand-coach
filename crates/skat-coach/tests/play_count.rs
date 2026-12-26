// SPDX-License-Identifier: EUPL-1.2

//! Count line of the requested card recommendation (#769): 20 seeded
//! positions from the fourth trick on, over both roles, Farbspiel and Grand
//! and an Ouvert game. Every number and cited card is recomputed with plain
//! arithmetic from the permitted view only.

use std::collections::BTreeSet;

use skat_analysis::Budget;
use skat_analysis::equal_order::reach;
use skat_coach::play::{CountEffect, CountGoal, CountLine, PlayAdvice, recommend};
use skat_coach::{Status, advise};
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Game, GameType, Phase, PlayerView, Rank, RuleConfig,
    Seat, Suit,
};

const BUDGET: Budget = Budget {
    samples: 4,
    nodes_per_task: 20_000_000,
};

/// A deterministic xorshift for the scripted play; never looks at hidden cards.
struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Plays the bidding with a seat chosen by the seed declaring (`ouvert` shows the hand) and
/// returns the first card-play state.
fn start(seed: u64, ouvert: bool) -> Option<Game> {
    let mut game = Game::from_deal(Deal::from_seed(seed), RuleConfig { kontra_re: false });
    let announcement = if seed.is_multiple_of(2) {
        Announcement::plain(GameType::Farbe(Suit::ALL[(seed / 2) as usize % 4]))
    } else {
        Announcement::plain(GameType::Grand)
    };
    let announcement = if ouvert && announcement.game == GameType::Grand {
        Announcement {
            ouvert: true,
            schneider: true,
            schwarz: true,
            ..announcement
        }
    } else {
        announcement
    };
    let declarer = Seat::from_index((seed / 7) as usize % 3);
    while game.phase() != Phase::Spiel {
        let legal = game.legal_actions();
        let action = match game.phase() {
            Phase::Reizen if game.current_seat() == Some(declarer) => *legal
                .iter()
                .find(|a| matches!(a, Action::Bid(18) | Action::Hold))?,
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(announcement),
            Phase::Beendet | Phase::Eingepasst => return None,
            _ => legal[0],
        };
        game.apply(action).ok()?;
    }
    (game.declarer() == Some(declarer)).then_some(game)
}

fn recommendation(view: &PlayerView, seed: u64) -> Option<PlayAdvice> {
    let explanation = advise(view, BUDGET, seed, None).expect("analysis");
    assert_eq!(explanation.status, Status::Complete);
    recommend(view, &explanation)
}

fn augen(set: CardSet) -> u8 {
    set.iter().map(|c| c.augen()).sum()
}

/// Recomputes the count line from the permitted view with plain arithmetic.
fn check_count(view: &PlayerView, card: Card, c: &CountLine) {
    let me = view.seat;
    let declarer = view.declarer.unwrap();
    let mine = |s: Seat| (s == declarer) == (me == declarer);
    let skat = if me == declarer {
        view.own_skat.unwrap_or(CardSet::EMPTY)
    } else {
        CardSet::EMPTY
    };
    let won: u8 = view
        .tricks
        .iter()
        .filter(|t| mine(t.winner))
        .map(|t| t.augen())
        .sum::<u8>()
        + augen(skat);
    assert_eq!(c.declarer, me == declarer);
    assert_eq!(c.own, won);
    let played: CardSet = view
        .tricks
        .iter()
        .flat_map(|t| t.cards)
        .chain(view.current_trick.cards.iter().flatten().copied())
        .collect();
    assert_eq!(c.out, 120 - augen(played) - augen(view.hand) - augen(skat));
    let win = if me == declarer { 61 } else { 60 };
    let (goal, target) = if won >= 90 {
        (CountGoal::Done, 0)
    } else if won < win && won + c.out >= win {
        (CountGoal::Win, win)
    } else if won >= win && won + c.out >= 90 {
        (CountGoal::Schneider, 90)
    } else if won >= win {
        (CountGoal::Done, 0)
    } else if won < 31 && won + c.out >= 31 {
        (CountGoal::SaveSchneider, 31)
    } else {
        (CountGoal::SchneiderFree, 0)
    };
    assert_eq!((c.goal, c.target), (goal, target));
    assert_eq!(c.need, target.saturating_sub(won));
    // Only cards the seat can see are cited; never an own or played card.
    let hidden = CardSet::ALL - view.hand - played - skat;
    for h in &c.high_out {
        assert!(hidden.contains(*h), "{h:?} is not out");
        assert!(matches!(h.rank(), Rank::Ass | Rank::Zehn));
    }
    assert_eq!(
        c.high_out.len(),
        hidden
            .iter()
            .filter(|h| matches!(h.rank(), Rank::Ass | Rank::Zehn))
            .count()
            .min(3)
    );
    let table: Vec<Card> = view.current_trick.cards.iter().flatten().copied().collect();
    assert_eq!(c.trick.len(), table.len() + 1);
    assert!(c.trick.contains(&card));
    assert!(table.iter().all(|t| c.trick.contains(t)));
    let trick_augen: u8 = c.trick.iter().map(|t| t.augen()).sum();
    // Before the last card the trick is counted only as far as it is certain
    // who can still take it (#862).
    let reach = reach(view, card).expect("a legal card");
    let decided = table.len() == 2;
    match c.effect {
        CountEffect::Secures { after } => {
            assert!(decided || !reach.opponent);
            assert_eq!(after, won + trick_augen);
            assert!(target > 0 && won < target && after >= target);
        }
        CountEffect::Gains { after } => {
            assert!(decided || !reach.opponent);
            assert_eq!(after, won + trick_augen);
            assert!(target == 0 || after < target || won >= target);
        }
        CountEffect::Gives => assert!(decided || reach.lost()),
        CountEffect::PartnerOnly { if_won } => {
            assert!(!decided && !reach.card && reach.partner && reach.opponent);
            assert_eq!(if_won, won + trick_augen);
        }
        CountEffect::Open { if_won } => {
            assert!(!decided && reach.card && reach.opponent);
            assert_eq!(if_won, won + trick_augen);
        }
    }
}

#[test]
fn twenty_positions_from_trick_four_count_to_the_threshold_from_the_permitted_view() {
    let mut cases: Vec<(u64, PlayerView)> = Vec::new();
    let mut buckets: std::collections::BTreeMap<(bool, bool, bool, usize), u8> = Default::default();
    'seeds: for seed in 0..600u64 {
        let ouvert = seed % 6 == 1;
        let Some(mut game) = start(seed, ouvert) else {
            continue;
        };
        let mut rng = Rng(seed * 2 + 1);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let plays = view
                .legal_actions
                .iter()
                .filter(|a| matches!(a, Action::Play(_)))
                .count();
            let bucket = (
                view.declarer == Some(seat),
                matches!(view.contract.unwrap().game, GameType::Grand),
                view.contract.unwrap().ouvert,
                view.current_trick.len(),
            );
            let open_cases = cases
                .iter()
                .filter(|(_, v)| v.contract.unwrap().ouvert)
                .count();
            let room = if bucket.2 {
                open_cases < 4
            } else {
                cases.len() - open_cases < 16
            };
            if plays >= 2
                && view.tricks.len() >= 3
                && room
                && buckets.get(&bucket).copied().unwrap_or(0) < 2
            {
                *buckets.entry(bucket).or_default() += 1;
                cases.push((seed, view));
                if cases.len() >= 20 {
                    break 'seeds;
                }
            }
            let legal = game.legal_actions();
            game.apply(legal[rng.next(legal.len())]).unwrap();
        }
    }
    assert_eq!(cases.len(), 20);
    let mut kinds = BTreeSet::new();
    let mut goals = BTreeSet::new();
    for (seed, view) in &cases {
        let PlayAdvice::Recommended(r) = recommendation(view, *seed).expect("requestable") else {
            panic!("no card for seed {seed}");
        };
        let c = r.count.as_ref().expect("a count line from trick 4 on");
        check_count(view, r.card, c);
        kinds.insert(
            format!("{:?}", c.effect)
                .split(' ')
                .next()
                .unwrap()
                .to_string(),
        );
        goals.insert(format!("{:?}", c.goal));
    }
    assert!(cases.iter().any(|(_, v)| v.declarer == Some(v.seat)));
    assert!(cases.iter().any(|(_, v)| v.declarer != Some(v.seat)));
    assert!(cases.iter().any(|(_, v)| v.contract.unwrap().ouvert));
    assert!(
        cases
            .iter()
            .any(|(_, v)| v.contract.unwrap().game == GameType::Grand)
    );
    assert!(
        cases
            .iter()
            .any(|(_, v)| matches!(v.contract.unwrap().game, GameType::Farbe(_)))
    );
    assert!(kinds.len() >= 2, "{kinds:?}");
    eprintln!("{kinds:?} {goals:?}");
}

#[test]
fn no_count_before_the_fourth_trick() {
    let mut game = start(2, false).unwrap();
    let mut rng = Rng(5);
    let mut checked = 0;
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.tricks.len() < 3
            && view
                .legal_actions
                .iter()
                .filter(|a| matches!(a, Action::Play(_)))
                .count()
                >= 2
            && let Some(PlayAdvice::Recommended(r)) = recommendation(&view, 2)
        {
            assert!(r.count.is_none());
            checked += 1;
            if checked == 3 {
                break;
            }
        }
        let legal = game.legal_actions();
        game.apply(legal[rng.next(legal.len())]).unwrap();
    }
    assert!(checked > 0);
}

#[test]
fn a_last_card_that_takes_the_trick_over_the_threshold_secures_it_with_the_cards() {
    use skat_analysis::play::facts;
    let (mut secures, mut gains) = (0, 0);
    for seed in 0..300u64 {
        let Some(mut game) = start(seed, false) else {
            continue;
        };
        let mut rng = Rng(seed + 11);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            if view.tricks.len() >= 3 && view.current_trick.len() == 2 {
                for a in &view.legal_actions {
                    let Action::Play(card) = *a else { continue };
                    let Some(c) = facts(&view, card).and_then(|f| f.count) else {
                        continue;
                    };
                    let table: u8 = view
                        .current_trick
                        .cards
                        .iter()
                        .flatten()
                        .map(|t| t.augen())
                        .sum();
                    match c.effect {
                        skat_analysis::play::CountEffect::Secures { after } => {
                            secures += 1;
                            assert_eq!(after, c.own + table + card.augen());
                            assert!(c.own < c.target && after >= c.target);
                            assert_eq!(c.trick.len(), 3);
                        }
                        skat_analysis::play::CountEffect::Gains { .. } => gains += 1,
                        _ => {}
                    }
                }
            }
            let legal = game.legal_actions();
            game.apply(legal[rng.next(legal.len())]).unwrap();
        }
    }
    assert!(secures > 0 && gains > 0, "{secures} {gains}");
}
