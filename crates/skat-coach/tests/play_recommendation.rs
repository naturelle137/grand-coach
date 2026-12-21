// SPDX-License-Identifier: EUPL-1.2

//! Requested recommendation for the Farbspiel declarer's opening lead (#720):
//! seeded positions with differing hands, the plan checked against the cards
//! of the permitted view, forced and non-lead decisions, and hidden-card
//! privacy.

use skat_analysis::Budget;
use skat_coach::play::{PlayAdvice, PlayConfidence, PlayPlan, PlayRecommendation, recommend};
use skat_coach::{Status, advise};
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Game, GameType, Phase, PlayerView, Rank, RuleConfig,
    Seat, Suit,
};

const BUDGET: Budget = Budget {
    samples: 4,
    nodes_per_task: 20_000_000,
};

/// Vorhand declares `suit`, as Hand or after the pickup, from a fixed script
/// that never looks at a hidden card.
fn opening(deal: Deal, suit: Suit, hand: bool) -> Option<Game> {
    let mut game = Game::from_deal(deal, RuleConfig { kontra_re: false });
    while game.phase() != Phase::Spiel {
        let legal = game.legal_actions();
        let action = match game.phase() {
            Phase::Reizen if game.current_seat() == Some(Seat::Vorhand) => *legal
                .iter()
                .find(|a| matches!(a, Action::Bid(18) | Action::Hold))?,
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme if hand => Action::Hand,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Ansage => Action::Announce(Announcement::plain(GameType::Farbe(suit))),
            Phase::Beendet | Phase::Eingepasst => return None,
            _ => legal[0],
        };
        game.apply(action).ok()?;
    }
    (game.declarer() == Some(Seat::Vorhand)).then_some(game)
}

fn recommendation(view: &PlayerView) -> PlayRecommendation {
    let explanation = advise(view, BUDGET, 7, None).expect("analysis");
    assert_eq!(explanation.status, Status::Complete);
    match recommend(view, &explanation).expect("an opening lead") {
        PlayAdvice::Recommended(r) => *r,
        PlayAdvice::Undecided => panic!("undecided"),
    }
}

fn seeded_positions(count: usize) -> Vec<(u64, Game)> {
    (0..400u64)
        .filter_map(|seed| {
            let suit = Suit::ALL[seed as usize % 4];
            let game = opening(Deal::from_seed(seed), suit, seed % 2 == 0)?;
            Some((seed, game))
        })
        .take(count)
        .collect()
}

#[test]
fn plan_and_cited_cards_come_from_the_permitted_view() {
    let positions = seeded_positions(6);
    assert_eq!(positions.len(), 6);
    let mut plans = std::collections::HashSet::new();
    let mut leads = std::collections::HashSet::new();
    for (seed, game) in &positions {
        let view = game.view(Seat::Vorhand);
        let Some(GameType::Farbe(_)) = view.contract.map(|c| c.game) else {
            panic!("seed {seed}: no suit game")
        };
        let r = recommendation(&view);
        let g = view.contract.unwrap().game;
        assert!(
            view.legal_actions.contains(&Action::Play(r.card)),
            "seed {seed}: legal card"
        );
        // Cited cards are exactly the permitted-view trump split.
        let own = g.trumps() & view.hand;
        assert_eq!(r.own_trumpf.iter().copied().collect::<CardSet>(), own);
        let mut seen = own;
        for c in r.discarded_trumpf.iter().chain(&r.missing_trumpf) {
            assert!(g.is_trump(*c) && !seen.contains(*c), "seed {seed}: {c:?}");
            seen.insert(*c);
        }
        assert_eq!(seen, g.trumps(), "seed {seed}: trump split is complete");
        for c in &r.discarded_trumpf {
            assert!(view.own_skat.unwrap().contains(*c));
        }
        assert_eq!(r.skat_unknown, view.own_skat.is_none());
        match r.plan {
            Some(PlayPlan::DrawTrumpf) => {
                assert!(g.is_trump(r.card) && !r.missing_trumpf.is_empty());
            }
            Some(PlayPlan::CashMaster) => {
                assert!(!g.is_trump(r.card));
                let ass = Card::new(r.card.suit(), Rank::Ass);
                assert!(
                    r.card == ass || (r.card.rank() == Rank::Zehn && view.hand.contains(ass)),
                    "seed {seed}: {:?} is no master",
                    r.card
                );
                assert!(r.suit_outside.iter().all(|c| !view.hand.contains(*c)));
            }
            _ => {}
        }
        if r.confidence != PlayConfidence::Close {
            assert!(r.equivalent.is_empty());
        }
        plans.insert(r.plan);
        leads.insert(r.card);
    }
    // Differing hands give differing cards.
    assert!(leads.len() >= 3, "{leads:?}");
    assert!(!plans.is_empty());
}

#[test]
fn hidden_cards_never_change_the_recommendation() {
    let mut checked = 0;
    for seed in 0..60u64 {
        let deal = Deal::from_seed(seed);
        let swapped = Deal::new(
            [
                deal.hand(Seat::Vorhand),
                deal.hand(Seat::Hinterhand),
                deal.hand(Seat::Mittelhand),
            ],
            deal.skat(),
        )
        .unwrap();
        let suit = Suit::ALL[seed as usize % 4];
        // Hand game: the Skat stays unseen, so only the defenders differ.
        let (Some(a), Some(b)) = (opening(deal, suit, true), opening(swapped, suit, true)) else {
            continue;
        };
        let (va, vb) = (a.view(Seat::Vorhand), b.view(Seat::Vorhand));
        assert_eq!(va, vb, "same permitted view");
        assert_eq!(recommendation(&va), recommendation(&vb));
        checked += 1;
        if checked == 3 {
            return;
        }
    }
    panic!("not enough positions: {checked}");
}

#[test]
fn only_a_choice_at_the_declarer_opening_lead_is_recommended() {
    let (_, mut game) = seeded_positions(1).remove(0);
    let view = game.view(Seat::Vorhand);
    let explanation = advise(&view, BUDGET, 7, None).unwrap();
    // Defenders have no recommendation.
    let defender = game.view(Seat::Mittelhand);
    assert!(recommend(&defender, &explanation).is_none());
    // After the lead: a follow decision is not an opening lead.
    let card = match view.legal_actions[0] {
        Action::Play(c) => c,
        _ => unreachable!(),
    };
    game.apply(Action::Play(card)).unwrap();
    let next = game.view(Seat::Mittelhand);
    assert!(!skat_coach::play::is_opening_lead(&next));
}

#[test]
fn a_single_legal_card_or_grand_is_no_opening_choice() {
    let (_, game) = seeded_positions(1).remove(0);
    let mut view = game.view(Seat::Vorhand);
    view.legal_actions.truncate(1);
    assert!(!skat_coach::play::is_opening_lead(&view));
    let mut grand = game.view(Seat::Vorhand);
    grand.contract.as_mut().unwrap().game = GameType::Grand;
    assert!(!skat_coach::play::is_opening_lead(&grand));
}

#[test]
fn an_exhausted_budget_is_provisional_and_an_unfinished_one_is_not_advice() {
    let (_, game) = seeded_positions(1).remove(0);
    let view = game.view(Seat::Vorhand);
    let mut e = advise(&view, BUDGET, 7, None).unwrap();
    e.status = Status::BudgetExhausted;
    let Some(PlayAdvice::Recommended(r)) = recommend(&view, &e) else {
        panic!("recommended")
    };
    assert_eq!(r.confidence, PlayConfidence::Provisional);
    e.status = Status::InProgress;
    assert!(recommend(&view, &e).is_none());
}

#[test]
fn unranked_cards_get_a_fact_based_uncertain_suggestion() {
    let (_, game) = seeded_positions(1).remove(0);
    let view = game.view(Seat::Vorhand);
    let mut e = advise(&view, BUDGET, 7, None).unwrap();
    for o in &mut e.options {
        o.estimate = None;
    }
    e.verdict = skat_coach::Verdict::Unknown;
    let Some(PlayAdvice::Recommended(r)) = recommend(&view, &e) else {
        panic!("unranked suggestion")
    };
    assert_eq!(r.confidence, PlayConfidence::Unranked);
    assert!(view.legal_actions.contains(&Action::Play(r.card)));
    assert!(r.plan.is_some());
}
