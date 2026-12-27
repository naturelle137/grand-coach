// SPDX-License-Identifier: EUPL-1.2

//! "Passe" is an answer (#859): on 100 seeded hands, fixed before the run,
//! the live advice, the drill "Reizen nach Blattwert", the move rating and the
//! review after the game answer from the same estimate.
//! `cargo test --release -p skat-app --lib bidding_agreement -- --include-ignored --nocapture`
//! prints the table of old and new answers.

use std::collections::HashSet;

use skat_analysis::Budget;
use skat_analysis::hand_plan::{evaluate, evaluate_bidding};
use skat_analysis::policy;
use skat_coach::Judgement;
use skat_coach::bidding::advise;
use skat_core::{Action, Game, GameType, Phase, PlayerView, RuleConfig, Seat};

use crate::bidding_advice::{BiddingAdviceJob, BiddingAdviceState, BiddingAdviceView};
use crate::coach::DecisionKey;
use crate::pre_play::{PrePlayAdvice, compare};
use crate::training::{PreAnswer, PreTheme, moments_of};

const BUDGET: Budget = Budget {
    samples: 24,
    nodes_per_task: 20_000_000,
};

/// The first Reizen decision of one seat of deal `seed`: Mittelhand opens,
/// Vorhand answers a bid of 18, Hinterhand bids after Mittelhand passed.
fn position(seed: u64) -> PlayerView {
    let mut game = Game::new(seed, RuleConfig::default());
    let act = |game: &mut Game, pass: bool| {
        let view = game.view(game.current_seat().expect("bidding"));
        let action = if pass {
            Action::Pass
        } else {
            view.legal_actions
                .iter()
                .copied()
                .find(|a| matches!(a, Action::Bid(18)))
                .expect("opening bid")
        };
        game.apply(action).expect("legal");
    };
    match seed % 3 {
        0 => act(&mut game, false),
        2 => act(&mut game, true),
        _ => {}
    }
    game.view(game.current_seat().expect("bidding"))
}

fn label(limit: u16, game: GameType, hand: bool) -> String {
    let name = match game {
        GameType::Farbe(s) => format!("{s:?}"),
        other => format!("{other:?}"),
    };
    match limit {
        0 => "Passe".into(),
        _ => format!("{limit} {name}{}", if hand { " Hand" } else { "" }),
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn advice_drill_rating_and_review_agree_on_100_seeded_hands() {
    let key = DecisionKey {
        lineage: 0,
        number: 1,
        actions: 0,
    };
    let (mut passes, mut old_passes, mut rule_bids, mut rows) = (0, 0, 0, String::new());
    for seed in 0..100u64 {
        let view = position(seed);
        assert_eq!(view.phase, Phase::Reizen);
        let plan = evaluate_bidding(&view, None).unwrap();
        let advice = advise(&plan).unwrap();
        let limit = advice.limit;

        // No limit where the estimate says passing is better.
        for b in &plan.bids {
            assert!(
                b.bid != limit || b.expected_score > 0.0,
                "seed {seed}: {b:?}"
            );
            assert!(
                b.bid <= limit || b.expected_score <= 0.0,
                "seed {seed}: {b:?}"
            );
        }
        if limit == 0 {
            assert!(matches!(advice.game, GameType::Farbe(_)), "seed {seed}");
        }

        // Live advice, with whatever seed and budget the session has.
        let mut state = BiddingAdviceState::default();
        state.request(key);
        let job = BiddingAdviceJob::new(key, view.clone(), BUDGET, seed ^ 0xABCD, None);
        assert!(state.accept(key, job.run(None)));
        let BiddingAdviceView::Ready(live) = state.view(Some(key)) else {
            panic!("seed {seed}: no advice");
        };
        assert_eq!(
            (live.limit, live.game, live.hand),
            (limit, advice.game, advice.hand),
            "seed {seed}"
        );

        // The drill "Reizen nach Blattwert".
        let drill = moments_of(&view, seed + 7, &[PreTheme::BidLimit], &mut HashSet::new());
        assert_eq!(drill.len(), 1, "seed {seed}");
        assert_eq!(drill[0].better, PreAnswer::Limit(limit), "seed {seed}");

        // The review of the recommended and of the other choice.
        let go = view
            .legal_actions
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Bid(_) | Action::Hold))
            .unwrap();
        let value = match go {
            Action::Bid(v) => v,
            _ => view.bid,
        };
        let recommended = policy::bid(limit, view.bid, &view.legal_actions);
        assert_eq!(recommended == Action::Pass, value > limit, "seed {seed}");
        let reviewed = compare(&view, recommended, BUDGET, seed ^ 0x55, None, &[], None).unwrap();
        let PrePlayAdvice::Bidding(after) = &reviewed.advice else {
            panic!("seed {seed}: bidding advice");
        };
        assert_eq!(after.limit, limit, "seed {seed}");
        let explanation = skat_coach::advise(&view, BUDGET, seed ^ 0x99, None).unwrap();
        let rating = skat_coach::review(&explanation, recommended).unwrap();
        assert_ne!(rating.chosen.judgement, Judgement::Weak, "seed {seed}");
        if value > limit {
            // Bidding on a hand that should pass is never the better choice.
            let option = explanation.option(go).unwrap();
            assert_ne!(option.judgement, Judgement::Best, "seed {seed}");
        }

        // The old answer (main: the game reaches the bid in 80 % of Skats).
        let old_budget = Budget {
            samples: 16,
            ..BUDGET
        };
        let old = evaluate(&view, old_budget, seed, None)
            .unwrap()
            .recommendation()
            .unwrap();
        let rule = plan.rule.limit;
        passes += u32::from(limit == 0);
        old_passes += u32::from(old.limit == 0);
        rule_bids += u32::from(rule != 0);
        let seat = match view.seat {
            Seat::Vorhand => "V",
            Seat::Mittelhand => "M",
            Seat::Hinterhand => "H",
        };
        let cards: Vec<String> = view.hand.iter().map(|c| format!("{c:?}")).collect();
        rows += &format!(
            "| {seed} | {seat} | {} | {} ({} %) | {} ({} %) | {rule} |\n",
            cards.join(" "),
            label(old.limit, old.game, old.hand),
            (old.estimate.win_chance * 100.0).round(),
            label(limit, advice.game, advice.hand),
            advice.win_percent,
        );
    }
    println!("{rows}");
    println!("Passe: old {old_passes} %, new {passes} %; rules of thumb bid {rule_bids} %");
    assert!((5..=90).contains(&passes), "{passes}");
}
