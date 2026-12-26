// SPDX-License-Identifier: EUPL-1.2

//! The card and reason of a Null defender (#864) on fixed deals.

mod common;

use common::{c, cards, deal};
use skat_analysis::null_defence::{Defence, Outlook, Why, advise, advise_known};
use skat_analysis::{Budget, sampling::World};
use skat_core::{Action, Announcement, Game, GameType, RuleConfig, Seat, Suit};

const BUDGET: Budget = Budget {
    samples: 40,
    nodes_per_task: 1_000_000,
};

/// Vorhand declares Null Ouvert and holds Herz only with the nine and the
/// king; Mittelhand and Hinterhand defend.
fn start() -> Game {
    let mut game = Game::from_deal(
        deal(
            "C7 C8 C9 S7 S8 H9 HK D7 D8 D9",
            "S9 ST H7 HT HJ CK CA DT DJ DQ",
            "SJ SQ SK SA H8 HQ HA CT CJ CQ",
            "DK DA",
        ),
        RuleConfig::default(),
    );
    for action in [Action::Bid(23), Action::Hold, Action::Pass, Action::Pass] {
        game.apply(action).unwrap();
    }
    game.apply(Action::Hand).unwrap();
    game.apply(Action::Announce(Announcement {
        ouvert: true,
        ..Announcement::plain(GameType::Null)
    }))
    .unwrap();
    assert_eq!(game.view(Seat::Vorhand).declarer, Some(Seat::Vorhand));
    game
}

fn play(game: &mut Game, plays: &str) {
    for card in plays.split_whitespace() {
        game.apply(Action::Play(c(card))).unwrap();
    }
}

fn known(game: &Game) -> Option<Defence> {
    let seat = game.current_seat().unwrap();
    advise_known(
        &game.view(seat),
        World::from_omniscient(&game.omniscient_view()),
        None,
    )
}

#[test]
fn leads_low_where_the_declarer_has_to_go_over() {
    let mut game = start();
    // Mittelhand takes the first trick and is on lead.
    play(&mut game, "D7 DT SA");
    let advice = known(&game).unwrap();
    assert_eq!(advice.card, c("H7"));
    assert_eq!(
        advice.why,
        Why::GoOver {
            suit: Suit::Herz,
            likelihood: None
        }
    );
    assert_eq!(advice.open, Some((Suit::Herz, cards("H9 HK"))));
    assert_eq!(advice.outlook, Outlook::Beating);
    assert!(advice.exact);
}

#[test]
fn stays_under_the_declarers_card() {
    let mut game = start();
    play(&mut game, "H9");
    let advice = known(&game).unwrap();
    assert_eq!(advice.card, c("H7"));
    assert_eq!(advice.why, Why::StayUnder { declarer: c("H9") });
    assert_eq!(advice.outlook, Outlook::Beating);
}

#[test]
fn says_when_the_neighbouring_cards_are_equal() {
    let mut game = start();
    play(&mut game, "D7");
    let advice = known(&game).unwrap();
    assert_eq!(
        advice.why,
        Why::Equal {
            cards: cards("DT DJ DQ")
        }
    );
}

#[test]
fn uses_only_the_own_view_and_is_repeatable() {
    let mut game = start();
    play(&mut game, "D7 DT SA");
    let view = game.view(Seat::Mittelhand);
    let advice = advise(&view, BUDGET, 7, None).unwrap();
    assert_eq!(advise(&view, BUDGET, 7, None), Some(advice));
    assert_eq!(advice.card, c("H7"));
    // Hinterhand has shown no Karo, so the two unknown Karo are the Skat.
    assert!(advice.exact);
}

#[test]
fn has_nothing_for_the_declarer_or_out_of_turn() {
    let mut game = start();
    assert_eq!(
        advise(&game.view(Seat::Vorhand), BUDGET, 1, None),
        None,
        "declarer"
    );
    assert_eq!(
        advise(&game.view(Seat::Mittelhand), BUDGET, 1, None),
        None,
        "out of turn"
    );
    play(&mut game, "H9");
    // The partner's hand and the Skat are hidden: not all deals are examined.
    let advice = advise(&game.view(Seat::Mittelhand), BUDGET, 1, None).unwrap();
    assert!(!advice.exact);
}
