// SPDX-License-Identifier: EUPL-1.2

//! Share of clear-gap card debriefs that fall back to "reason unknown" over
//! 20 seeded full games with scripted weaker cards (#791). Run with
//! `cargo test -p skat-coach --release --test card_reason_share -- --ignored --nocapture`
//! to see the printed share and the top list of unexplained gaps. Measured
//! with 64 samples: before #791 69 of 80 gaps (86 %) had no reason (only
//! `cut` was named); after, 1 of 80 (1 %).
use std::collections::BTreeMap;

use skat_analysis::{Budget, analyze, debrief::sampled_divergences};
use skat_coach::{CardDebrief, card_debrief, explain};
use skat_core::{Action, Announcement, Game, GameType, Phase, RuleConfig, Suit};

fn kind(game: GameType) -> &'static str {
    match game {
        GameType::Null => "null",
        GameType::Grand => "grand",
        GameType::Farbe(_) => "suit",
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn twenty_seeded_games_leave_few_card_gaps_unexplained() {
    let budget = Budget {
        samples: 64,
        nodes_per_task: 200_000,
    };
    let games = [
        GameType::Farbe(Suit::Herz),
        GameType::Grand,
        GameType::Null,
        GameType::Farbe(Suit::Kreuz),
    ];
    let mut by_reason: BTreeMap<String, usize> = BTreeMap::new();
    let mut unexplained: BTreeMap<String, usize> = BTreeMap::new();
    let (mut better, mut unknown) = (0usize, 0usize);
    for seed in 0..20u64 {
        let game_type = games[seed as usize % games.len()];
        let mut game = Game::new(seed, RuleConfig::default());
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let action = match view.phase {
                Phase::Reizen if view.bid == 0 => Action::Bid(18),
                Phase::Reizen => Action::Pass,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                Phase::Spiel if view.legal_actions.len() > 1 => {
                    let analysis = analyze(&view, budget, 1000 + seed, None).unwrap();
                    let explanation = explain(&view, &analysis).unwrap();
                    let selected = explanation.options.last().unwrap().action;
                    if let (Some(CardDebrief::Better { card, .. }), Action::Play(chosen)) =
                        (card_debrief(&explanation, selected, None), selected)
                    {
                        let paired =
                            sampled_divergences(&view, chosen, card, budget, 1000 + seed, None)
                                .ok();
                        let Some(CardDebrief::Better { reason, .. }) =
                            card_debrief(&explanation, selected, paired.as_ref())
                        else {
                            unreachable!()
                        };
                        better += 1;
                        match reason {
                            Some(r) => *by_reason.entry(r.detector_id().into()).or_default() += 1,
                            None => {
                                unknown += 1;
                                let role = if view.declarer == Some(seat) {
                                    "decl"
                                } else {
                                    "def"
                                };
                                let g = view.contract.unwrap().game;
                                let lead = if view.current_trick.led().is_none() {
                                    "lead"
                                } else {
                                    "follow"
                                };
                                let tr = |c| if g.is_trump(c) { "T" } else { "s" };
                                *unexplained
                                    .entry(format!(
                                        "{} {role} {lead} chosen={} best={}",
                                        kind(g),
                                        tr(chosen),
                                        tr(card)
                                    ))
                                    .or_default() += 1;
                            }
                        }
                    }
                    selected
                }
                _ => view.legal_actions[0],
            };
            game.apply(action).unwrap();
        }
    }
    println!("clear-gap card debriefs: {better}, unexplained: {unknown}");
    println!(
        "share unexplained: {:.1} %",
        100.0 * unknown as f64 / better.max(1) as f64
    );
    println!("by reason: {by_reason:?}");
    let mut top: Vec<_> = unexplained.into_iter().collect();
    top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    println!("top unexplained: {top:#?}");
    assert!(better >= 40, "too few clear gaps: {better}");
    assert!(unknown * 5 <= better, "unexplained share above 20 %");
}
