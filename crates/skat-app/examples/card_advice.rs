// SPDX-License-Identifier: EUPL-1.2

//! Measures the requested card recommendation over seeded games (#862):
//! `cargo run --release -p skat-app --example card_advice -- FROM [GAMES]`.
//! Easy opponents play every seat, so the positions do not depend on the
//! advice; one seat per game asks at each decision with a choice.

use std::io::Write;

use skat_ai::{Level, Opponent};
use skat_analysis::equal_order::{expected_augen, reach};
use skat_analysis::{Budget, TrickState};
use skat_coach::play::{
    PlayAdvice, PlayConfidence, PlayPlan, recommend, refine, refine_for_review,
};
use skat_coach::{CardDebrief, Judgement, advise, card_debrief, decision_seed};
use skat_core::{Action, Card, Deal, Game, GameType, Phase, RuleConfig, Seat};

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u64>().unwrap());
    let from = args.next().unwrap_or(7_000);
    let games = args.next().unwrap_or(60);
    let mut counts = [0u32; 16];
    // Hints after a weaker move, those naming another card than the advice,
    // and those the search's first card would have differed in (#881).
    let mut after = [0u32; 3];
    let (mut played, mut seed) = (0, from);
    let mut time = std::time::Duration::ZERO;
    let mut slowest = std::time::Duration::ZERO;
    let mut wording = std::time::Duration::ZERO;
    while played < games {
        seed += 1;
        let mut game = Game::from_deal(Deal::from_seed(seed), RuleConfig { kontra_re: false });
        let learner = Seat::from_index((seed % 3) as usize);
        let mut counted = false;
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let suit_game = view.phase == Phase::Spiel
                && view.contract.is_some_and(|c| c.game != GameType::Null);
            if suit_game && !counted {
                counted = true;
                played += 1;
            }
            let legal: Vec<Card> = view
                .legal_actions
                .iter()
                .filter_map(|a| match a {
                    Action::Play(c) => Some(*c),
                    _ => None,
                })
                .collect();
            if suit_game && seat == learner && legal.len() >= 2 {
                let started = std::time::Instant::now();
                let mut e = advise(&view, Budget::INTERACTIVE, decision_seed(1, &view), None)
                    .expect("analysis");
                let plain = e.clone();
                refine(
                    &view,
                    &mut e,
                    None,
                    Budget::INTERACTIVE,
                    decision_seed(1, &view),
                    None,
                );
                let took = started.elapsed();
                time += took;
                slowest = slowest.max(took);
                let worded = std::time::Instant::now();
                let Some(PlayAdvice::Recommended(r)) = recommend(&view, &e) else {
                    panic!("no recommendation at deal {seed}");
                };
                // A frontend asks again on every refresh.
                wording = wording.max(worded.elapsed());
                let g = view.contract.unwrap().game;
                let defender = view.declarer != Some(seat);
                let state = TrickState::of(g, &view.current_trick);
                counts[0] += 1;
                for &c in &legal {
                    let action = Action::Play(c);
                    if plain
                        .option(action)
                        .is_none_or(|o| o.judgement != Judgement::Weak)
                    {
                        continue;
                    }
                    let mut review = plain.clone();
                    refine_for_review(
                        &view,
                        &mut review,
                        action,
                        None,
                        Budget::INTERACTIVE,
                        decision_seed(1, &view),
                        None,
                    );
                    if let Some(CardDebrief::Better { card, .. }) =
                        card_debrief(&review, action, None)
                    {
                        after[0] += 1;
                        after[1] += u32::from(card != r.card);
                        after[2] +=
                            u32::from(plain.best().map(|o| o.action) != Some(Action::Play(r.card)));
                    }
                }
                // Every 23rd recommendation, for reading (`CARD_ADVICE_DUMP`).
                if let Ok(path) = std::env::var("CARD_ADVICE_DUMP")
                    && counts[0] % 23 == 1
                {
                    let names = |cards: &mut dyn Iterator<Item = Card>| {
                        cards
                            .map(|c| format!("{c:?}"))
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    let entry = serde_json::json!({
                        "deal": seed,
                        "position": format!(
                            "{g:?}, {}, trick {}, table [{}], hand {}, legal {}",
                            if defender { "defender" } else { "declarer" },
                            view.tricks.len() + 1,
                            names(&mut view.current_trick.cards.iter().flatten().copied()),
                            names(&mut view.hand.iter()),
                            names(&mut legal.iter().copied()),
                        ),
                        "leading": view.current_trick.is_empty(),
                        "advice": recommend(&view, &e),
                    });
                    let mut file = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(path)
                        .expect("dump file");
                    writeln!(file, "{entry}").expect("write");
                }
                let close = matches!(
                    r.confidence,
                    PlayConfidence::Close | PlayConfidence::Indifferent
                );
                counts[1] += u32::from(close);
                counts[2] += u32::from(
                    r.confidence == PlayConfidence::Close && r.equivalent.len() + 1 == legal.len(),
                );
                counts[10] += u32::from(r.confidence == PlayConfidence::Indifferent);
                counts[13] += u32::from(r.confidence == PlayConfidence::Finer);
                counts[14] += u32::from(r.confidence == PlayConfidence::Unseparated);
                // "Just as good" for a card with a clearly other win estimate.
                let chance = |c: Card| {
                    e.option(Action::Play(c))
                        .and_then(|o| o.estimate)
                        .map_or(0.0, |x| x.win_chance)
                };
                counts[15] += u32::from(
                    r.equivalent
                        .iter()
                        .any(|&c| (chance(c) - chance(r.card)).abs() > 0.05),
                );
                counts[11] += u32::from(r.principle.is_some());
                // No text says the reason is open any more; counts KeepCard without any.
                counts[3] += u32::from(r.plan == Some(PlayPlan::KeepCard) && r.principle.is_none());
                let lead = view.current_trick.is_empty();
                if defender && lead {
                    counts[4] += 1;
                    if g.is_trump(r.card) {
                        counts[5] += 1;
                        counts[6] += u32::from(
                            !r.trump_over_side && r.equivalent.iter().any(|&c| !g.is_trump(c)),
                        );
                    }
                }
                // An equally rated card that gives the opponents fewer Augen.
                let tied: Vec<Card> = e
                    .options
                    .iter()
                    .filter(|o| matches!(o.judgement, Judgement::Best | Judgement::Equivalent))
                    .filter_map(|o| match o.action {
                        Action::Play(c) => Some(c),
                        _ => None,
                    })
                    .collect();
                if tied.contains(&r.card) && tied.len() > 1 {
                    let t = std::time::Instant::now();
                    let augen = expected_augen(&view, &tied, None, 96, 99, 100_000_000, None)
                        .expect("augen");
                    eprintln!(
                        "TIME {} {} {}",
                        view.tricks.len(),
                        tied.len(),
                        t.elapsed().as_millis()
                    );
                    let of = |c: Card| augen.iter().find(|a| a.0 == c).unwrap().1;
                    let better = tied.iter().any(|&c| of(c) > of(r.card) + 2.0);
                    if better {
                        eprintln!(
                            "deal {seed}: {:?} advised ({:?}), {augen:?}\n  coach {:?}",
                            r.card, r.confidence, e.finer
                        );
                    }
                    counts[7] += u32::from(better);
                    let lost = |c: Card| reach(&view, c).is_some_and(|x| x.lost());
                    counts[12] += u32::from(
                        !lead
                            && lost(r.card)
                            && tied.iter().any(|&c| c.augen() < r.card.augen() && lost(c)),
                    );
                    counts[8] += u32::from(
                        !lead
                            && lost(r.card)
                            && tied.iter().any(|&c| {
                                c.augen() < r.card.augen() && lost(c) && of(c) + 1.0 >= of(r.card)
                            }),
                    );
                }
                // "Gewinnt X den Stich" for a card that cannot win it.
                let open = r.count.as_ref().is_some_and(|c| {
                    matches!(c.effect, skat_coach::play::CountEffect::Open { .. })
                });
                counts[9] += u32::from(open && !lead && !state.beaten_by(g, r.card));
            }
            let Some(d) = Opponent::new(Level::Easy, seed ^ 0x55).decide(&view, None) else {
                break;
            };
            game.apply(d.action).expect("legal");
        }
    }
    let names = [
        "recommendations",
        "roughly equal",
        "roughly equal, listing every other card",
        "kept card named as the only fact (no principle)",
        "defender leads",
        "defender told to lead Trumpf",
        "  of these with an equal side card",
        "an equal card expects over 2 Augen more",
        "lost trick: an equally good card (expected Augen too) gives fewer",
        "\"if the card wins\" for a card that cannot",
        "all cards equal: one sentence",
        "principle named",
        "lost trick: an equally rated card gives fewer Augen (any expected Augen)",
        "best by Augen, win chances close",
        "best by Augen, win chances not separable",
        "\"just as good\" with a win estimate over 5 points apart",
    ];
    for (name, n) in names.iter().zip(counts) {
        println!("{n:5}  {name}");
    }
    println!(
        "{:5}  after-move hints after a weaker card\n{:5}  naming another card than the advice\n{:5}  where the search's first card is not the advised one",
        after[0], after[1], after[2]
    );
    println!(
        "advice time: mean {:?}, slowest {slowest:?}; slowest recommend() {wording:?}",
        time / counts[0].max(1)
    );
}
