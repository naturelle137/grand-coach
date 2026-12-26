// SPDX-License-Identifier: EUPL-1.2

//! Card reading (#792): calibration of the likelihood words against the
//! real deals, and seeded positions that all produce an advice line.

use skat_analysis::evidence::PlaySignal;
use skat_analysis::policy;
use skat_analysis::reading::{Cause, Likelihood, VERY_LIKELY, chances, mistake_reading};
use skat_analysis::sampling::Place;
use skat_analysis::{Budget, baseline};
use skat_coach::{Consideration, advise, decision_seed};
use skat_core::{
    Action, Announcement, Card, Game, GameType, Phase, PlayerView, Rank, RuleConfig, Seat, Suit,
};

/// Easy's decision for the current seat, as every opponent takes it.
fn easy(view: &PlayerView) -> Action {
    match view.phase {
        Phase::Reizen => policy::bid_rule(view).unwrap().action,
        Phase::SkatAufnahme => policy::pickup_rule(view).unwrap().action,
        Phase::Druecken => policy::discard_rule(view).unwrap().action,
        Phase::Ansage => policy::announce_rule(view).unwrap().action,
        _ => baseline::play(view),
    }
}

/// Splitmix64: a tiny seeded stream for positions, independent of the crates.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The game of `seed`, played by Easy up to a seeded decision. `None` if all
/// passed.
fn position(seed: u64) -> Option<Game> {
    forced_position(seed, None)
}

/// Like [`position`], but a declarer announces `forced` where that is legal
/// (Easy hardly ever plays Null, so Null positions need this).
fn forced_position(seed: u64, forced: Option<GameType>) -> Option<Game> {
    let mut game = Game::new(seed, RuleConfig::default());
    let mut trace = Vec::new();
    while let Some(seat) = game.current_seat() {
        trace.push(game.clone());
        let view = game.view(seat);
        let mut action = easy(&view);
        if let (Phase::Ansage, Some(game)) = (view.phase, forced) {
            let wanted = Action::Announce(Announcement::plain(game));
            if view.legal_actions.contains(&wanted) {
                action = wanted;
            }
        }
        game.apply(action).ok()?;
    }
    if game.phase() == Phase::Eingepasst {
        return None;
    }
    let pick = (mix(seed) % trace.len() as u64) as usize;
    trace.into_iter().nth(pick)
}

fn truth(game: &Game, card: skat_core::Card) -> Place {
    let all = game.omniscient_view();
    Seat::ALL
        .into_iter()
        .find(|s| all.hands[s.index()].contains(card))
        .map_or(Place::Skat, Place::Seat)
}

const POSITIONS: u64 = 2_000;

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn reading_calibration_over_two_thousand_seeded_positions() {
    // [very likely, rather]: (right, said)
    let mut tally = [(0u32, 0u32); 2];
    let mut positions = 0;
    let mut seed = 0;
    while positions < POSITIONS {
        seed += 1;
        let Some(game) = position(seed) else { continue };
        positions += 1;
        // Every seat's view of the position: the cards it cannot see differ.
        for seat in Seat::ALL {
            let view = game.view(seat);
            for (card, place, chance, proven) in chances(&view, 400, seed) {
                let word = Likelihood::of(chance, proven);
                let slot = match word {
                    Some(Likelihood::Certain) => {
                        assert_eq!(truth(&game, card), place, "seed {seed}: {card:?} is proven");
                        continue;
                    }
                    Some(Likelihood::VeryLikely) => 0,
                    Some(Likelihood::Rather) => 1,
                    None => continue,
                };
                tally[slot].1 += 1;
                tally[slot].0 += u32::from(truth(&game, card) == place);
            }
        }
    }
    let rate = |t: (u32, u32)| f64::from(t.0) / f64::from(t.1.max(1));
    eprintln!(
        "very likely {:.3} of {}, rather {:.3} of {}",
        rate(tally[0]),
        tally[0].1,
        rate(tally[1]),
        tally[1].1
    );
    assert!(tally[0].1 >= 150 && tally[1].1 >= 500, "{tally:?}");
    assert!(rate(tally[0]) >= 0.85, "very likely: {tally:?}");
    assert!(rate(tally[1]) >= 0.60, "rather: {tally:?}");
}

/// A seeded card-play decision of the Null game of `seed`, played by Easy.
/// `None` unless Null comes about by itself. Easy hardly ever plays Null, so
/// seeds without a hand the policy would play as Null are skipped unplayed.
fn null_position(seed: u64) -> Option<Game> {
    let dealt = Game::new(seed, RuleConfig::default()).omniscient_view();
    if !dealt
        .hands
        .iter()
        .any(|&hand| policy::choose_game(hand).0 == GameType::Null)
    {
        return None;
    }
    let mut game = Game::new(seed, RuleConfig::default());
    let mut plays = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.phase == Phase::Spiel {
            if view.contract.is_none_or(|c| c.game != GameType::Null) {
                return None;
            }
            plays.push(game.clone());
        }
        game.apply(easy(&view)).ok()?;
    }
    let pick = (mix(seed) % plays.len().max(1) as u64) as usize;
    plays.into_iter().nth(pick)
}

const NULL_POSITIONS: u64 = 1_000;

/// Null has its own calibration (#834): naturally announced Null and Null
/// Ouvert games, apart from the mixed positions above.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn reading_calibration_over_a_thousand_seeded_null_positions() {
    let mut tally = [(0u32, 0u32); 2];
    let (mut positions, mut ouvert, mut seed) = (0, 0, 1_000_000);
    while positions < NULL_POSITIONS {
        seed += 1;
        let Some(game) = null_position(seed) else {
            continue;
        };
        positions += 1;
        let announced = game.view(Seat::Vorhand).contract.expect("a game");
        ouvert += u32::from(announced.ouvert);
        for seat in Seat::ALL {
            let view = game.view(seat);
            for (card, place, chance, proven) in chances(&view, 400, seed) {
                let slot = match Likelihood::of(chance, proven) {
                    Some(Likelihood::Certain) => {
                        assert_eq!(truth(&game, card), place, "seed {seed}: {card:?} is proven");
                        continue;
                    }
                    Some(Likelihood::VeryLikely) => 0,
                    Some(Likelihood::Rather) => 1,
                    None => continue,
                };
                tally[slot].1 += 1;
                tally[slot].0 += u32::from(truth(&game, card) == place);
            }
        }
    }
    let rate = |t: (u32, u32)| f64::from(t.0) / f64::from(t.1.max(1));
    eprintln!(
        "Null ({ouvert} Ouvert, last seed {seed}): very likely {:.3} of {}, rather {:.3} of {}",
        rate(tally[0]),
        tally[0].1,
        rate(tally[1]),
        tally[1].1
    );
    assert!(ouvert > 0, "no Null Ouvert among the positions");
    assert!(tally[0].1 >= 500 && tally[1].1 >= 500, "{tally:?}");
    assert!(rate(tally[0]) >= 0.85, "very likely: {tally:?}");
    assert!(rate(tally[1]) >= 0.60, "rather: {tally:?}");
}

/// Thirty seeded positions found by scanning games played by Easy (Null and
/// Grand announced by force, as Easy hardly ever plays Null): the seed, the
/// forced game and what the position is.
const POSITIONS_WITH_A_LINE: [(u64, Option<GameType>, &str); 30] = [
    (186, None, "reizen"),
    (287, None, "reizen"),
    (696, None, "reizen"),
    (1288, None, "reizen"),
    (1758, None, "reizen"),
    (65, None, "ansage"),
    (151, None, "ansage"),
    (283, None, "suit-declarer"),
    (652, None, "suit-declarer"),
    (884, None, "suit-declarer"),
    (1595, None, "suit-declarer"),
    (266, None, "suit-defender"),
    (474, None, "suit-defender"),
    (618, None, "suit-defender"),
    (544, None, "suit-defender"),
    (1417, None, "suit-defender"),
    (1332, None, "suit-defender"),
    (1350, None, "suit-defender"),
    (1491, None, "suit-defender"),
    (564, Some(GameType::Grand), "grand-declarer"),
    (1046, Some(GameType::Grand), "grand-declarer"),
    (1214, Some(GameType::Grand), "grand-declarer"),
    (228, Some(GameType::Grand), "grand-defender"),
    (265, Some(GameType::Grand), "grand-defender"),
    (556, Some(GameType::Grand), "grand-defender"),
    (5612, Some(GameType::Null), "null-declarer"),
    (3599, Some(GameType::Null), "null-defender"),
    (8023, Some(GameType::Null), "null-defender"),
    (6252, Some(GameType::Null), "null-defender"),
    (9172, Some(GameType::Null), "null-defender"),
];

fn readings(e: &skat_coach::Explanation) -> Vec<skat_coach::CardReading> {
    e.considerations
        .iter()
        .filter_map(|c| match c {
            Consideration::Reading(r) => Some(*r),
            Consideration::Known(_) => None,
        })
        .collect()
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn reading_thirty_seeded_positions_each_name_a_decisive_card() {
    let mut causes = [0u32; 8];
    for (seed, forced, label) in POSITIONS_WITH_A_LINE {
        let game = forced_position(seed, forced).expect("a played game");
        let seat = game.current_seat().unwrap();
        let view = game.view(seat);
        let e = advise(&view, Budget::INTERACTIVE, seed, None).expect("advice");
        let lines = readings(&e);
        assert!(
            (1..=skat_coach::reading::MAX_CARDS).contains(&lines.len()),
            "{label} {seed}: {lines:?}"
        );
        let shape = match label {
            "reizen" => view.phase == Phase::Reizen,
            "ansage" => view.phase == Phase::Ansage,
            l if l.ends_with("declarer") => view.declarer == Some(seat),
            _ => view.declarer.is_some_and(|d| d != seat),
        };
        assert!(shape, "{label} {seed} is not that kind of position");
        if let Some(game) = forced {
            assert_eq!(view.contract.map(|c| c.game), Some(game), "{label} {seed}");
        }
        for r in lines {
            // Permitted view: never an own card, never the seat itself.
            assert!(!view.hand.contains(r.card), "{label} {seed}: own card");
            assert_ne!(r.place, Place::Seat(seat), "{label} {seed}");
            assert!(r.chance >= skat_analysis::reading::RATHER, "{r:?}");
            assert!(r.stake >= skat_coach::reading::DECISIVE_POINTS, "{r:?}");
            // The line is true often enough to word it; here only a plain
            // consistency check against the real deal for proven cards.
            if r.likelihood == Likelihood::Certain {
                assert_eq!(truth(&game, r.card), r.place, "{label} {seed}");
            }
            causes[match r.cause {
                Cause::Void { .. } => 0,
                Cause::Bid { .. } => 1,
                Cause::Pass { .. } => 2,
                Cause::Counting => 3,
                Cause::Play { .. } => 4,
                Cause::Druecken { .. } => 5,
                Cause::Declarer { .. } => 6,
                Cause::Kontra => 7,
            }] += 1;
        }
        let again = advise(&view, Budget::INTERACTIVE, seed, None).expect("advice");
        assert_eq!(
            readings(&again),
            readings(&e),
            "{label} {seed}: deterministic"
        );
    }
    eprintln!("causes void/bid/pass/counting/play/drücken/declarer/kontra: {causes:?}");
    assert!(causes[1] > 0, "some line cites a bid: {causes:?}");
}

#[test]
fn reading_names_the_bid_that_places_the_card() {
    // Seed 186 at Reizen: a seat bid high, which puts a decisive card there.
    let game = position(186).expect("a played game");
    let view = game.view(game.current_seat().unwrap());
    assert_eq!(view.phase, Phase::Reizen);
    let e = advise(&view, Budget::INTERACTIVE, 186, None).expect("advice");
    let lines = readings(&e);
    assert!(!lines.is_empty());
    for r in lines {
        let Cause::Bid { seat, value } = r.cause else {
            continue;
        };
        assert_eq!(r.place, Place::Seat(seat), "the bidder holds the card");
        assert!(value >= 18);
        assert!(view.bidding.iter().any(|b| b.seat == seat));
    }
}

#[test]
fn reading_counting_aid_and_hand_are_never_named() {
    // A card in the own hand or the played cards is not hidden.
    let game = position(283).expect("a played game");
    let view = game.view(game.current_seat().unwrap());
    let e = advise(&view, Budget::INTERACTIVE, 283, None).expect("advice");
    let played: skat_core::CardSet = view.tricks.iter().flat_map(|t| t.cards).collect();
    for r in readings(&e) {
        assert!(!view.hand.contains(r.card) && !played.contains(r.card));
    }
}

#[test]
fn reading_texts_carry_no_figures_or_model_wording() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
    for file in ["de.ftl", "en.ftl"] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        let lines: Vec<&str> = text
            .lines()
            .filter(|l| l.starts_with("coach-reading-"))
            .collect();
        assert_eq!(lines.len(), 21, "{file}");
        for line in lines {
            let lower = line.to_lowercase();
            for word in [
                "stichprobe",
                "sample",
                "modell",
                "model",
                "prozent",
                "percent",
                "%",
                "wahrscheinlichkeit",
                "probability",
                "welt",
                "world",
            ] {
                assert!(!lower.contains(word), "{file}: {line}");
            }
            let mut rest = line;
            while let Some(i) = rest.find("{ $") {
                let name: String = rest[i + 3..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric())
                    .collect();
                assert!(
                    [
                        "card", "where", "because", "player", "value", "played", "line", "better",
                        "chosen", "over", "suit"
                    ]
                    .contains(&name.as_str()),
                    "{file}: {line}"
                );
                rest = &rest[i + 3..];
            }
            assert!(!line.chars().any(|c| c.is_ascii_digit()), "{file}: {line}");
        }
    }
}

/// The decision of the seeded game with `tricks` completed tricks and `on
/// table` cards in the current one.
fn decision(seed: u64, tricks: usize, on_table: usize) -> PlayerView {
    let mut game = Game::new(seed, RuleConfig::default());
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.phase == Phase::Spiel
            && view.tricks.len() == tricks
            && view.current_trick.len() == on_table
        {
            return view;
        }
        game.apply(easy(&view)).expect("a legal Easy action");
    }
    panic!("seed {seed} has no decision at {tricks}/{on_table}");
}

fn card(suit: Suit, rank: Rank) -> Card {
    Card::new(suit, rank)
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn reading_names_the_play_that_places_the_card() {
    // Mittelhand fed the Herz-Koenig into the partner's trick.
    let view = decision(662, 3, 0);
    let e = advise(&view, Budget::INTERACTIVE, decision_seed(1, &view), None).expect("advice");
    let named = readings(&e).into_iter().any(|r| {
        r.card == card(Suit::Herz, Rank::Neun)
            && r.cause
                == Cause::Play {
                    seat: Seat::Mittelhand,
                    card: card(Suit::Herz, Rank::Koenig),
                    signal: PlaySignal::Schmier,
                }
    });
    assert!(named, "{:?}", readings(&e));
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn a_weaker_card_is_a_reading_mistake_only_if_the_location_was_clear() {
    use Rank::{Acht, Ass, Dame, Koenig, Neun, Sieben, Zehn};
    use Suit::{Herz, Karo, Kreuz, Pik};
    let judged = |seed, tricks, on_table, chosen, better| {
        let view = decision(seed, tricks, on_table);
        let base = decision_seed(1, &view);
        let found = mistake_reading(&view, chosen, better, Budget::INTERACTIVE, base, None);
        if let Some(r) = found {
            // Never a guess: certain or very probable in the player's view.
            assert_ne!(r.likelihood, Likelihood::Rather, "seed {seed}");
            let (_, place, chance, proven) = chances(&view, 400, base)
                .into_iter()
                .find(|c| c.0 == r.card)
                .expect("a hidden card");
            assert_eq!(place, r.place, "seed {seed}");
            assert!(proven || chance >= VERY_LIKELY, "seed {seed}: {chance}");
        }
        found.map(|r| (r.card, r.likelihood))
    };
    assert_eq!(
        judged(66, 4, 1, card(Herz, Ass), card(Pik, Neun)),
        Some((card(Herz, Koenig), Likelihood::VeryLikely))
    );
    // Here the play itself placed the card: a partner who fed nothing.
    let view = decision(98, 5, 0);
    let r = mistake_reading(
        &view,
        card(Kreuz, Acht),
        card(Karo, Zehn),
        Budget::INTERACTIVE,
        decision_seed(1, &view),
        None,
    )
    .expect("a reading mistake");
    assert!(matches!(
        r.cause,
        Cause::Play {
            signal: PlaySignal::NoSchmier,
            ..
        }
    ));
    // Here what the declarer bid and announced placed the card (#809).
    let view = decision(42, 4, 0);
    assert_eq!(
        judged(42, 4, 0, card(Herz, Ass), card(Karo, Dame)),
        Some((card(Karo, Sieben), Likelihood::VeryLikely))
    );
    let base = decision_seed(1, &view);
    let (chosen, better) = (card(Herz, Ass), card(Karo, Dame));
    let r = mistake_reading(&view, chosen, better, Budget::INTERACTIVE, base, None);
    assert!(
        matches!(r.map(|r| r.cause), Some(Cause::Declarer { .. })),
        "{r:?}"
    );
    // Weaker cards that no clearly placed card explains.
    assert_eq!(judged(2, 5, 1, card(Herz, Ass), card(Pik, Koenig)), None);
    assert_eq!(judged(5, 5, 0, card(Kreuz, Dame), card(Herz, Neun)), None);
    assert_eq!(judged(4, 6, 1, card(Pik, Ass), card(Herz, Acht)), None);
    // Herz-König elsewhere only halves a large gap (155 to 77 points), so the
    // weaker card would not have cost little.
    assert_eq!(judged(567, 7, 0, card(Kreuz, Acht), card(Kreuz, Ass)), None);
}

/// In Null a card a play placed is named although its place alone has no
/// stake (#834): here the declarer stayed under the Herz-König.
#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn reading_names_the_null_card_the_declarer_stayed_under() {
    let view = decision(1_033_477, 3, 0);
    assert_eq!(view.contract.map(|c| c.game), Some(GameType::Null));
    let e = advise(&view, Budget::INTERACTIVE, decision_seed(1, &view), None).expect("advice");
    let line = readings(&e)
        .into_iter()
        .find(|r| r.is_null_signal())
        .expect("a signal line");
    assert_eq!(line.card, card(Suit::Herz, Rank::Bube));
    assert!(
        matches!(
            line.cause,
            Cause::Play {
                signal: PlaySignal::Under { over },
                card: under,
                ..
            } if over == card(Suit::Herz, Rank::Koenig) && under == card(Suit::Herz, Rank::Acht)
        ),
        "{line:?}"
    );
    assert!(view.hand.iter().any(|c| c.suit() == line.card.suit()));
}
