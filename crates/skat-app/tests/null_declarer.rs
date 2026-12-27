// SPDX-License-Identifier: EUPL-1.2

//! The Null declarer's advice, the note after the move and the review name
//! the same card for the same position (#865).

use std::collections::HashMap;

use skat_app::coach_model::{CardDebrief, Note};
use skat_app::{
    Action, Advice, Announcement, BetterWhy, Budget, Card, CoachLevel, CoachSettings, Command,
    GameType, Level, Opponents, Phase, SeriesLength, Session, SessionConfig, TableView,
};

fn run_jobs(session: &mut Session) {
    while let Some(job) = session.coach_job().or_else(|| session.coach_pre_play_job()) {
        session.finish_coach(job.run(None)).unwrap();
    }
}

/// The learner's way to a Null: bid and hold up to 23, pick up, discard the
/// two highest cards, announce. `None` once the deal goes elsewhere.
fn next_action(view: &TableView, ouvert: bool) -> Option<Action> {
    let legal = &view.legal_actions;
    match view.phase {
        Phase::Reizen => [
            Action::Bid(18),
            Action::Bid(20),
            Action::Bid(23),
            Action::Hold,
        ]
        .into_iter()
        .find(|a| legal.contains(a) && view.bid <= 23)
        .or(Some(Action::Pass)),
        Phase::SkatAufnahme => Some(Action::TakeSkat),
        Phase::Druecken => legal
            .iter()
            .filter_map(|a| match a {
                Action::Discard(cards) => {
                    Some((cards.iter().map(|c| c.index() % 8).sum::<u8>(), *a))
                }
                _ => None,
            })
            .max_by_key(|x| x.0)
            .map(|x| x.1),
        Phase::Ansage => legal.iter().copied().find(|a| {
            *a == Action::Announce(Announcement {
                ouvert,
                ..Announcement::plain(GameType::Null)
            })
        }),
        _ => legal.first().copied(),
    }
}

fn advised(session: &Session) -> Option<Card> {
    match &session.view().coach.advice {
        Advice::Ready(h) | Advice::Provisional(h) => h.null_advice.map(|a| {
            assert!(a.declarer.is_some(), "the declarer's own advice");
            a.card
        }),
        _ => None,
    }
}

struct Seen {
    first_lead: bool,
    named_in_note: u32,
    named_in_review: u32,
}

/// Plays one Null of the learner. At every choice the advice is requested;
/// with `wrong` the learner then plays another card, otherwise the advised.
fn game(seed: u64, wrong: bool, seen: &mut Seen) -> Option<()> {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Fixed(1),
        kontra_re: false,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::OnRequest,
        warnings: false,
        show_figures: false,
        focus: None,
    }))
    .unwrap();
    // The ranking behind the card does not depend on this budget.
    s.set_coach_budget(Budget {
        samples: 4,
        nodes_per_task: 2_000_000,
    });
    let ouvert = seed % 2 == 1;
    let mut at: HashMap<usize, Card> = HashMap::new();
    let mut actions = 0;
    loop {
        s.run_opponents();
        let view = s.view();
        if view.result.is_some() {
            break;
        }
        if view.opponent_to_move || view.legal_actions.is_empty() {
            return None;
        }
        if view.phase != Phase::Spiel {
            let action = next_action(&view, ouvert)?;
            s.execute(Command::Act(action)).unwrap();
            continue;
        }
        let null = view.contract.is_some_and(|c| c.game == GameType::Null);
        if !null || view.declarer != view.acting {
            return None;
        }
        let legal: Vec<Card> = view
            .legal_actions
            .iter()
            .filter_map(|a| match a {
                Action::Play(c) => Some(*c),
                _ => None,
            })
            .collect();
        if legal.len() < 2 {
            s.execute(Command::Act(view.legal_actions[0])).unwrap();
            continue;
        }
        s.execute(Command::RequestAdvice).unwrap();
        run_jobs(&mut s);
        let card = advised(&s).expect("a card at every choice");
        actions += 1;
        seen.first_lead |= view.tricks_played == 0;
        let play = if wrong {
            *legal
                .iter()
                .filter(|&&c| c != card)
                .max_by_key(|c| c.index() % 8)
                .unwrap()
        } else {
            card
        };
        s.execute(Command::Act(Action::Play(play))).unwrap();
        run_jobs(&mut s);
        let last = s.view().coach.last_move.expect("a note");
        match last.better {
            Some(better) => {
                assert!(wrong, "seed {seed}: the advised card was disputed");
                assert_eq!(better, Action::Play(card), "seed {seed}: note");
                assert!(
                    matches!(last.why, Some(BetterWhy::Null(_))),
                    "{:?}",
                    last.why
                );
                seen.named_in_note += 1;
                // Positions are told apart by the card played.
                at.insert(play.index().into(), card);
            }
            None => {
                if !wrong {
                    assert!(
                        matches!(last.note, Some(Note::Good | Note::Forced)),
                        "seed {seed}: {:?}",
                        last.note
                    );
                }
            }
        }
    }
    let coach = s.view().coach;
    if wrong && std::env::var_os("GRAND_COACH_NULL_TRACE").is_some() {
        eprintln!(
            "reviews={:?} post={:?}",
            coach
                .card_reviews
                .iter()
                .map(|r| r.result)
                .collect::<Vec<_>>(),
            coach.post_game.as_ref().map(|p| p
                .items
                .iter()
                .map(|i| (i.detector.clone(), i.cost, i.better))
                .collect::<Vec<_>>())
        );
    }
    for review in &coach.card_reviews {
        if let CardDebrief::Better { card, .. } = review.result {
            let Action::Play(chosen) = review.context.action else {
                panic!("a card review of another action");
            };
            assert_eq!(
                at.get(&usize::from(chosen.index())),
                Some(&card),
                "seed {seed}: review"
            );
        }
    }
    for item in coach.post_game.iter().flat_map(|p| &p.items) {
        if let (Some(card), Action::Play(chosen)) = (item.better, item.context.action) {
            assert_eq!(
                at.get(&usize::from(chosen.index())),
                Some(&card),
                "seed {seed}: list"
            );
            assert!(
                item.null.is_some(),
                "seed {seed}: the list gives the reason"
            );
            seen.named_in_review += 1;
        }
    }
    (actions > 0).then_some(())
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn advice_note_and_review_name_the_same_card() {
    let mut seen = Seen {
        first_lead: false,
        named_in_note: 0,
        named_in_review: 0,
    };
    let mut games = 0;
    for seed in 0..400 {
        if game(seed, true, &mut seen).is_some() {
            game(seed, false, &mut seen).expect("the same Null again");
            games += 1;
            eprintln!(
                "seed {seed}: note={} review={}",
                seen.named_in_note, seen.named_in_review
            );
        }
        if games >= 6 && seen.first_lead && seen.named_in_note >= 3 && seen.named_in_review >= 2 {
            break;
        }
    }
    eprintln!(
        "games={games} first_lead={} note={} review={}",
        seen.first_lead, seen.named_in_note, seen.named_in_review
    );
    assert!(seen.first_lead);
    assert!(seen.named_in_note >= 3);
    assert!(seen.named_in_review >= 2);
}
