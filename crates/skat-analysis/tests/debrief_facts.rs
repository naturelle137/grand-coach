// SPDX-License-Identifier: EUPL-1.2

//! The facts about own cards the review states where no tactical pattern
//! explains a gap (#895), on constructed continuations.

mod common;

use common::{c, cards};
use skat_analysis::debrief::{PatternInput, Reason, SampledDivergences, Taker, detect_facts};
use skat_core::{Card, CardSet, CompletedTrick, GameType, Seat, Suit};

const ME: Seat = Seat::Vorhand;
const B: Seat = Seat::Mittelhand;

fn trick(leader: Seat, three: &str, winner: Seat) -> CompletedTrick {
    let v: Vec<Card> = three.split_whitespace().map(c).collect();
    CompletedTrick {
        leader,
        cards: [v[0], v[1], v[2]],
        winner,
    }
}

fn input<'a>(
    game: GameType,
    declarer: Seat,
    own: CardSet,
    chosen: Card,
    alternative: Card,
    chosen_line: &'a [CompletedTrick],
    alternative_line: &'a [CompletedTrick],
) -> PatternInput<'a> {
    PatternInput {
        game,
        seat: ME,
        declarer,
        own,
        chosen,
        alternative,
        led: None,
        declarer_possible: None,
        known_points: 0,
        chosen_line,
        alternative_line,
    }
}

#[test]
fn a_kept_card_says_how_it_was_lost_and_a_trumpf_ruffs_later() {
    let own = cards("H7 HT S7");
    // Playing S7 first, the Herz-Ten falls to a Trumpf later; leading H7
    // first keeps the Pik Seven to ruff the Herz trick with.
    let chosen = [
        trick(ME, "S7 SA S8", B),
        trick(B, "HQ H8 HT", B),
        trick(B, "C7 C8 H7", B),
    ];
    let alternative = [
        trick(ME, "H7 HA H8", B),
        trick(B, "HQ HK HT", ME),
        trick(ME, "C7 S7 C8", ME),
    ];
    let p = input(
        GameType::Farbe(Suit::Pik),
        ME,
        own,
        c("S7"),
        c("H7"),
        &chosen,
        &alternative,
    );
    let facts = detect_facts(&p);
    assert!(
        facts.contains(&Reason::OwnCardKept {
            card: c("H7"),
            own: c("HT"),
            wins: true,
            taker: Taker::Higher,
        }),
        "{facts:?}"
    );
    // The first trick is lost either way and gives the same Augen.
    assert!(
        !facts
            .iter()
            .any(|f| matches!(f, Reason::ThisTrick { .. } | Reason::LaterRuff { .. })),
        "{facts:?}"
    );
}

#[test]
fn a_later_ruff_and_this_trick_are_named() {
    let own = cards("H7 S7 CA");
    let chosen = [trick(ME, "H7 HA H8", B), trick(B, "C7 C8 CA", B)];
    let alternative = [trick(ME, "CA C9 CQ", ME), trick(B, "D7 D8 S7", ME)];
    let mut p = input(
        GameType::Farbe(Suit::Pik),
        ME,
        own,
        c("H7"),
        c("CA"),
        &chosen,
        &alternative,
    );
    p.led = None;
    let facts = detect_facts(&p);
    assert!(
        facts.contains(&Reason::ThisTrick {
            card: c("CA"),
            ours: true,
            turns: true,
        }),
        "{facts:?}"
    );
    assert!(
        facts.contains(&Reason::LaterRuff {
            card: c("CA"),
            trumpf: c("S7"),
            suit: Suit::Karo,
        }),
        "{facts:?}"
    );
}

#[test]
fn null_names_the_own_card_that_is_caught_or_catches() {
    let own = cards("H7 HA");
    let caught = [trick(B, "H8 H9 HA", ME)];
    let free = [trick(B, "H8 H9 H7", B)];
    let p = input(GameType::Null, ME, own, c("HA"), c("H7"), &caught, &free);
    assert_eq!(
        detect_facts(&p),
        [Reason::NullCaught {
            card: c("H7"),
            own: c("HA"),
        }]
    );
    // As a defender: the alternative makes the declarer take the trick.
    let escapes = [trick(ME, "HA H9 H8", ME)];
    let forced = [trick(ME, "H7 H9 D8", B)];
    let p = input(GameType::Null, B, own, c("HA"), c("H7"), &escapes, &forced);
    assert_eq!(
        detect_facts(&p),
        [Reason::NullCatches {
            card: c("H7"),
            own: c("H7"),
        }]
    );
}

#[test]
fn a_fact_needs_most_of_the_deals_that_pay_off() {
    let fact = |own: &str| Reason::OwnCardKept {
        card: c("H7"),
        own: c(own),
        wins: true,
        taker: Taker::Trumpf,
    };
    let this = Reason::ThisTrick {
        card: c("H7"),
        ours: true,
        turns: true,
    };
    let sampled = |patterns| SampledDivergences {
        worlds: 40,
        total_weight: 40.0,
        squared_weight: 40.0,
        by_trick: [0.0; 10],
        enumerated: false,
        gain_weight: 30.0,
        gain_squared: 30.0,
        patterns,
    };
    // Half of the 30 paying deals is not most of them.
    assert_eq!(sampled(vec![(fact("HT"), 15.0)]).supported_fact(), None);
    assert_eq!(
        sampled(vec![(fact("HT"), 16.0)]).supported_fact(),
        Some(fact("HT"))
    );
    // A card fact goes before one about the trick, however often that holds.
    let both = sampled(vec![(this, 30.0), (fact("HA"), 16.0), (fact("HT"), 20.0)]);
    assert_eq!(both.supported_fact(), Some(fact("HT")));
    // Facts never become the detected pattern that drills and history use.
    assert_eq!(both.supported_pattern(), None);
}
