// SPDX-License-Identifier: EUPL-1.2

//! Legal seeded Null and Null Ouvert decisions through the coach comparison.
use skat_analysis::{Budget, analyze, debrief::sampled_divergences};
use skat_coach::{CardDebrief, card_debrief, explain};
use skat_core::{Action, Announcement, Game, GameType, Phase, RuleConfig};

#[test]
fn twelve_seeded_null_reviews_name_supported_alternatives() {
    let budget = Budget {
        samples: 24,
        nodes_per_task: 200_000,
    };
    let mut counts = [[0usize; 2]; 2];
    let mut better = 0;
    let mut explained = 0;
    let mut recommended = 0;
    for ouvert in [false, true] {
        let o = usize::from(ouvert);
        for seed in [4, 23, 123, 129, 190, 330, 383] {
            let mut game = Game::new(seed, RuleConfig::default());
            while let Some(seat) = game.current_seat() {
                let view = game.view(seat);
                let role = usize::from(view.declarer != Some(seat));
                if view.phase == Phase::Spiel
                    && view.tricks.len() >= 5
                    && view.legal_actions.len() > 1
                    && counts[o][role] < 3
                {
                    let analysis = analyze(&view, budget, 1000 + seed, None).unwrap();
                    let explanation = explain(&view, &analysis).unwrap();
                    if let Some(advice) = skat_coach::null_advice(&view, &explanation) {
                        assert!(view.legal_actions.contains(&Action::Play(advice.card)));
                        assert_eq!(
                            explanation.best().unwrap().action,
                            Action::Play(advice.card)
                        );
                        recommended += 1;
                        let mut uncertain = explanation.clone();
                        uncertain.basis.enumerated = false;
                        uncertain.basis.effective_samples = 19.0;
                        assert!(skat_coach::null_advice(&view, &uncertain).is_none());
                    }
                    let selected = explanation.options.last().unwrap().action;
                    if let Some(initial) = card_debrief(&explanation, selected, None) {
                        let result = match (initial, selected) {
                            (CardDebrief::Better { card, .. }, Action::Play(chosen)) => {
                                assert_ne!(chosen, card);
                                assert!(view.legal_actions.contains(&Action::Play(card)));
                                let paired = sampled_divergences(
                                    &view,
                                    chosen,
                                    card,
                                    budget,
                                    1000 + seed,
                                    None,
                                )
                                .ok();
                                let result =
                                    card_debrief(&explanation, selected, paired.as_ref()).unwrap();
                                better += 1;
                                if matches!(
                                    result,
                                    CardDebrief::Better {
                                        reason: Some(_),
                                        ..
                                    }
                                ) {
                                    explained += 1;
                                }
                                result
                            }
                            (other, _) => other,
                        };
                        assert!(matches!(
                            result,
                            CardDebrief::Unclear | CardDebrief::Better { .. }
                        ));
                        if matches!(
                            result,
                            CardDebrief::Better {
                                reason: Some(_),
                                ..
                            }
                        ) {
                            counts[o][role] += 1;
                        }
                    }
                }
                let action = match view.phase {
                    Phase::Reizen if view.bid == 0 => Action::Bid(18),
                    Phase::Reizen => Action::Pass,
                    Phase::Ansage => Action::Announce(Announcement {
                        ouvert,
                        ..Announcement::plain(GameType::Null)
                    }),
                    Phase::Spiel => {
                        let mut options = view.legal_actions.clone();
                        options.sort_by_key(|a| {
                            if let Action::Play(c) = a {
                                c.rank() as u8
                            } else {
                                0
                            }
                        });
                        if view.declarer == Some(seat) {
                            options[0]
                        } else {
                            *options.last().unwrap()
                        }
                    }
                    _ => view.legal_actions[0],
                };
                game.apply(action).unwrap();
            }
            if counts[o].iter().all(|n| *n >= 3) {
                break;
            }
        }
    }
    assert_eq!(counts, [[3, 3], [3, 3]]);
    assert!(better >= 12);
    assert!(explained >= 12);
    assert!(recommended > 0);
}
