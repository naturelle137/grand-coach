// SPDX-License-Identifier: EUPL-1.2

//! Legal, hand-specified endgame witnesses for debrief continuations.

mod common;

use common::{c, cards};
use skat_analysis::debrief::{TraceError, compare_world, trace};
use skat_analysis::double_dummy::Position;
use skat_analysis::{Interrupted, Meter};
use skat_core::{GameType, Seat, Trick};

fn grand() -> Position {
    let p = Position {
        game: GameType::Grand,
        declarer: Seat::Vorhand,
        hands: [cards("HA H7"), cards("H8 SJ"), cards("DT D7")],
        skat: cards("C7 C8"),
        trick: Trick {
            leader: Some(Seat::Vorhand),
            cards: [None; 3],
        },
        declarer_augen: 85,
        declarer_tricks: 8,
        tricks_played: 8,
    };
    assert_eq!(p.check(), Ok(()));
    p
}

#[test]
fn traces_forced_alternatives_and_rejects_illegal_cards() {
    let p = grand();
    let best = trace(&p, c("HA"), &mut Meter::unlimited()).unwrap();
    assert_eq!(best.len(), 2);
    // HA is followed by H8; HH has no hearts. VH wins the first trick.
    assert_eq!(best[0].winner, Seat::Vorhand);
    assert_eq!(best[0].cards[0], c("HA"));
    let other = trace(&p, c("H7"), &mut Meter::unlimited()).unwrap();
    assert_eq!(other[0].cards[0], c("H7"));
    assert_eq!(
        trace(&p, c("C7"), &mut Meter::unlimited()),
        Err(TraceError::InvalidPosition)
    );
    assert_eq!(
        trace(&p, c("HA"), &mut Meter::new(0, None)),
        Err(TraceError::Interrupted(Interrupted::BudgetExhausted))
    );
}

#[test]
fn compares_paired_forced_cards_in_the_same_world() {
    let p = grand();
    let divergence = compare_world(&p, c("H7"), c("HA"), &mut Meter::unlimited())
        .unwrap()
        .expect("the first trick differs");
    // H8 beats H7, while HA beats H8; HH cannot follow hearts.
    assert_eq!(divergence.trick, 0);
    assert_eq!(divergence.chosen.winner, Seat::Mittelhand);
    assert_eq!(divergence.alternative.winner, Seat::Vorhand);
    assert_eq!(
        compare_world(&p, c("HA"), c("HA"), &mut Meter::unlimited()),
        Ok(None)
    );
}

#[test]
fn sampled_worlds_are_deterministic_and_cancelled_work_is_not_reported() {
    use skat_analysis::debrief::{SampleError, sampled_divergences};
    use skat_analysis::{Budget, Cancel};
    use skat_core::{Action, Announcement, Game, Phase, RuleConfig};

    let budget = Budget {
        samples: 5,
        nodes_per_task: 1_000_000,
    };
    let mut checked = 0;
    for seed in 0..20 {
        let mut game = Game::new(seed, RuleConfig::default());
        while game.phase() != Phase::Spiel || game.tricks().len() < 7 {
            let Some(seat) = game.current_seat() else {
                break;
            };
            let view = game.view(seat);
            let action = match view.phase {
                Phase::Reizen if view.bid == 0 => Action::Bid(18),
                Phase::Reizen => Action::Pass,
                Phase::Ansage => Action::Announce(Announcement::plain(GameType::Grand)),
                _ => view.legal_actions[0],
            };
            game.apply(action).unwrap();
        }
        let Some(seat) = game.current_seat() else {
            continue;
        };
        let view = game.view(seat);
        let cards: Vec<_> = view
            .legal_actions
            .iter()
            .filter_map(|a| match a {
                Action::Play(card) => Some(*card),
                _ => None,
            })
            .collect();
        if cards.len() < 2 {
            continue;
        }
        let result = sampled_divergences(&view, cards[0], cards[1], budget, 99, None).unwrap();
        assert_eq!(
            result,
            sampled_divergences(&view, cards[0], cards[1], budget, 99, None).unwrap()
        );
        assert!(result.worlds > 0);
        assert!(result.by_trick.iter().sum::<f64>() <= result.total_weight + 1e-9);
        let cancel = Cancel::new();
        cancel.cancel();
        assert_eq!(
            sampled_divergences(&view, cards[0], cards[1], budget, 99, Some(&cancel)),
            Err(SampleError::Trace(TraceError::Interrupted(
                Interrupted::Cancelled
            )))
        );
        checked += 1;
    }
    assert!(
        checked >= 5,
        "not enough positions with a choice: {checked}"
    );
}

#[test]
fn tactical_patterns_require_their_specific_witness() {
    use skat_analysis::debrief::{PatternInput, Reason, detect_pattern};
    use skat_core::CompletedTrick;
    fn t(leader: Seat, raw: [&str; 3], winner: Seat) -> CompletedTrick {
        CompletedTrick {
            leader,
            cards: raw.map(c),
            winner,
        }
    }
    let vh = Seat::Vorhand;
    let mh = Seat::Mittelhand;
    let hh = Seat::Hinterhand;
    let chosen = [t(vh, ["H7", "H8", "D7"], mh)];
    let alt = [t(vh, ["CJ", "SJ", "D7"], vh)];
    let mut p = PatternInput {
        game: GameType::Grand,
        seat: vh,
        declarer: vh,
        own: cards("H7 CJ"),
        chosen: c("H7"),
        alternative: c("CJ"),
        led: None,
        declarer_possible: None,
        known_points: 0,
        chosen_line: &chosen,
        alternative_line: &alt,
    };
    assert_eq!(detect_pattern(&p), Some(Reason::DrawTrump));
    p.led = Some(c("H9"));
    assert_eq!(detect_pattern(&p), Some(Reason::Cut));
    p.alternative_line = &chosen;
    assert_eq!(detect_pattern(&p), None);

    let chosen = [t(vh, ["CJ", "SJ", "D7"], vh)];
    let alt = [t(vh, ["HA", "H8", "D7"], vh), t(vh, ["CJ", "D8", "D9"], vh)];
    p = PatternInput {
        own: cards("CJ HA"),
        chosen: c("CJ"),
        alternative: c("HA"),
        led: None,
        chosen_line: &chosen,
        alternative_line: &alt,
        ..p
    };
    assert_eq!(detect_pattern(&p), Some(Reason::SaveTrump));
    p.alternative_line = &alt[..1];
    assert_eq!(detect_pattern(&p), None);

    let chosen = [t(mh, ["HA", "H8", "H7"], mh)];
    let alt = [t(mh, ["HA", "H8", "HT"], mh)];
    p = PatternInput {
        seat: vh,
        declarer: hh,
        own: cards("H7 HT"),
        chosen: c("H7"),
        alternative: c("HT"),
        chosen_line: &chosen,
        alternative_line: &alt,
        ..p
    };
    assert_eq!(detect_pattern(&p), Some(Reason::FeedPartner));
    p.declarer = mh;
    assert_eq!(detect_pattern(&p), None);

    let chosen = [t(vh, ["H7", "HA", "H8"], mh)];
    let alt = [
        t(vh, ["DA", "D8", "D9"], vh),
        t(vh, ["H7", "HA", "H8"], mh),
        t(mh, ["H9", "HQ", "HT"], vh),
    ];
    p = PatternInput {
        seat: vh,
        declarer: vh,
        own: cards("H7 HT DA"),
        chosen: c("H7"),
        alternative: c("DA"),
        chosen_line: &chosen,
        alternative_line: &alt,
        ..p
    };
    assert_eq!(detect_pattern(&p), Some(Reason::GuardTen { ten: c("HT") }));
    p.own = cards("H7 DA");
    // Without the ten the specific reason is gone; the plain trick reason of
    // #791 remains (the alternative wins the trick).
    assert_eq!(
        detect_pattern(&p),
        Some(Reason::TakeTrick { card: c("DA") })
    );

    let chosen = [t(vh, ["HA", "H8", "SJ"], hh)];
    let alt = [t(vh, ["DA", "D8", "D9"], vh), t(vh, ["HA", "H7", "H9"], vh)];
    p = PatternInput {
        own: cards("HA DA"),
        chosen: c("HA"),
        alternative: c("DA"),
        chosen_line: &chosen,
        alternative_line: &alt,
        ..p
    };
    assert_eq!(detect_pattern(&p), Some(Reason::SaveAce { ace: c("HA") }));

    let chosen = [t(vh, ["H7", "H8", "DT"], mh)];
    let alt = [t(vh, ["H8", "H7", "DT"], vh)];
    p = PatternInput {
        own: cards("H7 H8"),
        chosen: c("H7"),
        alternative: c("H8"),
        known_points: 55,
        chosen_line: &chosen,
        alternative_line: &alt,
        ..p
    };
    assert_eq!(
        detect_pattern(&p),
        Some(Reason::CountPoints {
            target: 61,
            needed: 6
        })
    );
    p.known_points = 70;
    assert_eq!(
        detect_pattern(&p),
        Some(Reason::TakeTrick { card: c("H8") })
    );
    p.known_points = 85;
    assert_eq!(
        detect_pattern(&p),
        Some(Reason::CountPoints {
            target: 90,
            needed: 5
        })
    );
    // A defender wins at 60, not 61.
    let chosen = [t(vh, ["H8", "H7", "DT"], vh)];
    let alt = [t(vh, ["H7", "H8", "DT"], mh)];
    p = PatternInput {
        seat: mh,
        declarer: vh,
        own: cards("H7 H8"),
        chosen: c("H8"),
        alternative: c("H7"),
        known_points: 55,
        chosen_line: &chosen,
        alternative_line: &alt,
        ..p
    };
    assert_eq!(
        detect_pattern(&p),
        Some(Reason::CountPoints {
            target: 60,
            needed: 5
        })
    );
    p.game = GameType::Null;
    assert_eq!(detect_pattern(&p), None);
}

#[test]
fn tactical_support_requires_weight_and_effective_sample_size() {
    use skat_analysis::debrief::{Reason, SampledDivergences};
    let mut sample = SampledDivergences {
        worlds: 24,
        total_weight: 24.0,
        squared_weight: 24.0,
        by_trick: [0.0; 10],
        enumerated: false,
        gain_weight: 24.0,
        gain_squared: 24.0,
        patterns: vec![(Reason::DrawTrump, 18.0)],
    };
    assert_eq!(sample.supported_pattern(), Some(Reason::DrawTrump));
    sample.patterns[0].1 = 17.0;
    assert_eq!(sample.supported_pattern(), None);
    sample.patterns[0].1 = 24.0;
    sample.squared_weight = 100.0;
    assert_eq!(sample.supported_pattern(), None);
    sample.enumerated = true;
    assert_eq!(sample.supported_pattern(), Some(Reason::DrawTrump));
    sample.total_weight = 0.0;
    assert_eq!(sample.supported_pattern(), None);
}

#[test]
fn support_counts_only_worlds_with_a_gap_and_prefers_specific_reasons() {
    use skat_analysis::debrief::{Reason, SampledDivergences};
    let card = c("HA");
    let mut sample = SampledDivergences {
        worlds: 40,
        total_weight: 40.0,
        squared_weight: 40.0,
        by_trick: [0.0; 10],
        enumerated: false,
        gain_weight: 24.0,
        gain_squared: 24.0,
        patterns: vec![(Reason::BetterTrick { card }, 24.0)],
    };
    // 24 of 40 worlds gain and all of them show the general reason.
    assert_eq!(
        sample.supported_pattern(),
        Some(Reason::BetterTrick { card })
    );
    assert!(Reason::BetterTrick { card }.is_general());
    // A specific reason with the same support wins over the general one.
    sample.patterns.push((Reason::KeepCard { card }, 24.0));
    assert_eq!(sample.supported_pattern(), Some(Reason::KeepCard { card }));
    assert!(!Reason::KeepCard { card }.is_general());
    // A split below 75 % of the gap worlds leaves the reason unnamed.
    sample.patterns = vec![
        (Reason::KeepCard { card }, 14.0),
        (Reason::TakeTrick { card }, 10.0),
    ];
    assert_eq!(sample.supported_pattern(), None);
}
