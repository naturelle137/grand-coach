// SPDX-License-Identifier: EUPL-1.2

//! Among equal cards the requested recommendation names the natural one (#862):
//! checked over every card decision with a choice of one seat in seeded games
//! played at random.

use skat_analysis::Budget;
use skat_analysis::equal_order::{FINER_AUGEN, Principle, finer_equals, habit, reach};
use skat_coach::play::{
    CountEffect, NAMED_EQUALS, PlayAdvice, PlayConfidence, PlayPlan, recommend, refine,
};
use skat_coach::{CHANCE_STEP, Judgement, advise};
use skat_core::{
    Action, Announcement, Card, Deal, Game, GameType, Phase, Rank, RuleConfig, Seat, Suit,
};

const BUDGET: Budget = Budget {
    samples: 4,
    nodes_per_task: 20_000_000,
};

fn start(seed: u64) -> Option<Game> {
    let mut game = Game::from_deal(Deal::from_seed(seed), RuleConfig { kontra_re: false });
    let announcement = if seed.is_multiple_of(2) {
        Announcement::plain(GameType::Farbe(Suit::ALL[(seed / 2) as usize % 4]))
    } else {
        Announcement::plain(GameType::Grand)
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

#[test]
fn equal_cards_get_one_natural_recommendation() {
    let (mut decisions, mut indifferent, mut named, mut finer) = (0, 0, 0, 0);
    let (mut unseparated, mut rejected_trump, mut rejected_ace) = (0, 0, 0);
    let mut moved = 0;
    let mut state = 0x9e37_79b9_u64;
    for seed in [1u64, 2, 7, 17, 20, 22, 26, 41] {
        let Some(mut game) = start(seed) else {
            continue;
        };
        let learner = Seat::from_index(seed as usize % 3);
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            let legal: Vec<Card> = view
                .legal_actions
                .iter()
                .filter_map(|a| match a {
                    Action::Play(c) => Some(*c),
                    _ => None,
                })
                .collect();
            if seat == learner && legal.len() >= 2 {
                let mut e = advise(&view, BUDGET, seed, None).expect("analysis");
                refine(&view, &mut e, None, BUDGET, seed, None);
                let Some(PlayAdvice::Recommended(r)) = recommend(&view, &e) else {
                    panic!("seed {seed}: no card");
                };
                decisions += 1;
                // The advised card is the explanation's best, which the
                // after-move hint and the drills read (#881).
                assert_eq!(
                    e.best().map(|o| o.action),
                    Some(Action::Play(r.card)),
                    "seed {seed}"
                );
                let plain = advise(&view, BUDGET, seed, None).expect("analysis");
                moved += usize::from(plain.best().map(|o| o.action) != Some(Action::Play(r.card)));
                let g = view.contract.unwrap().game;
                // The review judges the named cards as equal: following the
                // advice is never a mistake.
                let equal = |c: Card| {
                    matches!(
                        e.option(Action::Play(c)).unwrap().judgement,
                        Judgement::Best | Judgement::Equivalent
                    )
                };
                assert!(equal(r.card), "seed {seed}: {:?}", r.card);
                assert!(r.equivalent.len() <= NAMED_EQUALS);
                assert!(r.equivalent.iter().all(|&c| c != r.card && equal(c)));
                assert!(r.equivalent.is_empty() || r.confidence == PlayConfidence::Close);
                // No equal card expects clearly more Augen.
                let of = |c: Card| e.finer.iter().find(|f| f.0 == c).map(|f| f.1);
                if let Some(mine) = of(r.card) {
                    assert!(
                        e.finer.iter().all(|&(_, a)| a <= mine + FINER_AUGEN),
                        "seed {seed}: {:?} of {:?}",
                        r.card,
                        e.finer
                    );
                }
                // "As good" is only said of win estimates that are close, the
                // search's tie alone is not enough.
                let chance = |c: Card| {
                    let option = e.option(Action::Play(c)).unwrap();
                    option.estimate.unwrap().win_chance
                };
                let spread = |cards: &[Card]| {
                    let all = cards.iter().map(|&c| chance(c));
                    all.clone().fold(f64::MIN, f64::max) - all.fold(f64::MAX, f64::min)
                };
                for &c in &r.equivalent {
                    assert!(spread(&[r.card, c]) <= CHANCE_STEP, "seed {seed}: {c:?}");
                }
                let tied: Vec<Card> = legal.iter().copied().filter(|&c| equal(c)).collect();
                match r.confidence {
                    PlayConfidence::Finer => assert!(spread(&tied) <= CHANCE_STEP, "seed {seed}"),
                    PlayConfidence::Unseparated => {
                        assert!(spread(&tied) > CHANCE_STEP, "seed {seed}");
                        unseparated += 1;
                    }
                    PlayConfidence::Indifferent => assert!(spread(&legal) <= CHANCE_STEP),
                    _ => {}
                }
                // No card the named principle rejects is offered as just as good.
                let equals = finer_equals(&tied, &e.finer);
                match r.principle {
                    Some(Principle::NoTrumpLead) => {
                        assert!(
                            r.equivalent.iter().all(|&c| !g.is_trump(c)),
                            "seed {seed}: {:?}",
                            r.equivalent
                        );
                        rejected_trump += u32::from(
                            r.confidence == PlayConfidence::Close
                                && equals.iter().any(|&c| g.is_trump(c)),
                        );
                    }
                    Some(Principle::KeepAce) => {
                        let kept = |c: Card| {
                            c.rank() == Rank::Ass
                                && !g.is_trump(c)
                                && equals.contains(&Card::new(c.suit(), Rank::Zehn))
                        };
                        assert!(
                            !r.equivalent.iter().any(|&c| kept(c)),
                            "seed {seed}: {:?}",
                            r.equivalent
                        );
                        rejected_ace += u32::from(
                            r.confidence == PlayConfidence::Close
                                && equals.iter().any(|&c| kept(c)),
                        );
                    }
                    _ => {}
                }
                match r.confidence {
                    PlayConfidence::Indifferent => {
                        indifferent += 1;
                        assert_eq!(r.card, habit(&view, &legal));
                    }
                    PlayConfidence::Finer => finer += 1,
                    _ => {}
                }
                named += u32::from(r.principle.is_some());
                let after = reach(&view, r.card).unwrap();
                assert_eq!(r.reach, Some(after));
                if let Some(count) = &r.count {
                    assert!(
                        !matches!(count.effect, CountEffect::Open { .. })
                            || after.card
                            || view.current_trick.len() == 2,
                        "seed {seed}: {:?} cannot win",
                        r.card
                    );
                }
                if matches!(
                    r.plan,
                    Some(PlayPlan::LeadThrough | PlayPlan::LeadToPartner)
                ) && let Some(top) = r.top_unseen
                {
                    assert!(g.beats(top, r.card, r.card) && after.partner);
                }
                if view.declarer != Some(seat)
                    && view.current_trick.is_empty()
                    && g.is_trump(r.card)
                {
                    let side_equal = e
                        .options
                        .iter()
                        .any(|o| matches!(o.action, Action::Play(c) if !g.is_trump(c) && equal(c)));
                    let clear = r.confidence == PlayConfidence::Clear;
                    assert!(
                        !side_equal || clear || r.trump_over_side,
                        "seed {seed}: a Trumpf lead without its reason"
                    );
                }
            }
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let actions = game.legal_actions();
            game.apply(actions[(state % actions.len() as u64) as usize])
                .unwrap();
        }
    }
    assert!(decisions >= 50, "{decisions}");
    assert!(
        indifferent > 0 && named > 0 && finer > 0,
        "{indifferent} {named} {finer}"
    );
    assert!(
        unseparated > 0 && rejected_trump > 0 && rejected_ace > 0,
        "{unseparated} {rejected_trump} {rejected_ace}"
    );
    assert!(moved > 0, "the advice never left the search's first card");
}
