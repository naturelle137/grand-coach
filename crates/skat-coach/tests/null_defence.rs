// SPDX-License-Identifier: EUPL-1.2

//! The card and reason of a Null defender over 40 seeded Null and Null Ouvert
//! games chosen by the rules of thumb (#864).

use skat_analysis::double_dummy::{Position, Solver, TrickClass};
use skat_analysis::null_defence::Why;
use skat_analysis::reading::Likelihood;
use skat_analysis::{Budget, Meter, analyze};
use skat_coach::{CardDebrief, card_debrief, explain};
use skat_core::{Action, Card, Game, GameType, PlayerView, Seat, Suit};

#[path = "support/null_game.rs"]
mod support;
use support::null_game;

const BUDGET: Budget = Budget {
    samples: 48,
    nodes_per_task: 50_000_000,
};

/// The declarer's simple play: the highest card that stays under.
fn declarer_card(view: &PlayerView) -> Action {
    let led = view.current_trick.led();
    let mut cards: Vec<Card> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect();
    cards.sort_by_key(|c| c.index() % 8);
    let pick = match led {
        None => cards[0],
        Some(led) if cards[0].suit() != led.suit() => *cards.last().unwrap(),
        Some(led) => {
            let best = view
                .current_trick
                .cards
                .iter()
                .flatten()
                .copied()
                .filter(|c| c.suit() == led.suit())
                .max_by_key(|c| c.index())
                .unwrap();
            cards
                .iter()
                .rev()
                .copied()
                .find(|c| c.index() < best.index())
                .unwrap_or(cards[0])
        }
    };
    Action::Play(pick)
}

/// Whether the Null is beaten double-dummy on the real deal after `card`.
fn beaten(game: &Game, card: Card) -> bool {
    let mut pos = Position::from_omniscient(&game.omniscient_view()).unwrap();
    let declarer = pos.declarer;
    pos.play(card);
    pos.declarer_tricks > 0
        || Solver::new(GameType::Null, declarer)
            .solve(&pos, &mut Meter::new(u64::MAX, None))
            .unwrap()
            .tricks
            != TrickClass::None
}

/// What the reason calls certain about the declarer's hand is true on the
/// real deal.
fn assert_certain_is_true(game: &Game, view: &PlayerView, why: &Why) {
    let declarer = view.declarer.unwrap();
    let hand = game.omniscient_view().hands[declarer.index()];
    let suit_of = |suit: Suit| hand & suit.cards();
    let certain = |l: &Option<Likelihood>| matches!(l, None | Some(Likelihood::Certain));
    let ok = match why {
        Why::GoOver { suit, likelihood } if certain(likelihood) => !suit_of(*suit).is_empty(),
        Why::DeclarerVoid { suit, likelihood } if certain(likelihood) => suit_of(*suit).is_empty(),
        Why::KeepHigh {
            likelihood: None, ..
        } => {
            let trick = view.current_trick;
            let leader = trick.leader.unwrap();
            (0..trick.len()).any(|i| Seat::from_index(leader.index() + i) == declarer)
                || suit_of(trick.led().unwrap().suit()).is_empty()
        }
        _ => true,
    };
    assert!(ok, "{why:?} with the declarer holding {hand:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn forty_seeded_null_games_name_a_card_with_a_reason() {
    let mut games = 0;
    let (mut requests, mut named, mut missed, mut winnable, mut disputed) = (0, 0, 0, 0, 0);
    let mut kinds = std::collections::BTreeMap::<String, u32>::new();
    let mut times = Vec::new();
    let trace = std::env::var_os("GRAND_COACH_NULL_TRACE").is_some();
    for seed in 8_640_000.. {
        let Some((mut game, declarer, ouvert)) = null_game(seed) else {
            continue;
        };
        games += 1;
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let action = if seat == declarer {
                declarer_card(&view)
            } else {
                let start = std::time::Instant::now();
                let advice = skat_coach::null_defence(&view, None, BUDGET, seed, None)
                    .expect("advice at every defender decision");
                times.push(start.elapsed());
                let defence = advice.defence.unwrap();
                assert!(view.legal_actions.contains(&Action::Play(advice.card)));
                if view.legal_actions.len() > 1 {
                    requests += 1;
                    named += u32::from(!matches!(defence.why, Why::Equal { .. }));
                    let kind = format!("{:?}", defence.why);
                    let kind = kind.split([' ', '{']).next().unwrap().to_string();
                    *kinds.entry(kind).or_default() += 1;
                    let can = view
                        .legal_actions
                        .iter()
                        .any(|a| matches!(a, Action::Play(c) if beaten(&game, *c)));
                    assert_certain_is_true(&game, &view, &defence.why);
                    let hands = beaten(&game, advice.card);
                    winnable += u32::from(can);
                    missed += u32::from(can && !hands);
                    let analysis = analyze(&view, BUDGET, seed, None).unwrap();
                    let explanation = explain(&view, &analysis).unwrap();
                    let disputes = matches!(
                        card_debrief(&explanation, Action::Play(advice.card), None),
                        Some(CardDebrief::Better { .. })
                    );
                    disputed += u32::from(disputes);
                    if trace {
                        let all = game.omniscient_view();
                        eprintln!(
                            "seed {seed} ouvert={ouvert} seat={seat:?} declarer={declarer:?} \
                             hands={:?} trick={:?} -> {:?} {:?} {:?} can={can} kept={hands} disputed={disputes}",
                            all.hands,
                            view.current_trick.cards,
                            advice.card,
                            defence.why,
                            defence.outlook
                        );
                    }
                }
                Action::Play(advice.card)
            };
            game.apply(action).unwrap();
        }
        if games == 40 {
            break;
        }
    }
    times.sort();
    let (median, slowest) = (times[times.len() / 2], times[times.len() - 1]);
    eprintln!(
        "games={games} requests={requests} named={named} winnable={winnable} missed={missed} \
         disputed={disputed} median={median:?} slowest={slowest:?} {kinds:?}"
    );
    assert!(named * 10 >= requests * 9);
    assert!(missed * 20 <= winnable.max(1));
    assert!(disputed * 20 <= requests);
}
