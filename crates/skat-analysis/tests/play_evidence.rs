// SPDX-License-Identifier: EUPL-1.2

//! Play signals as evidence (#793): Schmieren, a withheld Schmier, a thrown
//! card and the Skat, judged by the card policy on hand-built positions.

mod common;

use common::*;
use skat_analysis::evidence::{
    DRUECKEN_MISMATCH, Evidence, Factor, PLAY_MISMATCH, PlaySignal, weight_of,
};
use skat_analysis::sampling::World;
use skat_core::{Action, Announcement, Game, GameType, PlayerView, RuleConfig, Seat};

/// Vorhand declares Grand after picking up and putting `skat` away; the
/// three cards of the first trick are played.
fn first_trick(skat: &str, trick: [&str; 3]) -> Game {
    let deal = deal(
        "CJ SJ HJ DJ C7 SA ST SK DA DT",
        "CA CT CK CQ C9 H7 H8 S7 S8 D7",
        "C8 HA HT HK HQ H9 S9 SQ D8 D9",
        "DK DQ",
    );
    let mut game = Game::from_deal(deal, RuleConfig::default());
    for action in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::TakeSkat,
        Action::Discard(cards(skat)),
        Action::Announce(Announcement::plain(GameType::Grand)),
    ] {
        game.apply(action).unwrap();
    }
    for card in trick {
        game.apply(Action::Play(c(card))).unwrap();
    }
    game
}

/// The real distribution of `game`, with `gain` and `loss` exchanged between
/// Hinterhand and Mittelhand.
fn swapped(game: &Game, gain: &str, loss: &str) -> World {
    let mut world = World::from_omniscient(&game.omniscient_view());
    for (seat, out, into) in [
        (Seat::Hinterhand, loss, gain),
        (Seat::Mittelhand, gain, loss),
    ] {
        let hand = &mut world.hands[seat.index()];
        assert!(hand.remove(c(out)), "{out}");
        hand.insert(c(into));
    }
    world
}

/// Which signal plays the evidence of `view` finds doubtful in `world`.
fn doubted(view: &PlayerView, world: &World) -> Vec<(Seat, PlaySignal)> {
    let evidence = Evidence::new(view);
    let mask = evidence.applied(world);
    (0..64)
        .filter(|&i| mask & (1 << i) != 0)
        .filter_map(|i| match Factor::from_index(i) {
            Factor::Play(p) => {
                let play = evidence.play(p);
                Some((play.seat, play.signal))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn feeding_the_partner_with_the_ten_makes_the_ace_less_likely() {
    // Vorhand leads Kreuz-Sieben, Mittelhand wins with the Ass, Hinterhand
    // has no Kreuz left to hold back and schmiert Herz-Zehn.
    let deal = deal(
        "CJ SJ HJ DJ C7 SA ST SK DA DT",
        "CA CT CK CQ C9 C8 H7 S7 S8 D7",
        "HA HT HK HQ H9 H8 S9 SQ D8 D9",
        "DK DQ",
    );
    let mut game = Game::from_deal(deal, RuleConfig::default());
    for action in [
        Action::Bid(18),
        Action::Hold,
        Action::Pass,
        Action::Pass,
        Action::Hand,
        Action::Announce(Announcement::plain(GameType::Grand)),
        Action::Play(c("C7")),
        Action::Play(c("CA")),
        Action::Play(c("HT")),
    ] {
        game.apply(action).unwrap();
    }
    let view = game.view(Seat::Mittelhand);
    // The real hand still holds Herz-Ass, which the policy would have fed.
    let with_ace = World::from_omniscient(&game.omniscient_view());
    assert!(with_ace.hands[Seat::Hinterhand.index()].contains(c("HA")));
    assert_eq!(
        doubted(&view, &with_ace),
        [(Seat::Hinterhand, PlaySignal::Schmier)]
    );
    // Without the Ace the Zehn is the natural card.
    let without = swapped(&game, "H7", "HA");
    assert_eq!(doubted(&view, &without), []);
    let evidence = Evidence::new(&view);
    // Against the bidding alone, only the world with the Ace loses weight.
    let bidding = Evidence::bidding_only(&view);
    assert_eq!(
        evidence.weight(&with_ace),
        bidding.weight(&with_ace) * PLAY_MISMATCH
    );
    assert_eq!(evidence.weight(&without), bidding.weight(&without));
}

#[test]
fn the_skat_is_read_like_the_discard_rule() {
    let game = first_trick("C7 SK", ["SA", "S7", "S9"]);
    let view = game.view(Seat::Mittelhand);
    let evidence = Evidence::new(&view);
    let real = World::from_omniscient(&game.omniscient_view());
    // Putting an Ace away instead is not what the rule does.
    let mut odd = real;
    let declarer = Seat::Vorhand.index();
    assert!(odd.hands[declarer].remove(c("DA")));
    odd.hands[declarer].insert(c("SK"));
    assert!(odd.skat.remove(c("SK")));
    odd.skat.insert(c("DA"));
    let bit = 1u64 << Factor::Druecken.index();
    assert_eq!(evidence.applied(&real) & bit, 0);
    assert_ne!(evidence.applied(&odd) & bit, 0);
    assert_eq!(weight_of(bit), DRUECKEN_MISMATCH);
    // The declarer's own view knows the Skat: nothing to read.
    let own = game.view(Seat::Vorhand);
    assert_eq!(own.own_skat, Some(cards("C7 SK")));
    assert_eq!(Evidence::new(&own).applied(&real) & bit, 0);
}
