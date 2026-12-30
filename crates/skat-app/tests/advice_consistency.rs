// SPDX-License-Identifier: EUPL-1.2

//! Requested advice and the after-move hint name the same card (#881),
//! through the application interface with the live coach's default budget.

use skat_app::coach_model::play::PlayAdvice;
use skat_app::{
    Action, Announcement, Command, GameType, LeadState, Level, Opponents, Phase, SeriesLength,
    Session, SessionConfig, Suit,
};

/// A Hand game of the human, announced as soon as the bidding is won.
fn session(seed: u64) -> Option<Session> {
    let mut s = Session::new(SessionConfig {
        seed,
        series: SeriesLength::Free,
        kontra_re: false,
        opponents: Opponents::Levels([Level::Easy; 2]),
        ..SessionConfig::default()
    });
    for _ in 0..100 {
        s.run_opponents();
        let v = s.view();
        if v.phase == Phase::Spiel {
            return Some(s);
        }
        let legal = &v.legal_actions;
        let pick = |f: &dyn Fn(&Action) -> bool| legal.iter().copied().find(|a| f(a));
        let action = match v.phase {
            Phase::Reizen => pick(&|a| matches!(a, Action::Hold | Action::Bid(18)))
                .or_else(|| pick(&|a| matches!(a, Action::Pass))),
            Phase::SkatAufnahme => pick(&|a| matches!(a, Action::Hand)),
            Phase::Ansage => Some(Action::Announce(Announcement::plain(GameType::Farbe(
                Suit::ALL[(seed % 4) as usize],
            )))),
            _ => legal.first().copied(),
        };
        s.execute(Command::Act(action?)).ok()?;
    }
    None
}

fn finish_jobs(s: &mut Session) {
    while let Some(job) = s.coach_job() {
        s.finish_coach(job.run(None)).unwrap();
    }
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn the_after_move_hint_names_the_advised_card() {
    let (mut asked, mut hinted) = (0, 0);
    // Seeds 0..60 searched once; these lead to hints.
    for seed in [16, 21, 35, 51, 52] {
        let Some(mut s) = session(seed) else {
            continue;
        };
        for _ in 0..40 {
            s.run_opponents();
            let v = s.view();
            if v.legal_actions.is_empty() {
                break;
            }
            let mut advised = None;
            if v.coach.lead_available {
                s.execute(Command::RequestLead).unwrap();
                finish_jobs(&mut s);
                if let LeadState::Ready(a) = s.view().coach.lead
                    && let PlayAdvice::Recommended(r) = *a
                {
                    advised = Some(Action::Play(r.card));
                }
            }
            // Play against the advice: the hint then has a card to name.
            let action = v
                .legal_actions
                .iter()
                .rev()
                .copied()
                .find(|&a| Some(a) != advised)
                .unwrap_or(v.legal_actions[0]);
            s.execute(Command::Act(action)).unwrap();
            finish_jobs(&mut s);
            let Some(advised) = advised else {
                continue;
            };
            asked += 1;
            if let Some(better) = s.view().coach.last_move.and_then(|m| m.better) {
                hinted += 1;
                assert_eq!(better, advised, "seed {seed}, after {action:?}");
            }
        }
    }
    assert!(hinted >= 5, "{hinted} hints of {asked} decisions");
}
