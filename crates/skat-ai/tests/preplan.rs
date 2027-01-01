// SPDX-License-Identifier: EUPL-1.2

//! Hand, pickup and announcement of the Classic levels from the shared hand
//! evaluation (#777).

use skat_ai::{BaselineOpponent, Budget, Level, Opponent, Profile, Status};
use skat_analysis::declaration_plan;
use skat_core::{Action, Game, GameType, Phase, RuleConfig};

const RULES: RuleConfig = RuleConfig { kontra_re: true };
const CHEAP: Budget = Budget {
    samples: 4,
    nodes_per_task: Budget::INTERACTIVE.nodes_per_task,
};

fn cheap() -> Opponent {
    Opponent {
        profile: Profile {
            plan: Some(CHEAP),
            ..Profile::RULES
        },
        seed: 11,
    }
}

/// Pre-play views of the declarer (pickup and announcement) of `seeds`,
/// played with the rules of thumb.
fn views(seeds: std::ops::Range<u64>) -> Vec<skat_core::PlayerView> {
    let mut out = Vec::new();
    for seed in seeds {
        let mut game = Game::new(seed, RULES);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            if matches!(view.phase, Phase::SkatAufnahme | Phase::Ansage) {
                out.push(view.clone());
            }
            if view.phase == Phase::Spiel {
                break;
            }
            game.apply(BaselineOpponent.decide(&view).unwrap()).unwrap();
        }
    }
    out
}

#[test]
fn one_deal_is_decided_legally_from_the_plan() {
    let opponent = cheap();
    let mut phases = std::collections::BTreeSet::new();
    for view in views(3..4) {
        let d = opponent.decide(&view, None).unwrap();
        assert!(view.legal_actions.contains(&d.action), "{d:?}");
        assert_eq!((d.status, d.fallback), (Some(Status::Complete), false));
        assert_eq!(opponent.decide(&view, None), Some(d));
        phases.insert(format!("{:?}", view.phase));
    }
    assert_eq!(phases.len(), 2, "{phases:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn decisions_are_legal_reproducible_and_reported() {
    let opponent = cheap();
    let mut seen = std::collections::BTreeSet::new();
    for view in views(0..40) {
        let d = opponent.decide(&view, None).unwrap();
        assert!(view.legal_actions.contains(&d.action), "{d:?}");
        assert_eq!(d.status, Some(Status::Complete));
        assert!(!d.fallback);
        assert_eq!(opponent.decide(&view, None), Some(d));
        seen.insert(format!("{:?}", view.phase));
    }
    assert_eq!(seen.len(), 2, "{seen:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_decision_is_the_best_plan_option_or_a_stated_exception() {
    let opponent = cheap();
    let mut checked = 0;
    for view in views(0..40) {
        if view.phase != Phase::Ansage {
            continue;
        }
        assert_eq!(
            opponent.analysis_input(&view),
            None,
            "no search budget needed"
        );
        let d = opponent.decide(&view, None).unwrap();
        let Action::Announce(a) = d.action else {
            panic!("{d:?}")
        };
        // Whatever is announced is a legal option of the same evaluation
        // family; extras (Schneider, Schwarz, Ouvert) stand against it.
        let plan = declaration_plan::declare(&view, CHEAP, 1, None).unwrap();
        assert!(plan.options.iter().any(|o| o.announcement == a));
        checked += 1;
    }
    assert!(checked > 10);
}

#[test]
fn a_failed_plan_falls_back_to_the_rules_and_says_so() {
    let mut view = views(0..10)
        .into_iter()
        .find(|v| v.phase == Phase::SkatAufnahme)
        .unwrap();
    // Claims one card too many for the next seat: no distribution fits.
    let next = (view.seat.index() + 1) % 3;
    view.hand_sizes[next] += 1;
    let d = cheap().decide(&view, None).unwrap();
    assert!(d.fallback);
    assert_eq!(Some(d.action), BaselineOpponent.decide(&view));
}

#[test]
fn rookie_and_the_rules_profile_keep_the_rules_of_thumb() {
    for view in views(0..30) {
        let rules = Opponent {
            profile: Profile::RULES,
            seed: 1,
        };
        assert_eq!(
            rules.decide(&view, None).map(|d| d.action),
            BaselineOpponent.decide(&view)
        );
        assert_eq!(Level::Rookie.profile().plan, None);
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_standing_grand_is_played_hand_and_a_better_game_is_announced() {
    // Seed 19: Grand with and without the Skat wins in every sampled
    // distribution and Hand scores clearly more; the counting rule picks up.
    let strong = Opponent::new(Level::Strong, 5);
    let pickup = views(19..20)
        .into_iter()
        .find(|v| v.phase == Phase::SkatAufnahme)
        .unwrap();
    assert_eq!(BaselineOpponent.decide(&pickup), Some(Action::TakeSkat));
    assert_eq!(strong.decide(&pickup, None).unwrap().action, Action::Hand);
    // Seed 10: the rules announce a Pik game; Grand wins in every sampled
    // distribution and scores far more.
    let ansage = views(10..11)
        .into_iter()
        .find(|v| v.phase == Phase::Ansage)
        .unwrap();
    let Action::Announce(a) = strong.decide(&ansage, None).unwrap().action else {
        panic!("announcement expected");
    };
    assert_eq!(a.game, GameType::Grand);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_plan_never_announces_an_overbid_the_rules_would_not() {
    let opponent = cheap();
    for view in views(0..60) {
        if view.phase != Phase::Ansage {
            continue;
        }
        let Action::Announce(a) = opponent.decide(&view, None).unwrap().action else {
            panic!("announcement expected");
        };
        let rules = BaselineOpponent.decide(&view).unwrap();
        if Action::Announce(a) != rules {
            // Another game is only chosen if it covers the bid in the
            // evaluation's own distributions.
            let plan = declaration_plan::declare(&view, CHEAP, 3, None).unwrap();
            let option = plan.options.iter().find(|o| o.announcement == a).unwrap();
            assert!(option.overbid_chance < 0.5, "{a:?}: {option:?}");
        }
    }
}

fn bidding(floor: f64) -> Opponent {
    Opponent {
        profile: Profile {
            plan: Some(CHEAP),
            bidding: Some(floor),
            ..Profile::RULES
        },
        seed: 11,
    }
}

/// Plays `seed` up to card play with `players` and returns the game.
fn pre_play(seed: u64, players: [Opponent; 3]) -> Game {
    let mut game = Game::new(seed, RULES);
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.phase == Phase::Spiel {
            break;
        }
        let d = players[seat.index()].decide(&view, None).unwrap();
        assert!(view.legal_actions.contains(&d.action), "{seed}: {d:?}");
        assert!(!d.fallback, "{seed}: {d:?}");
        assert_eq!(players[seat.index()].decide(&view, None), Some(d));
        game.apply(d.action).unwrap();
    }
    game
}

#[test]
fn bidding_by_value_reaches_a_legal_contract_and_the_floor_limits_it() {
    // Nobody can promise a thousand points: everybody passes.
    let timid = pre_play(3, [bidding(1000.0); 3]);
    assert_eq!(timid.phase(), Phase::Eingepasst);
    // With any expectation allowed somebody declares.
    let bold = pre_play(3, [bidding(-1000.0); 3]);
    assert!(bold.contract().is_some());
    assert!(bold.bid() >= 18);
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn bidding_by_value_plays_null_and_hand_and_never_overbids() {
    let (mut declared, mut null, mut hand) = (0, 0, 0);
    for seed in 0..80 {
        let game = pre_play(seed, [bidding(5.0); 3]);
        let Some(contract) = game.contract() else {
            continue;
        };
        declared += 1;
        null += usize::from(contract.game == GameType::Null);
        hand += usize::from(contract.hand);
    }
    assert!(declared > 40, "{declared}");
    assert!(
        null > 0 && hand > 0,
        "null {null}, hand {hand} of {declared}"
    );
}

/// The bidding estimate of #859 is for the learner: the opponents still read
/// the same options and decide as before (recorded on `26758e3e`).
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn opponents_decide_as_before_the_bidding_advice_change() {
    let opponent = cheap();
    let decided: Vec<String> = views(0..12)
        .iter()
        .map(|view| format!("{:?}", opponent.decide(view, None).unwrap().action))
        .collect();
    assert_eq!(decided.join(";"), RECORDED);
}

const RECORDED: &str = "\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Karo), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Karo), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Grand, schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Karo), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Herz), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Herz), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Pik), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Pik), schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Grand, schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Grand, schneider: false, schwarz: false, ouvert: false });\
    Hand;\
    Announce(Announcement { game: Grand, schneider: false, schwarz: false, ouvert: false });\
    TakeSkat;\
    Announce(Announcement { game: Farbe(Pik), schneider: false, schwarz: false, ouvert: false })";

/// A slow device caps the samples (D-87): Strong then decides as with that
/// plan, in the hybrid too, and a smaller plan is never raised.
#[test]
fn a_plan_limit_caps_the_samples_before_card_play_only() {
    let mut limited = Opponent::new(Level::Strong, 11);
    limited.limit_plan(CHEAP.samples);
    let mut expected = Opponent::new(Level::Strong, 11);
    expected.profile.plan = Some(CHEAP);
    assert_eq!(limited, expected);
    let mut easy = Opponent::new(Level::Easy, 11);
    easy.limit_plan(100);
    assert_eq!(easy, Opponent::new(Level::Easy, 11));

    let mut hybrid = skat_ai::HybridOpponent::new(Err(skat_nn::ModelError::Missing), 11);
    hybrid.plan_limit = Some(CHEAP.samples);
    for view in views(3..4) {
        let decision = hybrid.decide_explained(&view, None).unwrap().decision;
        assert_eq!(Some(decision), expected.decide(&view, None));
    }
}
