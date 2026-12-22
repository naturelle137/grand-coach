// SPDX-License-Identifier: EUPL-1.2

//! A defender's lead names the highest unseen card of the suit and warns of a
//! fork (#759): handwritten deals, declarer in the middle or last.

mod common;

use common::{c, deal};
use skat_analysis::play::{PlayPlan, facts};
use skat_core::{Action, Announcement, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit};

/// `target` plays Hand Herz; Vorhand leads the first trick.
fn view(target: Seat, vh: &str, mh: &str, hh: &str, skat: &str) -> PlayerView {
    let mut game = Game::from_deal(deal(vh, mh, hh, skat), RuleConfig { kontra_re: false });
    while game.phase() != Phase::Spiel {
        let seat = game.current_seat().unwrap();
        let legal = game.legal_actions();
        let action = match game.phase() {
            Phase::Reizen if seat == target => legal
                .iter()
                .copied()
                .find(|a| matches!(a, Action::Bid(_) | Action::Hold))
                .unwrap(),
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => Action::Announce(Announcement::plain(GameType::Farbe(Suit::Herz))),
            _ => panic!("unexpected phase"),
        };
        game.apply(action).unwrap();
    }
    assert_eq!(game.current_seat(), Some(Seat::Vorhand));
    game.view(Seat::Vorhand)
}

const VH: &str = "C7 C8 S9 SK D7 D9 H7 H8 HK HQ";
const MH: &str = "CJ HJ HA HT SA ST DA DT SJ DJ";
const HH: &str = "CA CT CK CQ C9 S7 S8 SQ D8 DK";
const SKAT: &str = "DQ H9";

#[test]
fn lead_through_names_the_top_unseen_card_and_the_fork() {
    let v = view(Seat::Mittelhand, VH, MH, HH, SKAT);
    let f = facts(&v, c("C7")).unwrap();
    assert_eq!(f.plan, Some(PlayPlan::LeadThrough));
    assert_eq!(f.top_unseen, Some(c("CA")));
    // Pik: Ass and Zehn are not in the own hand.
    let fork = f.fork.expect("fork warning");
    assert_eq!(fork[0].rank(), skat_core::Rank::Ass);
    assert_eq!(fork[1].rank(), skat_core::Rank::Zehn);
    assert_eq!(fork[0].suit(), fork[1].suit());
    assert!(!v.hand.contains(fork[0]) && !v.hand.contains(fork[1]));
    assert_ne!(fork[0].suit(), Suit::Kreuz);
}

#[test]
fn the_short_way_names_the_top_card_but_no_fork() {
    let v = view(Seat::Hinterhand, VH, MH, HH, SKAT);
    let f = facts(&v, c("C7")).unwrap();
    assert_eq!(f.plan, Some(PlayPlan::LeadToPartner));
    assert_eq!(f.top_unseen, Some(c("CA")));
    assert_eq!(f.fork, None);
}

#[test]
fn no_fork_when_the_own_hand_holds_the_tens_or_asses() {
    let v = view(
        Seat::Mittelhand,
        "C7 C8 SA ST DA DT H7 H8 HK HQ",
        "CJ HJ HA HT S9 SK D7 D9 SJ DJ",
        "CA CT CK CQ C9 S7 S8 SQ D8 DK",
        SKAT,
    );
    let f = facts(&v, c("C7")).unwrap();
    assert_eq!(f.plan, Some(PlayPlan::LeadThrough));
    assert_eq!(f.fork, None);
}
