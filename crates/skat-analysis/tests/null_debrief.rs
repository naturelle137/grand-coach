// SPDX-License-Identifier: EUPL-1.2

//! Null reasons must follow the trick objective, not Augen.
mod common;

use common::{c, cards};
use skat_analysis::debrief::{PatternInput, detect_pattern};
use skat_analysis::double_dummy::Position;
use skat_core::{CompletedTrick, GameType, Seat, Trick};

fn trick(leader: Seat, cards: [&str; 3], winner: Seat) -> CompletedTrick {
    CompletedTrick {
        leader,
        cards: cards.map(c),
        winner,
    }
}

#[test]
fn null_guard_does_not_infer_a_mechanism_from_outcome_alone() {
    // Both lines start from the same three hands. After the Kreuz trick,
    // Hinterhand leads Karo and Pik; Vorhand can discard both hearts.
    let chosen = [trick(Seat::Vorhand, ["H7", "C8", "CA"], Seat::Vorhand)];
    let alternative = [
        trick(Seat::Vorhand, ["C7", "C8", "CA"], Seat::Hinterhand),
        trick(Seat::Hinterhand, ["D9", "H8", "D7"], Seat::Hinterhand),
        trick(Seat::Hinterhand, ["S9", "H7", "S7"], Seat::Hinterhand),
    ];
    let position = Position {
        game: GameType::Null,
        declarer: Seat::Vorhand,
        hands: [cards("H7 H8 C7"), cards("C8 D7 S7"), cards("CA D9 S9")],
        skat: cards("D8 S8"),
        trick: Trick {
            leader: Some(Seat::Vorhand),
            cards: [None; 3],
        },
        declarer_augen: 0,
        declarer_tricks: 0,
        tricks_played: 7,
    };
    assert_eq!(position.check(), Ok(()));
    for line in [&chosen[..], &alternative[..]] {
        let mut replay = position;
        for expected in line {
            assert_eq!(replay.trick.leader, Some(expected.leader));
            for card in expected.cards {
                assert!(replay.legal_cards().contains(card));
                replay.play(card);
            }
            assert_eq!(replay.trick.leader, Some(expected.winner));
        }
        assert!(replay.is_over());
    }
    let p = PatternInput {
        game: GameType::Null,
        seat: Seat::Vorhand,
        declarer: Seat::Vorhand,
        own: cards("H7 H8 C7"),
        chosen: c("H7"),
        alternative: c("C7"),
        led: None,
        declarer_possible: None,
        known_points: 0,
        chosen_line: &chosen,
        alternative_line: &alternative,
    };
    assert_eq!(detect_pattern(&p), None);
    let reverse = PatternInput {
        chosen: p.alternative,
        alternative: p.chosen,
        chosen_line: p.alternative_line,
        alternative_line: p.chosen_line,
        ..p
    };
    assert_eq!(detect_pattern(&reverse), None);
}

#[test]
fn legal_endgames_witness_shedding_and_keeping_a_guard() {
    use skat_analysis::Meter;
    use skat_analysis::debrief::{Reason, trace};
    // Fixed shuffled deals. The paired traces are replayed from the same world.
    let cases = [
        (
            ["C8 CQ DT", "C9 CA HQ", "CK S8 HK"],
            "S9 H7",
            "C8",
            "CQ",
            Reason::NullShedHigh { low: c("C8") },
        ),
        (
            ["C7 S7 SK", "C9 H7 DK", "S9 SQ H9"],
            "SA D7",
            "S7",
            "C7",
            Reason::NullKeepGuard {
                guard: c("S7"),
                high: c("SK"),
            },
        ),
    ];
    for (hands, skat, chosen, alternative, expected) in cases {
        let position = Position {
            game: GameType::Null,
            declarer: Seat::Vorhand,
            hands: hands.map(cards),
            skat: cards(skat),
            trick: Trick {
                leader: Some(Seat::Vorhand),
                cards: [None; 3],
            },
            declarer_augen: 0,
            declarer_tricks: 0,
            tricks_played: 7,
        };
        assert_eq!(position.check(), Ok(()));
        let chosen_line = trace(&position, c(chosen), &mut Meter::unlimited()).unwrap();
        let alternative_line = trace(&position, c(alternative), &mut Meter::unlimited()).unwrap();
        for line in [&chosen_line, &alternative_line] {
            let mut replay = position;
            for trick in line {
                assert_eq!(replay.trick.leader, Some(trick.leader));
                for card in trick.cards {
                    assert!(replay.legal_cards().contains(card));
                    replay.play(card);
                }
                assert_eq!(replay.trick.leader, Some(trick.winner));
            }
            assert!(replay.is_over());
        }
        let input = PatternInput {
            game: GameType::Null,
            seat: Seat::Vorhand,
            declarer: Seat::Vorhand,
            own: position.hands[0],
            chosen: c(chosen),
            alternative: c(alternative),
            led: None,
            declarer_possible: None,
            known_points: 0,
            chosen_line: &chosen_line,
            alternative_line: &alternative_line,
        };
        assert_eq!(detect_pattern(&input), Some(expected));
        let reverse = PatternInput {
            chosen: input.alternative,
            alternative: input.chosen,
            chosen_line: input.alternative_line,
            alternative_line: input.chosen_line,
            ..input
        };
        assert_eq!(detect_pattern(&reverse), None);
    }
}

#[test]
fn defender_patterns_require_public_shortness_or_partner_ahead() {
    use skat_analysis::Meter;
    use skat_analysis::debrief::{Reason, trace};
    let positions = [
        (
            Position {
                game: GameType::Null,
                declarer: Seat::Mittelhand,
                hands: [cards("CT S8 HA"), cards("CA S9 D9"), cards("C8 ST SA")],
                skat: cards("CK DK"),
                trick: Trick {
                    leader: Some(Seat::Vorhand),
                    cards: [None; 3],
                },
                declarer_augen: 0,
                declarer_tricks: 0,
                tricks_played: 7,
            },
            "HA",
            "CT",
            Some(cards("CA S9 D9")),
            Reason::NullLeadShort { count: 1 },
        ),
        (
            Position {
                game: GameType::Null,
                declarer: Seat::Mittelhand,
                hands: [cards("C9 H9 DK"), cards("CK HJ DT"), cards("H7 D9")],
                skat: cards("CJ HK"),
                trick: Trick {
                    leader: Some(Seat::Hinterhand),
                    cards: [Some(c("S7")), None, None],
                },
                declarer_augen: 0,
                declarer_tricks: 0,
                tricks_played: 7,
            },
            "C9",
            "H9",
            None,
            Reason::NullPartner,
        ),
    ];
    for (position, chosen, alternative, revealed, expected) in positions {
        assert_eq!(position.check(), Ok(()));
        let chosen_line = trace(&position, c(chosen), &mut Meter::unlimited()).unwrap();
        let alternative_line = trace(&position, c(alternative), &mut Meter::unlimited()).unwrap();
        for line in [&chosen_line, &alternative_line] {
            let mut replay = position;
            for trick in line {
                assert_eq!(replay.trick.leader, Some(trick.leader));
                for &card in &trick.cards[replay.trick.len()..] {
                    assert!(replay.legal_cards().contains(card));
                    replay.play(card);
                }
                assert_eq!(replay.trick.leader, Some(trick.winner));
            }
            assert!(replay.is_over());
        }
        let input = PatternInput {
            game: GameType::Null,
            seat: Seat::Vorhand,
            declarer: Seat::Mittelhand,
            own: position.hands[0],
            chosen: c(chosen),
            alternative: c(alternative),
            led: position.trick.led(),
            declarer_possible: revealed,
            known_points: 0,
            chosen_line: &chosen_line,
            alternative_line: &alternative_line,
        };
        assert_eq!(detect_pattern(&input), Some(expected));
        if revealed.is_some() {
            assert_eq!(
                detect_pattern(&PatternInput {
                    declarer_possible: None,
                    ..input
                }),
                None
            );
        }
    }
}

#[test]
fn declarer_can_stay_below_the_public_lead() {
    use skat_analysis::Meter;
    use skat_analysis::debrief::{Reason, trace};
    let position = Position {
        game: GameType::Null,
        declarer: Seat::Vorhand,
        hands: [cards("H7 HJ"), cards("H8 C7"), cards("C8")],
        skat: cards("S7 S8"),
        trick: Trick {
            leader: Some(Seat::Hinterhand),
            cards: [Some(c("H9")), None, None],
        },
        declarer_augen: 0,
        declarer_tricks: 0,
        tricks_played: 8,
    };
    assert_eq!(position.check(), Ok(()));
    let chosen = trace(&position, c("HJ"), &mut Meter::unlimited()).unwrap();
    let alternative = trace(&position, c("H7"), &mut Meter::unlimited()).unwrap();
    assert_eq!(chosen[0].winner, Seat::Vorhand);
    assert_eq!(alternative[0].winner, Seat::Hinterhand);
    let input = PatternInput {
        game: GameType::Null,
        seat: Seat::Vorhand,
        declarer: Seat::Vorhand,
        own: position.hands[0],
        chosen: c("HJ"),
        alternative: c("H7"),
        led: Some(c("H9")),
        declarer_possible: None,
        known_points: 0,
        chosen_line: &chosen,
        alternative_line: &alternative,
    };
    assert_eq!(
        detect_pattern(&input),
        Some(Reason::NullStayUnder { higher: c("H9") })
    );
    assert_eq!(detect_pattern(&PatternInput { led: None, ..input }), None);
}
