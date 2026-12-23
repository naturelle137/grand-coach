// SPDX-License-Identifier: EUPL-1.2

//! Legal seed-replayed witnesses for paired tactical patterns.
mod common;

use common::c;
use skat_analysis::Meter;
use skat_analysis::debrief::{PatternInput, Reason, detect_pattern, trace};
use skat_analysis::double_dummy::Position;
use skat_core::{
    Action, Announcement, CompletedTrick, Game, GameType, Phase, RuleConfig, Seat, Suit,
};

fn assert_legal_line(mut position: Position, line: &[CompletedTrick]) {
    for trick in line {
        let already = position.trick.len();
        for &card in &trick.cards[already..] {
            assert!(position.legal_cards().contains(card));
            position.play(card);
        }
        assert_eq!(position.trick.leader, Some(trick.winner));
    }
    assert!(position.is_over());
}

#[test]
fn seeded_legal_positions_witness_each_tactical_detector() {
    // Each deal and history is reproduced with core actions; both complete
    // continuations are independently replayed through legal_cards above.
    // The guard witness keeps D8, uses it to draw DA, then wins DT; in the
    // chosen line DT is trumped. Seed 3 feeds the partner DQ instead of D9;
    // seed 4 cuts SA with DJ, and its later DK lead takes 25 for 61.
    // Seed 8 retains HJ for the last trick; seed 10 draws a trump with DJ;
    // seed 35 retains DA and wins it after the first Karo trick.
    let cases = [
        (3, 7, Seat::Hinterhand, "D9", "DQ", Reason::FeedPartner),
        (4, 6, Seat::Mittelhand, "D9", "DJ", Reason::Cut),
        (
            4,
            7,
            Seat::Hinterhand,
            "HA",
            "DK",
            Reason::CountPoints {
                target: 60,
                needed: 24,
            },
        ),
        (8, 7, Seat::Hinterhand, "HJ", "DK", Reason::SaveTrump),
        (10, 6, Seat::Vorhand, "SK", "DJ", Reason::DrawTrump),
        (
            429,
            5,
            Seat::Vorhand,
            "D8",
            "HA",
            Reason::GuardTen { ten: c("DT") },
        ),
        (
            35,
            6,
            Seat::Hinterhand,
            "DA",
            "DK",
            Reason::SaveAce { ace: c("DA") },
        ),
    ];
    for (seed, trick, target_seat, played, better, expected) in cases {
        let game_type = GameType::Farbe(Suit::Herz);
        let mut game = Game::new(seed, RuleConfig::default());
        loop {
            let seat = game
                .current_seat()
                .expect("target reached before game ends");
            let view = game.view(seat);
            if view.phase == Phase::Spiel && view.tricks.len() == trick && seat == target_seat {
                let (chosen, alternative) = (c(played), c(better));
                assert!(view.legal_actions.contains(&Action::Play(chosen)));
                assert!(view.legal_actions.contains(&Action::Play(alternative)));
                let position = Position::from_omniscient(&game.omniscient_view()).unwrap();
                let chosen_line = trace(&position, chosen, &mut Meter::unlimited()).unwrap();
                let alternative_line =
                    trace(&position, alternative, &mut Meter::unlimited()).unwrap();
                assert_legal_line(position, &chosen_line);
                assert_legal_line(position, &alternative_line);
                let declarer = view.declarer.unwrap();
                let known_points = view
                    .tricks
                    .iter()
                    .filter(|t| (t.winner == declarer) == (seat == declarer))
                    .map(CompletedTrick::augen)
                    .sum::<u8>()
                    + if seat == declarer {
                        view.own_skat.map_or(0, |s| s.augen())
                    } else {
                        0
                    };
                let p = PatternInput {
                    game: game_type,
                    seat,
                    declarer,
                    own: view.hand,
                    chosen,
                    alternative,
                    led: view.current_trick.led(),
                    declarer_possible: view.declarer_cards,
                    known_points,
                    chosen_line: &chosen_line,
                    alternative_line: &alternative_line,
                };
                assert_eq!(detect_pattern(&p), Some(expected), "seed {seed}");
                let reverse = PatternInput {
                    chosen: alternative,
                    alternative: chosen,
                    chosen_line: &alternative_line,
                    alternative_line: &chosen_line,
                    ..p
                };
                assert_eq!(
                    detect_pattern(&reverse),
                    None,
                    "reversing a gain cannot support it"
                );
                break;
            }
            let action = match view.phase {
                Phase::Reizen if view.bid == 0 => Action::Bid(18),
                Phase::Reizen => Action::Pass,
                Phase::Ansage => Action::Announce(Announcement::plain(game_type)),
                _ => view.legal_actions[0],
            };
            game.apply(action).unwrap();
        }
    }
}
