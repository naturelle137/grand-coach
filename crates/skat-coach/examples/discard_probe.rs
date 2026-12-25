// SPDX-License-Identifier: EUPL-1.2

//! Discard advice measurement on seeded pickup hands (#828).
//!
//! `cargo run --release -p skat-coach --example discard_probe -- [HANDS] [FIRST_SEED]`
//!
//! The evaluation is independent of the advice and shares only the rule
//! engine with it: every suit game and Grand is played out by the rules of
//! thumb at every seat and every Null is solved open-handed (the rules of
//! thumb hardly defend a Null), first every pair and game in [`SCREEN`]
//! evidence-weighted deals, then the shortlist
//! (the best candidates, the best that keep every trump, Bube and Ass, and
//! the named one) in [`WORLDS`] further deals, all from seeds the advice
//! never uses. The cost of a named choice is the mean Seeger-Fabian score of
//! the best of the shortlist minus its own, on the same [`WORLDS`] deals.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use skat_analysis::declaration_plan::coach_plan;
use skat_analysis::double_dummy::{Position, Stakes, solve};
use skat_analysis::sampling::HiddenCards;
use skat_analysis::{Budget, Meter, baseline, evidence, policy};
use skat_coach::{DiscardAdvice, advise, declaration};
use skat_core::{
    Action, Announcement, Call, CardSet, Contract, Deal, Game, GameType, Phase, PlayerView, Rank,
    RuleConfig, Trick, spitzen,
};

/// Deals that screen every candidate.
const SCREEN: usize = 2000;
/// Deals that score the shortlist.
const WORLDS: usize = 24_000;
/// Of those, the deals in which Null is solved.
const NULL_SCREEN: usize = 200;
const NULL_WORLDS: usize = 2000;
/// Seed of the evaluation deals, plus the hand's seed.
const EVALUATION_SEED: u64 = 9_000_000;

type Choice = (CardSet, GameType, bool);

/// Every choice the advice shows: the named one first, then those it calls
/// equally good.
fn shown(advice: &DiscardAdvice) -> Vec<Choice> {
    std::iter::once(&advice.best)
        .chain(&advice.equal)
        .map(|c| (c.cards, c.game, c.ouvert))
        .collect()
}

/// The first `count` hands from `first` whose rules-of-thumb bidding reaches
/// a discard.
fn pickups(first: u64, count: usize) -> Vec<(u64, PlayerView)> {
    let mut found = Vec::new();
    let mut seed = first;
    while found.len() < count {
        let mut game = Game::new(seed, RuleConfig::default());
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let action = match view.phase {
                Phase::Reizen => policy::bid_rule(&view).map(|r| r.action),
                Phase::SkatAufnahme => Some(Action::TakeSkat),
                Phase::Druecken => {
                    found.push((seed, view));
                    break;
                }
                _ => None,
            };
            let Some(action) = action else { break };
            game.apply(action).unwrap();
        }
        seed += 1;
    }
    found
}

/// Weighted score of every `choice` in every evaluation deal.
struct Evaluation {
    weights: Vec<f64>,
    scores: Vec<Vec<Option<f64>>>,
    choices: Vec<Choice>,
}

fn candidates(view: &PlayerView) -> Vec<Choice> {
    let games = Announcement::all(false).into_iter().filter(|&a| {
        Contract::new(a, false)
            .null_value()
            .is_none_or(|v| v >= view.bid)
    });
    let games: Vec<_> = games.collect();
    view.legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Discard(c) => Some(*c),
            _ => None,
        })
        .flat_map(|cards| games.iter().map(move |a| (cards, a.game, a.ouvert)))
        .collect()
}

fn evaluate(
    view: &PlayerView,
    choices: Vec<Choice>,
    deals: usize,
    null_deals: usize,
    seed: u64,
) -> Evaluation {
    let hidden = HiddenCards::from_view(view).unwrap();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let worlds: Vec<_> = (0..deals).map(|_| hidden.sample(&mut rng)).collect();
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(vec![(0.0, Vec::new()); worlds.len()]);
    std::thread::scope(|scope| {
        let threads = std::env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(4);
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(world) = worlds.get(i) else { break };
                    let weight = evidence::weight(view, world);
                    let skat: CardSet = view.hand.iter().take(2).collect();
                    let mut hands = world.hands;
                    hands[view.seat.index()] = view.hand - skat;
                    let mut start = Game::from_deal(Deal::new(hands, skat).unwrap(), view.config);
                    for record in &view.bidding {
                        start
                            .apply(match record.call {
                                Call::Bid(v) => Action::Bid(v),
                                Call::Hold(_) => Action::Hold,
                                Call::Pass => Action::Pass,
                            })
                            .unwrap();
                    }
                    start.apply(Action::TakeSkat).unwrap();
                    let mut null_values = std::collections::HashMap::new();
                    let scores = choices
                        .iter()
                        .map(|&(cards, game, ouvert)| {
                            if game == GameType::Null {
                                if i >= null_deals {
                                    return None;
                                }
                                let value = *null_values.entry(cards).or_insert_with(|| {
                                    let mut hands = world.hands;
                                    hands[view.seat.index()] = view.hand - cards;
                                    let position = Position {
                                        game,
                                        declarer: view.seat,
                                        hands,
                                        skat: cards,
                                        trick: Trick::default(),
                                        declarer_augen: 0,
                                        declarer_tricks: 0,
                                        tricks_played: 0,
                                    };
                                    solve(&position, &mut Meter::new(100_000_000, None)).unwrap()
                                });
                                let announcement = Announcement {
                                    ouvert,
                                    ..Announcement::plain(game)
                                };
                                let stakes = Stakes {
                                    contract: Contract::new(announcement, false),
                                    bid: view.bid,
                                    spitzen: spitzen(game, view.hand),
                                    kontra: skat_core::KontraLevel::None,
                                };
                                let result = value.settle(view.seat, &stakes);
                                return Some(f64::from(result.seeger_fabian()[view.seat.index()]));
                            }
                            let mut g = start.clone();
                            g.apply(Action::Discard(cards)).unwrap();
                            g.apply(Action::Announce(Announcement {
                                ouvert,
                                ..Announcement::plain(game)
                            }))
                            .unwrap();
                            while let Some(seat) = g.current_seat() {
                                let action = baseline::play(&g.view(seat));
                                g.apply(action).unwrap();
                            }
                            Some(f64::from(
                                g.result().unwrap().seeger_fabian()[view.seat.index()],
                            ))
                        })
                        .collect();
                    rows.lock().unwrap()[i] = (weight, scores);
                }
            });
        }
    });
    let (weights, scores) = rows.into_inner().unwrap().into_iter().unzip();
    Evaluation {
        weights,
        scores,
        choices,
    }
}

impl Evaluation {
    fn index(&self, choice: Choice) -> usize {
        self.choices.iter().position(|&c| c == choice).unwrap()
    }

    fn mean(&self, i: usize) -> f64 {
        let rows = || {
            self.weights
                .iter()
                .zip(&self.scores)
                .filter_map(move |(&w, s)| Some((w, s[i]?)))
        };
        rows().map(|(w, x)| w * x).sum::<f64>() / rows().map(|r| r.0).sum::<f64>()
    }

    /// Mean and two standard errors of `a` minus `b` in the deals with both.
    fn paired(&self, a: usize, b: usize) -> (f64, f64) {
        let rows = || {
            self.weights
                .iter()
                .zip(&self.scores)
                .filter_map(move |(&w, s)| Some((w, s[a]? - s[b]?)))
        };
        let total: f64 = rows().map(|r| r.0).sum();
        let ess = total * total / rows().map(|r| r.0 * r.0).sum::<f64>();
        let gap = rows().map(|(w, d)| w * d).sum::<f64>() / total;
        let variance = rows().map(|(w, d)| w * (d - gap).powi(2)).sum::<f64>() / total;
        (gap, 2.0 * (variance / (ess - 1.0)).sqrt())
    }
}

/// Whether the declaration advice after the named discard names the same
/// game, or names it as a close other game.
fn declaration_agrees(seed: u64, choice: Choice) -> bool {
    let mut game = Game::new(seed, RuleConfig::default());
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        let action = match view.phase {
            Phase::Reizen => policy::bid_rule(&view).unwrap().action,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => Action::Discard(choice.0),
            _ => break,
        };
        game.apply(action).unwrap();
    }
    let view = game.view(game.current_seat().unwrap());
    let plan = coach_plan(&view, Budget::INTERACTIVE, seed * 2 + 7, None).unwrap();
    let advice = declaration::advise(&plan, view.hand).unwrap();
    advice.announcement.game == choice.1
        || advice
            .other
            .is_some_and(|o| o.close && o.announcement.game == choice.1)
}

/// The trumps, Buben and side-suit Asse in `cards`.
fn precious(cards: CardSet, game: GameType) -> bool {
    game != GameType::Null
        && cards
            .iter()
            .any(|c| game.trumps().contains(c) || matches!(c.rank(), Rank::Bube | Rank::Ass))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let count: usize = args.next().map_or(100, |a| a.parse().unwrap());
    let first: u64 = args.next().map_or(70_000, |a| a.parse().unwrap());
    let budget = Budget::INTERACTIVE;
    let (mut same_pair, mut same_game, mut agree, mut equal_shown) = (0, 0, 0, 0);
    let (mut costly, mut very_costly, mut precious_named, mut unconfirmed) = (0, 0, 0, 0);
    let mut total_cost = 0.0;
    let mut declared = 0;
    let mut times = Vec::new();
    for (n, (seed, view)) in pickups(first, count).into_iter().enumerate() {
        let ask = |advice_seed| {
            let started = Instant::now();
            let e = advise(&view, budget, advice_seed, None).unwrap();
            (e.discard_advice.unwrap(), started.elapsed())
        };
        let (a, time_a) = ask(seed * 2 + 1);
        let (b, time_b) = ask(seed * 2 + 1_000_003);
        times.extend([time_a, time_b]);
        let (sa, sb) = (shown(&a), shown(&b));
        let (x, y) = (sa[0], sb[0]);
        same_pair += usize::from(x.0 == y.0);
        same_game += usize::from((x.1, x.2) == (y.1, y.2));
        let agrees = sa.contains(&y) && sb.contains(&x);
        agree += usize::from(agrees);
        equal_shown += sa.len() - 1;

        let screen = evaluate(
            &view,
            candidates(&view),
            SCREEN,
            NULL_SCREEN,
            EVALUATION_SEED + seed,
        );
        let mut order: Vec<usize> = (0..screen.choices.len()).collect();
        order.sort_by(|&i, &j| screen.mean(j).total_cmp(&screen.mean(i)));
        let mut list: Vec<Choice> = order.iter().take(24).map(|&i| screen.choices[i]).collect();
        list.extend(
            order
                .iter()
                .map(|&i| screen.choices[i])
                .filter(|c| !precious(c.0, c.1))
                .take(12),
        );
        list.push(x);
        let mut shortlist: Vec<Choice> = Vec::new();
        for c in list {
            if !shortlist.contains(&c) {
                shortlist.push(c);
            }
        }
        let eval = evaluate(
            &view,
            shortlist,
            WORLDS,
            NULL_WORLDS,
            2 * EVALUATION_SEED + seed,
        );
        let best = (0..eval.choices.len())
            .max_by(|&i, &j| eval.mean(i).total_cmp(&eval.mean(j)))
            .unwrap();
        let named = eval.index(x);
        let cost = eval.mean(best) - eval.mean(named);
        total_cost += cost;
        costly += usize::from(cost >= 10.0);
        very_costly += usize::from(cost >= 20.0);
        let mut note = String::new();
        if !declaration_agrees(seed, x) {
            note = " DECLARATION DIFFERS".into();
        } else {
            declared += 1;
        }
        if precious(x.0, x.1) {
            precious_named += 1;
            let other = (0..eval.choices.len())
                .filter(|&i| {
                    let c = eval.choices[i];
                    !precious(c.0, c.1)
                })
                .max_by(|&i, &j| eval.mean(i).total_cmp(&eval.mean(j)));
            if let Some(other) = other {
                let (gap, margin) = eval.paired(named, other);
                if gap <= margin {
                    unconfirmed += 1;
                    note += &format!(" UNCONFIRMED {gap:.1}±{margin:.1}");
                }
            }
        }
        eprintln!(
            "{n:3} seed {seed}: cost {cost:5.1} agree {agrees} shown {} {:?}/{:?} other {:?}/{:?} best {:?}/{:?}{note}",
            sa.len(),
            x.0,
            x.1,
            y.0,
            y.1,
            eval.choices[best].0,
            eval.choices[best].1,
        );
    }
    times.sort();
    println!("hands {count} from seed {first}");
    println!("same pair {same_pair}, same game {same_game}");
    println!("same choice or mutually shown as equally good {agree}");
    println!(
        "equally good choices shown per hand {:.2}",
        equal_shown as f64 / count as f64
    );
    println!(
        "cost >= 10: {costly}, >= 20: {very_costly}, mean {:.2}",
        total_cost / count as f64
    );
    println!("trump, Bube or Ass discarded {precious_named}, unconfirmed {unconfirmed}");
    println!("declaration agrees or says close {declared}");
    println!(
        "advice time median {:?}, p95 {:?}, max {:?}",
        times[times.len() / 2],
        times[times.len() * 95 / 100],
        times[times.len() - 1]
    );
}
