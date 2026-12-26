// SPDX-License-Identifier: EUPL-1.2

//! Among equal cards the requested recommendation names the natural one (#862):
//! checked over every card decision with a choice of one seat in seeded games
//! played at random.

use skat_analysis::Budget;
use skat_analysis::equal_order::{FINER_AUGEN, habit, reach};
use skat_coach::play::{
    CountEffect, NAMED_EQUALS, PlayAdvice, PlayConfidence, PlayPlan, recommend, refine,
};
use skat_coach::{Judgement, advise};
use skat_core::{Action, Announcement, Card, Deal, Game, GameType, Phase, RuleConfig, Seat, Suit};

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
    let mut state = 0x9e37_79b9_u64;
    for seed in 0..12u64 {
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
}
