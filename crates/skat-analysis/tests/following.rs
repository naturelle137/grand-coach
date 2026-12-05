// SPDX-License-Identifier: EUPL-1.2

//! Who can still follow a side suit before the lead (`following::can_follow`,
//! `docs/analysis.md`).
//!
//! Expected statuses are worked out by hand from the deal and the play in the
//! comments. `can_follow_matches_an_exhaustive_reference` compares the
//! function with plain code over every hidden distribution consistent with
//! the view of many random legal positions.

mod common;

use common::*;
use skat_analysis::following::{Following, SuitFollowing, can_follow};
use skat_analysis::sampling::{HiddenCards, World};
use skat_core::{
    Action, Announcement, CardSet, Deal, Follow, Game, GameType, Phase, PlayerView, RuleConfig,
    Seat, Suit,
};

use Following::{Absent, Certain, Possible};

const VH_AT_18: [Action; 4] = [Action::Bid(18), Action::Hold, Action::Pass, Action::Pass];
const KREUZ: GameType = GameType::Farbe(Suit::Kreuz);
const GRAND: GameType = GameType::Grand;

fn announce(game: GameType) -> Action {
    Action::Announce(Announcement::plain(game))
}

fn decline_kontra(g: &mut Game) {
    loop {
        let legal = g.legal_actions();
        match [Action::KeinKontra, Action::KeinRe]
            .into_iter()
            .find(|a| legal.contains(a))
        {
            Some(a) => g.apply(a).unwrap(),
            None => return,
        };
    }
}

/// VH declarer at 18, then `setup`, then the cards.
fn play(deal: Deal, setup: &[Action], cards: &[&str]) -> Game {
    let mut g = Game::from_deal(deal, RuleConfig::default());
    let moves = setup
        .iter()
        .copied()
        .chain(cards.iter().map(|s| Action::Play(c(s))));
    for a in VH_AT_18.into_iter().chain(moves) {
        decline_kontra(&mut g);
        g.apply(a).unwrap_or_else(|e| panic!("{a:?}: {e:?}"));
    }
    decline_kontra(&mut g);
    g
}

fn to_move(g: &Game) -> PlayerView {
    g.view(g.current_seat().expect("a decision"))
}

fn statuses(view: &PlayerView, suit: Suit) -> [(Seat, Following); 2] {
    can_follow(view, suit).expect("answered").seats
}

/// Kreuz by VH; MH holds one Trumpf (C9) and no Pik, HH no Trumpf, the
/// Trumpf C8 C7 lie in the Skat.
fn kreuz_low() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ SA SK",
        "C9 HA HT HK HQ H9 DA DK DQ D7",
        "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        "C8 C7",
    )
}

/// The same view for VH with other concealed cards (see `mechanisms.rs`).
fn kreuz_low_swapped() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ SA SK",
        "C9 C8 C7 HA HT HK DA DK DQ D7",
        "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        "HQ H9",
    )
}

/// Trick 1: VH leads CJ, MH follows with C9, HH has no Trumpf (D8).
/// Trick 2: VH leads SK, MH has no Pik (D7), HH follows with S7.
const KREUZ_PLAY: [&str; 6] = ["CJ", "C9", "D8", "SK", "D7", "S7"];

/// Grand Hand by VH, who holds all Buben and CA CT CK CQ C9 C8; C7 lies in
/// the Skat. MH holds no Kreuz.
fn grand_c7_in_skat() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ C9 C8",
        "SA ST SK SQ S9 HA HT HK HQ H9",
        "S8 S7 H8 H7 DA DT DK DQ D9 D8",
        "C7 D7",
    )
}

/// The same with C7 in HH's hand (and D8 in the Skat).
fn grand_c7_with_hh() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ C9 C8",
        "SA ST SK SQ S9 HA HT HK HQ H9",
        "C7 S8 S7 H8 H7 DA DT DK DQ D9",
        "D8 D7",
    )
}

/// VH holds HA HT HK HQ H9 H8 H7 (every Herz but HJ), CJ CA CT; HJ is MH's.
fn herz_heavy() -> Deal {
    deal(
        "CJ CA CT HA HT HK HQ H9 H8 H7",
        "HJ SJ CK CQ C9 SA ST SK SQ S9",
        "DJ C8 C7 S8 S7 DA DT DK DQ D9",
        "D8 D7",
    )
}

#[test]
fn proven_void_and_counting_force_the_other_defender() {
    // Kreuz Hand by VH, KREUZ_PLAY, VH leads trick 3. Pik: own SA, played SK
    // S7, SJ is Trumpf -> unseen ST SQ S9 S8. MH showed no Pik (D7 on SK), so
    // the four lie with HH or in the two-card Skat: HH holds at least two.
    let g = play(kreuz_low(), &[Action::Hand, announce(KREUZ)], &KREUZ_PLAY);
    let view = to_move(&g);
    assert_eq!(view.seat, Seat::Vorhand);
    let got = can_follow(&view, Suit::Pik).unwrap();
    assert_eq!(
        got.seats,
        [(Seat::Mittelhand, Absent), (Seat::Hinterhand, Certain)]
    );
    assert_eq!(got.unseen, cards("ST SQ S9 S8"));
    assert_eq!(got.class, cards("SA ST SK SQ S9 S8 S7"));
    // Herz: none seen, unseen HA HT HK HQ H9 H8 H7. Unseen Trumpf are C8 C7
    // only, Karo DA DT DK DQ D9 (D8 D7 are played). MH has no Pik, so
    // without Herz it would need 8 cards from those 2 + 5: it holds a Herz in
    // every distribution. HH (no Trumpf) may hold Herz or not.
    assert_eq!(
        statuses(&view, Suit::Herz),
        [(Seat::Mittelhand, Certain), (Seat::Hinterhand, Possible)]
    );
    // Kreuz is the Trumpf class of this game: refused.
    assert_eq!(can_follow(&view, Suit::Kreuz), None);
}

#[test]
fn the_answer_does_not_depend_on_the_hidden_deal() {
    // The Skat holds C8 C7 or HQ H9, MH holds them or not: VH sees the same.
    let setup = [Action::Hand, announce(KREUZ)];
    let a = to_move(&play(kreuz_low(), &setup, &KREUZ_PLAY));
    let b = to_move(&play(kreuz_low_swapped(), &setup, &KREUZ_PLAY));
    assert_eq!(a.hand, b.hand);
    for suit in [Suit::Pik, Suit::Herz, Suit::Karo] {
        assert_eq!(can_follow(&a, suit), can_follow(&b, suit), "{suit:?}");
    }
}

#[test]
fn one_unseen_card_that_may_lie_in_the_skat() {
    // Grand Hand, VH leads trick 1: own C A T K Q 9 8, so C7 is the only
    // unseen Kreuz. Either defender or the unknown Skat may hold it.
    let g = play(grand_c7_in_skat(), &[Action::Hand, announce(GRAND)], &[]);
    let view = to_move(&g);
    let got = can_follow(&view, Suit::Kreuz).unwrap();
    assert_eq!(got.unseen, cards("C7"));
    assert_eq!(
        got.seats,
        [(Seat::Mittelhand, Possible), (Seat::Hinterhand, Possible)]
    );
}

#[test]
fn a_seat_that_did_not_follow_is_absent_and_the_card_is_in_the_skat() {
    // Trick 1: VH CA, MH S9 (no Kreuz), HH D8 (no Kreuz). C7 is unseen and
    // neither defender can hold it: it lies in the Skat.
    let g = play(
        grand_c7_in_skat(),
        &[Action::Hand, announce(GRAND)],
        &["CA", "S9", "D8"],
    );
    let view = to_move(&g);
    let got = can_follow(&view, Suit::Kreuz).unwrap();
    assert_eq!(got.unseen, cards("C7"));
    assert_eq!(
        got.seats,
        [(Seat::Mittelhand, Absent), (Seat::Hinterhand, Absent)]
    );
    // Pik after S9: both defenders may still hold some.
    assert_eq!(
        statuses(&view, Suit::Pik),
        [(Seat::Mittelhand, Possible), (Seat::Hinterhand, Possible)]
    );
}

#[test]
fn a_suit_exhausted_by_own_and_played_cards_is_absent_everywhere() {
    // Trick 1: VH CA, MH S9 (void), HH must follow with C7. All seven Kreuz
    // are now own or played.
    let g = play(
        grand_c7_with_hh(),
        &[Action::Hand, announce(GRAND)],
        &["CA", "S9", "C7"],
    );
    let view = to_move(&g);
    let got = can_follow(&view, Suit::Kreuz).unwrap();
    assert_eq!(got.unseen, CardSet::EMPTY);
    assert_eq!(
        got.seats,
        [(Seat::Mittelhand, Absent), (Seat::Hinterhand, Absent)]
    );
}

#[test]
fn a_bube_follows_its_game_class() {
    // VH holds every Herz but HJ. In a Kreuz game HJ is Trumpf, not Herz:
    // nobody can follow Herz although HJ is unseen. In Null the Bube is a
    // Herz card, and may lie with either defender or in the Skat.
    let setup = [Action::Hand, announce(KREUZ)];
    let view = to_move(&play(herz_heavy(), &setup, &[]));
    let got = can_follow(&view, Suit::Herz).unwrap();
    assert_eq!(got.class, cards("HA HT HK HQ H9 H8 H7"));
    assert_eq!(got.unseen, CardSet::EMPTY);
    assert_eq!(
        got.seats,
        [(Seat::Mittelhand, Absent), (Seat::Hinterhand, Absent)]
    );
    let view = to_move(&play(
        herz_heavy(),
        &[Action::Hand, announce(GameType::Null)],
        &[],
    ));
    let got = can_follow(&view, Suit::Herz).unwrap();
    assert_eq!(got.class.len(), 8);
    assert_eq!(got.unseen, cards("HJ"));
    assert_eq!(
        got.seats,
        [(Seat::Mittelhand, Possible), (Seat::Hinterhand, Possible)]
    );
    // Every suit is a side suit in Null, Kreuz included.
    assert!(can_follow(&view, Suit::Kreuz).is_some());
}

#[test]
fn refused_outside_the_lead_and_for_ouvert() {
    let setup = [Action::Hand, announce(GRAND)];
    let g = play(grand_c7_in_skat(), &setup, &["CA"]);
    // MH to play second: a card is on the table.
    assert_eq!(can_follow(&to_move(&g), Suit::Pik), None);
    // A defender not to move.
    let g = play(grand_c7_in_skat(), &setup, &[]);
    assert_eq!(can_follow(&g.view(Seat::Mittelhand), Suit::Pik), None);
    // Before card play.
    let g = Game::from_deal(grand_c7_in_skat(), RuleConfig::default());
    assert_eq!(can_follow(&g.view(Seat::Vorhand), Suit::Pik), None);
    // Ouvert.
    let ouvert = Announcement {
        game: GRAND,
        schneider: true,
        schwarz: true,
        ouvert: true,
    };
    let g = play(
        grand_c7_in_skat(),
        &[Action::Hand, Action::Announce(ouvert)],
        &[],
    );
    assert_eq!(can_follow(&to_move(&g), Suit::Pik), None);
}

// --- Exhaustive reference ------------------------------------------------

/// A seeded random game announced as `game` by MH (Hand) and played with
/// random legal cards until `cards` have been played (a multiple of three, so
/// the next player leads).
fn random_position(seed: u64, game: GameType, cards: usize) -> Option<Game> {
    let mut g = Game::new(seed, RuleConfig::default());
    let mut played = 0;
    let mut step = seed;
    while played < cards {
        decline_kontra(&mut g);
        let action = match g.phase() {
            Phase::Reizen if g.bid() == 0 && g.legal_actions().contains(&Action::Bid(23)) => {
                Action::Bid(23)
            }
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => announce(game),
            Phase::Spiel => {
                let legal = g.legal_actions();
                step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                played += 1;
                legal[(step >> 33) as usize % legal.len()]
            }
            _ => return None,
        };
        g.apply(action).ok()?;
    }
    decline_kontra(&mut g);
    (g.phase() == Phase::Spiel).then_some(g)
}

/// The specification in plain code over every consistent distribution.
fn reference(view: &PlayerView, class: CardSet, worlds: &[World]) -> [Following; 2] {
    [1, 2].map(|i| {
        let seat = Seat::from_index(view.seat.index() + i);
        let n = worlds
            .iter()
            .filter(|w| !(w.hands[seat.index()] & class).is_empty())
            .count();
        match n {
            0 => Absent,
            n if n == worlds.len() => Certain,
            _ => Possible,
        }
    })
}

fn compare(seeds: std::ops::Range<u64>) -> [usize; 3] {
    let games = [GameType::Null, GRAND, KREUZ, GameType::Farbe(Suit::Herz)];
    let mut found = [0usize; 3];
    for seed in seeds {
        for game in games {
            for cards in [0, 3, 6, 9, 12, 15, 18, 21, 24, 27] {
                let Some(g) = random_position(seed, game, cards) else {
                    continue;
                };
                let view = to_move(&g);
                let Ok(hidden) = HiddenCards::from_view(&view) else {
                    panic!("seed {seed}: inconsistent view");
                };
                let Some(worlds) = hidden.enumerate(20_000) else {
                    continue;
                };
                for suit in Suit::ALL {
                    let class = game.cards_of(Follow::Farbe(suit));
                    let got = can_follow(&view, suit);
                    if class.is_empty() {
                        assert_eq!(got, None);
                        continue;
                    }
                    let got: SuitFollowing = got.expect("answered");
                    let expected = reference(&view, class, &worlds);
                    assert_eq!(
                        got.seats.map(|s| s.1),
                        expected,
                        "seed {seed}, {game:?}, {cards} cards, {suit:?}"
                    );
                    for s in expected {
                        found[s as usize] += 1;
                    }
                }
            }
        }
    }
    found
}

#[test]
fn can_follow_matches_an_exhaustive_reference() {
    let found = compare(0..10);
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn can_follow_matches_an_exhaustive_reference_on_many_positions() {
    let found = compare(0..400);
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}
