// SPDX-License-Identifier: EUPL-1.2

//! The reading mistake right after a move (#834): the note after a weaker
//! card carries the same reading as the post-game review.

use skat_app::{
    Action, CoachLevel, CoachSettings, Command, Level, Opponents, SeriesLength, Session,
    SessionConfig,
};
use skat_core::Card;

fn drain(s: &mut Session) {
    while let Some(job) = s.coach_review_job().or_else(|| s.coach_pre_play_job()) {
        s.finish_coach(job.run(None)).unwrap();
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_note_names_the_reading_mistake_the_review_lists() {
    let mut s = Session::new(SessionConfig {
        seed: 74,
        series: SeriesLength::Fixed(1),
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    s.execute(Command::SetCoach(CoachSettings {
        level: CoachLevel::EveryMove,
        warnings: false,
        show_figures: false,
        focus: None,
    }))
    .unwrap();
    let play = |i| Action::Play(Card::from_index(i).unwrap());
    for action in [Action::Pass, play(24), play(17), play(28), play(21)] {
        s.run_opponents();
        s.execute(Command::Act(action)).unwrap();
        drain(&mut s);
    }
    let last = s.view().coach.last_move.expect("a noted move");
    let reading = last.reading.expect("a reading mistake");
    assert!(last.better.is_some_and(|b| b != last.action));
    // The finished game lists the decision once, with the same reading.
    loop {
        s.run_opponents();
        let Some(&action) = s.view().legal_actions.first() else {
            break;
        };
        s.execute(Command::Act(action)).unwrap();
        drain(&mut s);
    }
    drain(&mut s);
    let review = s.view().coach.post_game.expect("complete review");
    let listed: Vec<_> = review
        .items
        .iter()
        .filter(|i| i.context.action == last.action)
        .collect();
    assert_eq!(listed.len(), 1, "once: {review:?}");
    assert_eq!(listed[0].reading, Some(reading));
}
