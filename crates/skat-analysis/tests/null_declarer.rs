// SPDX-License-Identifier: EUPL-1.2

//! The card and reason of a Null declarer (#865) on fixed deals.

mod common;

use common::{c, deal};
use skat_analysis::null_declarer::{Judged, Outlook, Ranking, Why, advise, advise_known};
use skat_analysis::sampling::World;
use skat_core::{Action, Announcement, Game, GameType, RuleConfig, Seat, Suit};

/// Vorhand declares Null Hand: Karo and Herz can always be played under,
/// Pik has a gap.
fn start(vorhand: &str, mittelhand: &str, hinterhand: &str, skat: &str) -> Game {
    let mut game = Game::from_deal(
        deal(vorhand, mittelhand, hinterhand, skat),
        RuleConfig::default(),
    );
    for action in [Action::Bid(23), Action::Hold, Action::Pass, Action::Pass] {
        game.apply(action).unwrap();
    }
    game.apply(Action::Hand).unwrap();
    game.apply(Action::Announce(Announcement::plain(GameType::Null)))
        .unwrap();
    assert_eq!(game.view(Seat::Vorhand).declarer, Some(Seat::Vorhand));
    game
}

fn gap_game() -> Game {
    start(
        "H7 H8 H9 D7 D8 D9 C7 C8 S7 SK",
        "HT HJ HQ DT DJ DQ C9 CT S8 S9",
        "HK HA DK DA CJ CQ CK CA ST SJ",
        "SQ SA",
    )
}

fn play(game: &mut Game, plays: &str) {
    for card in plays.split_whitespace() {
        game.apply(Action::Play(c(card))).unwrap();
    }
}

fn ranking(game: &Game) -> Ranking {
    let seat = game.current_seat().unwrap();
    advise(&game.view(seat), 7, None).unwrap()
}

fn known(game: &Game) -> Ranking {
    let seat = game.current_seat().unwrap();
    advise_known(
        &game.view(seat),
        World::from_omniscient(&game.omniscient_view()),
        7,
        None,
    )
    .unwrap()
}

#[test]
fn leads_a_safe_suit_first_and_names_the_dangerous_one() {
    let advice = ranking(&gap_game()).advice;
    assert!(
        matches!(
            advice.why,
            Why::LeadSafe {
                risky: Some(Suit::Pik),
                ..
            }
        ),
        "{advice:?}"
    );
    assert_eq!(advice.danger, Some(Suit::Pik));
    assert_ne!(advice.card.suit(), Suit::Pik);
}

#[test]
fn stays_under_with_the_highest_card_that_can() {
    let mut game = gap_game();
    // Hinterhand takes the first trick and leads Herz-Koenig.
    play(&mut game, "D7 DT DK HK");
    let advice = ranking(&game).advice;
    assert_eq!(advice.card, c("H9"), "{advice:?}");
    assert_eq!(advice.why, Why::HighestUnder { over: c("HK") });
}

#[test]
fn throws_off_the_card_of_the_dangerous_suit() {
    let mut game = gap_game();
    // Hinterhand takes the first trick and leads Kreuz, then Vorhand is
    // void in the suit led.
    play(&mut game, "C7 C9 CJ");
    play(&mut game, "CA C8 CT");
    play(&mut game, "CQ");
    let ranking = ranking(&game);
    assert_eq!(ranking.advice.card, c("SK"), "{ranking:?}");
    assert_eq!(ranking.advice.why, Why::ThrowRisk { suit: Suit::Pik });
    assert_eq!(ranking.judge(c("SK")), Some(Judged::Fine));
}

#[test]
fn an_ace_led_takes_the_trick_and_is_a_mistake() {
    let game = start(
        "HA H7 H8 D7 D8 D9 C7 C8 S7 S8",
        "HT HJ HQ DT DJ DQ C9 CT S9 ST",
        "H9 HK DK DA CJ CQ CK CA SJ SQ",
        "SK SA",
    );
    let ranking = ranking(&game);
    assert!(
        matches!(ranking.judge(c("HA")), Some(Judged::Worse(_))),
        "{ranking:?}"
    );
}

#[test]
fn says_when_every_card_takes_the_trick() {
    let mut game = start(
        "H7 H8 H9 D7 D8 D9 C7 C8 SJ SQ",
        "DT DK DA S7 S9 ST HT HJ C9 CT",
        "S8 SK SA HQ HK HA CJ CQ CK CA",
        "DJ DQ",
    );
    // Mittelhand takes the first trick and leads Pik-Sieben.
    play(&mut game, "D7 DT HA S7 S8");
    let advice = ranking(&game).advice;
    assert_eq!(advice.why, Why::TakesTrick, "{advice:?}");
    assert_eq!(advice.outlook, Outlook::Lost);
}

#[test]
fn a_null_without_a_gap_is_safe_on_the_real_deal() {
    let mut game = start(
        "H7 H8 H9 D7 D8 D9 C7 C8 S7 S8",
        "HT HJ HQ DT DJ DQ C9 CT S9 ST",
        "HK HA DK DA CJ CQ CK CA SJ SQ",
        "SK SA",
    );
    play(&mut game, "D7 DT DK HK");
    let advice = known(&game).advice;
    assert_eq!(advice.outlook, Outlook::Safe, "{advice:?}");
    assert!(advice.certain);
}
