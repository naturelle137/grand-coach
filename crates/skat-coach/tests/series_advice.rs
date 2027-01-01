// SPDX-License-Identifier: EUPL-1.2

//! Series-aware bidding and declaration advice (#778): the options are ranked
//! by the probability of finishing first (`docs/series-objective.md`), so the
//! advice differs from the single game exactly where that ranking differs:
//! risk when far behind, safety with a lead. Free series and practice pass no
//! standing and keep the single-game advice.

use skat_analysis::Budget;
use skat_analysis::declaration_plan::{DeclarationOption, DeclarationPlan, declare};
use skat_analysis::hand_plan::{
    BidOption, Candidate, HandPlan, ModeEstimate, PlanStatus, RuleChoice, evaluate,
};
use skat_analysis::preplay::Range;
use skat_analysis::series_odds::{Change, MIN_GAIN, first_place_chances};
use skat_coach::bidding::{advise, advise_in_series};
use skat_coach::declaration::{
    advise as advise_declaration, advise_in_series as declare_in_series,
};
use skat_coach::series::{Chance, Gap, SeriesReason, Standing};
use skat_core::{Announcement, CardSet, Game, GameType, RuleConfig, Seat, Suit};

#[path = "support/declaration.rs"]
#[allow(dead_code)]
mod support;

const BUDGET: Budget = Budget {
    samples: 4,
    nodes_per_task: 100_000_000,
};

fn standing(totals: [i32; 3], after: u32) -> Standing {
    Standing {
        totals,
        own: Seat::Vorhand,
        after,
    }
}

/// Outcomes of the learner as declarer; the opponents stay at 0.
fn outcomes(rows: &[(f64, i32)]) -> Vec<Change> {
    rows.iter()
        .map(|&(weight, own)| Change {
            weight,
            points: [own, 0, 0],
        })
        .collect()
}

fn mean(changes: &[Change]) -> f64 {
    changes
        .iter()
        .map(|c| c.weight * f64::from(c.points[0]))
        .sum()
}

fn win(changes: &[Change]) -> f64 {
    changes
        .iter()
        .filter(|c| c.points[0] > 0)
        .map(|c| c.weight)
        .sum()
}

fn estimate(hand: bool, changes: &[Change]) -> ModeEstimate {
    ModeEstimate {
        hand,
        limit: 18,
        value: Range { low: 18, high: 18 },
        win_chance: win(changes),
        expected_score: mean(changes),
        std_error: 0.0,
        samples: 8,
    }
}

fn candidate(game: GameType, hand: bool, changes: Vec<Change>) -> Candidate {
    let (pickup, hand_mode) = if hand {
        (None, Some(estimate(true, &changes)))
    } else {
        (Some(estimate(false, &changes)), None)
    };
    Candidate {
        game,
        spitzen: None,
        trumpf: CardSet::EMPTY,
        standing: CardSet::EMPTY,
        losers: CardSet::EMPTY,
        pickup,
        hand: hand_mode,
        pickup_changes: if hand { Vec::new() } else { changes.clone() },
        hand_changes: if hand { changes } else { Vec::new() },
    }
}

/// A safe Kreuz game and a risky Grand Hand.
fn bidding_plan(safe: Vec<Change>, risky: Vec<Change>) -> HandPlan {
    // Both pay at 18; the single game's better one names the game there.
    let (game, hand, best) = if mean(&safe) >= mean(&risky) {
        (GameType::Farbe(Suit::Kreuz), false, &safe)
    } else {
        (GameType::Grand, true, &risky)
    };
    let bids = vec![BidOption {
        bid: 18,
        game,
        hand,
        win_chance: win(best),
        expected_score: mean(best),
        std_error: 0.0,
    }];
    HandPlan {
        reached: Vec::new(),
        bids,
        seat: Seat::Vorhand,
        status: PlanStatus::Complete,
        planned: 8,
        finished: 8,
        seed: 1,
        candidates: vec![
            candidate(GameType::Farbe(Suit::Kreuz), false, safe),
            candidate(GameType::Grand, true, risky),
        ],
        rule: RuleChoice {
            game: GameType::Farbe(Suit::Kreuz),
            limit: 18,
            hand: false,
        },
    }
}

fn option(announcement: Announcement, changes: Vec<Change>) -> DeclarationOption {
    let e = estimate(false, &changes);
    DeclarationOption {
        announcement,
        spitzen: None,
        win_chance: e.win_chance,
        overbid_chance: 0.0,
        value: e.value,
        expected_score: e.expected_score,
        std_error: 0.0,
        samples: 8,
        changes,
    }
}

fn declaration_plan(safe: Vec<Change>, risky: Vec<Change>) -> DeclarationPlan {
    let mut options = vec![
        option(Announcement::plain(GameType::Farbe(Suit::Kreuz)), safe),
        option(Announcement::plain(GameType::Grand), risky),
    ];
    options.sort_by(|a, b| b.expected_score.total_cmp(&a.expected_score));
    DeclarationPlan {
        seat: Seat::Vorhand,
        hand_game: false,
        bid: 18,
        status: PlanStatus::Complete,
        planned: 8,
        finished: 8,
        options,
    }
}

// Reference case "far behind": the safe game has the higher mean and never
// wins the series; the risky one wins it a quarter of the time.
fn behind_case() -> (Vec<Change>, Vec<Change>) {
    (
        outcomes(&[(1.0, 40)]),
        outcomes(&[(0.25, 150), (0.75, -50)]),
    )
}

// Reference case "comfortable lead": the risky game has the higher mean but
// puts the lead at stake.
fn lead_case() -> (Vec<Change>, Vec<Change>) {
    (outcomes(&[(1.0, 20)]), outcomes(&[(0.5, 200), (0.5, -120)]))
}

#[test]
fn far_behind_in_the_last_game_the_bidding_advice_takes_the_risk() {
    let (safe, risky) = behind_case();
    assert!(mean(&safe) > mean(&risky));
    let plan = bidding_plan(safe, risky);
    let single = advise(&plan).unwrap();
    assert_eq!(
        (single.game, single.hand),
        (GameType::Farbe(Suit::Kreuz), false)
    );
    assert_eq!(single.series, None);

    let s = standing([-60, 40, 0], 0);
    let a = advise_in_series(&plan, Some(&s)).unwrap();
    assert_eq!((a.game, a.hand), (GameType::Grand, true));
    let series = a.series.expect("the advice differs from the single game");
    assert_eq!(series.gap, Gap::Behind(100));
    assert_eq!(series.games_left, 1);
    assert_eq!(series.chance, Chance::Open);
    assert_eq!(series.reason, SeriesReason::Risk);
    assert_eq!(series.single_win_percent, 100);
}

#[test]
fn with_a_lead_the_bidding_advice_plays_safe() {
    let (safe, risky) = lead_case();
    assert!(mean(&risky) > mean(&safe));
    let plan = bidding_plan(safe, risky);
    let single = advise(&plan).unwrap();
    assert_eq!((single.game, single.hand), (GameType::Grand, true));

    let s = standing([100, 0, 0], 0);
    let a = advise_in_series(&plan, Some(&s)).unwrap();
    assert_eq!((a.game, a.hand), (GameType::Farbe(Suit::Kreuz), false));
    let series = a.series.expect("the advice differs from the single game");
    assert_eq!(series.gap, Gap::Ahead(100));
    assert_eq!(series.chance, Chance::Good);
    assert_eq!(series.reason, SeriesReason::Safety);
}

#[test]
fn far_behind_the_declaration_advice_takes_the_risk_and_a_lead_plays_safe() {
    let (safe, risky) = behind_case();
    let plan = declaration_plan(safe, risky);
    let single = advise_declaration(&plan, CardSet::EMPTY).unwrap();
    assert_eq!(single.announcement.game, GameType::Farbe(Suit::Kreuz));
    let a = declare_in_series(&plan, CardSet::EMPTY, Some(&standing([-60, 40, 0], 0))).unwrap();
    assert_eq!(a.announcement.game, GameType::Grand);
    let series = a.series.expect("differs");
    assert_eq!(series.reason, SeriesReason::Risk);
    assert_eq!(series.gap, Gap::Behind(100));
    assert!(a.other.is_some_and(|o| !o.close));

    let (safe, risky) = lead_case();
    let plan = declaration_plan(safe, risky);
    let single = advise_declaration(&plan, CardSet::EMPTY).unwrap();
    assert_eq!(single.announcement.game, GameType::Grand);
    let a = declare_in_series(&plan, CardSet::EMPTY, Some(&standing([90, 0, 0], 1))).unwrap();
    assert_eq!(a.announcement.game, GameType::Farbe(Suit::Kreuz));
    let series = a.series.expect("differs");
    assert_eq!(series.reason, SeriesReason::Safety);
    assert_eq!(series.gap, Gap::Ahead(90));
    assert_eq!(series.games_left, 2);
}

#[test]
fn an_even_series_early_and_a_free_series_keep_the_single_game_advice() {
    let (safe, risky) = behind_case();
    let plan = bidding_plan(safe.clone(), risky.clone());
    let single = advise(&plan).unwrap();
    // No standing (free series, practice): the very same advice.
    assert_eq!(advise_in_series(&plan, None).unwrap(), single);
    // Where both options give the same chance of first place, nothing changes.
    let same = bidding_plan(safe.clone(), safe);
    assert_eq!(
        advise_in_series(&same, Some(&standing([-60, 40, 0], 0))).unwrap(),
        advise(&same).unwrap()
    );
}

/// Eighty seeded end-of-series positions: forty deals (most hands pass), each once far behind
/// and once with a lead in the last game. The advice is the single-game
/// advice unless the first-place ranking prefers another option.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn seeded_end_of_series_positions_follow_the_first_place_ranking() {
    let (mut behind, mut ahead) = (0, 0);
    let mut checked = 0;
    for seed in 1..=40u64 {
        let view = Game::new(seed, RuleConfig::default()).view(Seat::Vorhand);
        let plan = evaluate(&view, BUDGET, seed, None).expect("a bidding view");
        let single = advise(&plan).unwrap();
        let ranked = plan.ranked();
        for s in [standing([-100, 0, 0], 0), standing([150, 0, 0], 0)] {
            // Passing (nobody's points change) is an option beside the games.
            let mut options: Vec<&[Change]> = ranked
                .iter()
                .map(|(g, m)| plan.candidate(*g).unwrap().changes(m.hand))
                .collect();
            let passing: Vec<Change> = options[0]
                .iter()
                .map(|c| Change {
                    weight: c.weight,
                    points: [0; 3],
                })
                .collect();
            options.push(&passing);
            let chances = first_place_chances(&s, &options);
            let pass = ranked.len();
            let play = (0..pass).fold(0, |b, i| if chances[i] > chances[b] { i } else { b });
            let base = if single.limit == 0 {
                pass
            } else {
                ranked
                    .iter()
                    .position(|(g, m)| (*g, m.hand) == (single.game, single.hand))
                    .unwrap()
            };
            let best = if chances[pass] - chances[play] >= MIN_GAIN {
                pass
            } else {
                play
            };
            let expect_differs = chances[best] - chances[base] >= MIN_GAIN;
            let a = advise_in_series(&plan, Some(&s)).unwrap();
            checked += 1;
            if expect_differs {
                if s.totals[0] < 0 {
                    behind += 1;
                } else {
                    ahead += 1;
                }
                match ranked.get(best) {
                    Some(&(game, m)) => {
                        assert_eq!((a.game, a.hand), (game, m.hand), "seed {seed} {s:?}");
                    }
                    None => assert_eq!(a.limit, 0, "pass, seed {seed} {s:?}"),
                }
                let series = a.series.expect("differs");
                assert_eq!(series.games_left, 1);
                assert_eq!(series.gap, s.gap());
            } else {
                assert_eq!(a, single, "seed {seed} {s:?}: unchanged single-game advice");
            }
        }
    }
    assert_eq!(checked, 80);
    // Both directions occur on real hands: chasing from behind and playing
    // it safe with a lead.
    assert!(behind > 0 && ahead > 0, "behind {behind}, ahead {ahead}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn seeded_declaration_positions_follow_the_first_place_ranking() {
    for seed in 1..=4u64 {
        let f = support::at_ansage(Game::new(seed, RuleConfig::default()), None, "seed");
        let plan = declare(&f.view, BUDGET, seed, None).expect("an Ansage view");
        let single = advise_declaration(&plan, f.view.hand).unwrap();
        for s in [standing([-100, 0, 0], 0), standing([150, 0, 0], 1)] {
            let options: Vec<&[Change]> =
                plan.options.iter().map(|o| o.changes.as_slice()).collect();
            let chances = first_place_chances(&s, &options);
            let best =
                (0..chances.len()).fold(0, |b, i| if chances[i] > chances[b] { i } else { b });
            let a = declare_in_series(&plan, f.view.hand, Some(&s)).unwrap();
            if chances[best] - chances[0] >= MIN_GAIN {
                assert_eq!(a.announcement, plan.options[best].announcement);
                assert!(a.series.is_some());
            } else {
                assert_eq!(a, single);
            }
        }
    }
}
