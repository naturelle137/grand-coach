// SPDX-License-Identifier: EUPL-1.2

//! Requested card recommendation at every multi-choice card-play decision
//! (#744): about 40 seeded positions over all seats, roles and both game
//! families. Each answer names a legal card; every stated reason is
//! re-checked against the cards of the permitted view only, and an unranked
//! position is stated as uncertain, never as a mistake.

use std::collections::BTreeSet;

use skat_analysis::Budget;
use skat_analysis::equal_order::as_good_in_trick;
use skat_analysis::play::{PlayPlan, facts};
use skat_coach::play::{PlayAdvice, PlayConfidence, PlayRecommendation, recommend};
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

/// Re-checks the reason against the permitted view with plain card logic.
fn check_reason(view: &PlayerView, r: &PlayRecommendation) {
    let game = view.contract.unwrap().game;
    assert!(view.legal_actions.contains(&Action::Play(r.card)));
    let own = view.hand;
    let table = view.current_trick;
    let seen: CardSet = view
        .tricks
        .iter()
        .flat_map(|t| t.cards)
        .chain(table.cards.iter().flatten().copied())
        .collect();
    // Cited cards are never an unseen foreign card.
    for c in r.suit_outside.iter().chain(&r.missing_trumpf) {
        assert!(!own.contains(*c) && !seen.contains(*c));
    }
    if let Some(t) = r.table_card {
        assert!(table.cards.iter().flatten().any(|c| *c == t));
    }
    match r.plan {
        Some(PlayPlan::DrawTrumpf) => {
            assert!(game.is_trump(r.card) && !r.missing_trumpf.is_empty());
            assert_eq!(view.declarer, Some(view.seat));
        }
        Some(PlayPlan::CashMaster) => {
            assert!(!game.is_trump(r.card));
            let class = game.cards_of(game.follow(r.card)) - own - seen;
            assert!(class.iter().all(|o| !game.beats(o, r.card, r.card)));
        }
        Some(PlayPlan::LeadThrough | PlayPlan::LeadToPartner) => {
            assert!(table.is_empty() && view.declarer != Some(view.seat));
            assert!(!game.is_trump(r.card));
        }
        Some(PlayPlan::FeedPartner) => {
            assert!(view.declarer != Some(view.seat) && r.card.augen() > 0);
            let t = r.table_card.unwrap();
            assert!(!game.beats(r.card, t, table.led().unwrap()));
            if r.sure {
                assert_eq!(table.len(), 2);
            }
        }
        Some(PlayPlan::TakeCheap) => {
            let t = r.table_card.unwrap();
            assert!(game.beats(r.card, t, table.led().unwrap()));
            assert!(!r.sure || table.len() == 2);
        }
        Some(PlayPlan::GuardTen) => {
            let ten = r.ten.unwrap();
            assert!(own.contains(ten) && ten.rank() == Rank::Zehn && r.card != ten);
            assert!(r.suit_outside.contains(&Card::new(ten.suit(), Rank::Ass)));
        }
        Some(PlayPlan::GiveLow) => {
            let t = r.table_card.unwrap();
            assert!(!game.beats(r.card, t, table.led().unwrap()));
        }
        Some(PlayPlan::KeepAugen) => {
            let t = r.table_card.unwrap();
            assert!(view.declarer != Some(view.seat));
            assert!(!game.beats(r.card, t, table.led().unwrap()));
        }
        Some(PlayPlan::KeepCard) => {
            let kept = r.kept_card.expect("retained card");
            assert_ne!(kept, r.card);
            assert!(view.legal_actions.contains(&Action::Play(kept)));
        }
        None => panic!("missing card-tied reason for {:?}", r.card),
    }
}

#[test]
fn forty_positions_over_all_seats_and_roles_name_a_card_and_a_reason() {
    let mut cases: Vec<(u64, PlayerView)> = Vec::new();
    let mut buckets: BTreeSet<(bool, bool, bool, bool)> = BTreeSet::new();
    let mut per_seat = [0usize; 3];
    'seeds: for seed in 0..400u64 {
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
                view.current_trick.is_empty(),
                view.contract.unwrap().ouvert,
            );
            if plays >= 2 && per_seat[seat.index()] < 14 && !buckets.contains(&bucket) {
                buckets.insert(bucket);
                per_seat[seat.index()] += 1;
                cases.push((seed, view));
                if cases.len() >= 40 {
                    break 'seeds;
                }
            } else if plays >= 2
                && cases.len() < 40
                && rng.next(7) == 0
                && per_seat[seat.index()] < 14
            {
                per_seat[seat.index()] += 1;
                cases.push((seed, view.clone()));
            }
            let legal = game.legal_actions();
            game.apply(legal[rng.next(legal.len())]).unwrap();
        }
    }
    assert!(cases.len() >= 40, "only {} positions", cases.len());
    let (mut with_reason, mut roles) = (0, BTreeSet::new());
    let mut plans = BTreeSet::new();
    for (seed, view) in &cases {
        roles.insert((view.declarer == Some(view.seat), view.seat.index()));
        match recommendation(view, *seed).expect("requestable") {
            PlayAdvice::Undecided => panic!("no card for seed {seed}"),
            PlayAdvice::Recommended(r) => {
                check_reason(view, &r);
                let f = facts(view, r.card).unwrap();
                assert_eq!(f.plan, r.plan);
                if r.plan.is_some() {
                    with_reason += 1;
                    plans.insert(format!("{:?}", r.plan));
                }
                // Equal cards that would give a decided trick more (or, for
                // the partner, fewer) Augen are not named (#862).
                if r.confidence == PlayConfidence::Close {
                    assert!(
                        r.equivalent
                            .iter()
                            .all(|&c| as_good_in_trick(view, r.card, c))
                    );
                }
            }
        }
        let mut unranked = advise(view, BUDGET, *seed, None).expect("analysis");
        unranked.verdict = skat_coach::Verdict::Unknown;
        for option in &mut unranked.options {
            option.estimate = None;
        }
        let Some(PlayAdvice::Recommended(r)) = recommend(view, &unranked) else {
            panic!("no unranked suggestion for seed {seed}");
        };
        assert_eq!(r.confidence, PlayConfidence::Unranked);
        check_reason(view, &r);
    }
    // Declarer and defender at every seat.
    assert!(roles.len() >= 5, "{roles:?}");
    assert!(plans.len() >= 4, "{plans:?}");
    assert!(
        with_reason == cases.len(),
        "{with_reason} of {} with a reason",
        cases.len()
    );
    eprintln!(
        "{} cases, {with_reason} with reason, {plans:?}",
        cases.len()
    );
}

#[test]
fn a_forced_card_or_null_has_no_recommendation() {
    let game = start(2, false).unwrap();
    let mut view = game.view(Seat::Vorhand);
    view.legal_actions.truncate(1);
    assert!(!skat_coach::play::is_requestable(&view));
    let mut null = game.view(Seat::Vorhand);
    null.contract.as_mut().unwrap().game = GameType::Null;
    assert!(!skat_coach::play::is_requestable(&null));
}
