// SPDX-License-Identifier: EUPL-1.2

//! What every seat can prove about a side suit from public cards
//! (`public_reading`, `docs/analysis.md`).
//!
//! Fixtures are worked out by hand from the deal and the play.
//! `public_reading_matches_full_enumeration` compares the functions with
//! plain code over every distribution of the unplayed cards that fits the
//! public facts, on random late positions.

mod common;

use common::*;
use skat_analysis::public_reading::{Following, public_following, sharpened_by_own_cards};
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

/// Kreuz Hand by VH; MH holds one Trumpf (C9) and no Pik, HH no Trumpf.
fn kreuz_low() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ SA SK",
        "C9 HA HT HK HQ H9 DA DK DQ D7",
        "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        "C8 C7",
    )
}

/// The same public play with other concealed cards.
fn kreuz_low_swapped() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ SA SK",
        "C9 C8 C7 HA HT HK DA DK DQ D7",
        "ST SQ S9 S8 S7 H8 H7 DT D9 D8",
        "HQ H9",
    )
}

/// Trick 1: CJ, C9, D8 (HH has no Trumpf). Trick 2: SK, D7 (MH has no Pik),
/// S7.
const KREUZ_PLAY: [&str; 6] = ["CJ", "C9", "D8", "SK", "D7", "S7"];

fn grand_c7_in_skat() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK CQ C9 C8",
        "SA ST SK SQ S9 HA HT HK HQ H9",
        "S8 S7 H8 H7 DA DT DK DQ D9 D8",
        "C7 D7",
    )
}

fn views(g: &Game) -> [PlayerView; 3] {
    Seat::ALL.map(|s| g.view(s))
}

#[test]
fn a_public_void_and_counting_settle_pik_for_every_seat() {
    // After KREUZ_PLAY VH leads trick 3. Pik played: SK S7 (SJ is Trumpf);
    // unplayed SA ST SQ S9 S8. MH showed no Pik, so MH is Absent for every
    // seat; the other seats are read from public counting only.
    let g = play(kreuz_low(), &[Action::Hand, announce(KREUZ)], &KREUZ_PLAY);
    let v = views(&g);
    let reading = public_following(&v[0], Suit::Pik).unwrap();
    assert_eq!(reading.class, cards("SA ST SK SQ S9 S8 S7"));
    assert_eq!(reading.unplayed, cards("SA ST SQ S9 S8"));
    assert_eq!(reading.seats[Seat::Mittelhand.index()], Absent);
    // Same answer from every seat.
    for view in &v {
        assert_eq!(public_following(view, Suit::Pik), Some(reading));
    }
    // Kreuz is Trumpf here: refused.
    assert_eq!(public_following(&v[0], Suit::Kreuz), None);
}

#[test]
fn own_cards_sharpen_what_the_public_leaves_open() {
    // The same position: VH knows SA is its own, so VH is Certain for Pik
    // and HH Certain by counting from VH's view; publicly less is settled.
    let g = play(kreuz_low(), &[Action::Hand, announce(KREUZ)], &KREUZ_PLAY);
    let v = views(&g);
    let public = public_following(&v[0], Suit::Pik).unwrap();
    let s = sharpened_by_own_cards(&v[0], Suit::Pik).unwrap();
    assert_eq!(s.private[0], Certain);
    assert_ne!(public.seats[0], Certain);
    assert!(s.sharpened[0]);
    // Whatever is sharpened differs, the rest is equal.
    for i in 0..3 {
        assert_eq!(s.sharpened[i], s.private[i] != public.seats[i]);
    }
}

#[test]
fn the_answer_does_not_depend_on_the_hidden_deal() {
    let setup = [Action::Hand, announce(KREUZ)];
    let a = views(&play(kreuz_low(), &setup, &KREUZ_PLAY));
    let b = views(&play(kreuz_low_swapped(), &setup, &KREUZ_PLAY));
    for suit in [Suit::Pik, Suit::Herz, Suit::Karo] {
        let expected = public_following(&a[0], suit);
        assert!(expected.is_some());
        for view in a.iter().chain(&b) {
            assert_eq!(public_following(view, suit), expected, "{suit:?}");
        }
    }
}

#[test]
fn a_card_that_may_lie_in_the_skat_is_possible_for_all_seats() {
    // Grand Hand, trick 1 not yet played: nothing is public but the sizes, so
    // every seat may hold Kreuz, and nobody certainly does.
    let g = play(grand_c7_in_skat(), &[Action::Hand, announce(GRAND)], &[]);
    let reading = public_following(&g.view(Seat::Mittelhand), Suit::Kreuz).unwrap();
    assert_eq!(reading.seats, [Possible; 3]);
    assert_eq!(reading.unplayed, reading.class);
}

#[test]
fn seats_that_did_not_follow_are_absent() {
    // Trick 1: VH CA, MH S9 (no Kreuz), HH D8 (no Kreuz): both defenders are
    // void. Six Kreuz are unplayed and only VH (9 cards) and the two-card
    // Skat can hold them, so VH holds at least four: Certain, publicly.
    let g = play(
        grand_c7_in_skat(),
        &[Action::Hand, announce(GRAND)],
        &["CA", "S9", "D8"],
    );
    let reading = public_following(&g.view(Seat::Hinterhand), Suit::Kreuz).unwrap();
    assert_eq!(reading.seats, [Certain, Absent, Absent]);
    // The own hand adds nothing here.
    let s = sharpened_by_own_cards(&g.view(Seat::Vorhand), Suit::Kreuz).unwrap();
    assert_eq!(s.private, reading.seats);
    assert_eq!(s.sharpened, [false; 3]);
}

#[test]
fn refused_outside_a_lead_for_null_and_ouvert() {
    let setup = [Action::Hand, announce(GRAND)];
    // A card is on the table.
    let g = play(grand_c7_in_skat(), &setup, &["CA"]);
    assert_eq!(public_following(&g.view(Seat::Mittelhand), Suit::Pik), None);
    assert_eq!(
        sharpened_by_own_cards(&g.view(Seat::Vorhand), Suit::Pik),
        None
    );
    // Before card play.
    let g = Game::from_deal(grand_c7_in_skat(), RuleConfig::default());
    assert_eq!(public_following(&g.view(Seat::Vorhand), Suit::Pik), None);
    // Null.
    let g = play(
        grand_c7_in_skat(),
        &[Action::Hand, announce(GameType::Null)],
        &[],
    );
    assert_eq!(public_following(&g.view(Seat::Vorhand), Suit::Pik), None);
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
    assert_eq!(public_following(&g.view(Seat::Vorhand), Suit::Pik), None);
}

// --- Full enumeration ----------------------------------------------------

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

/// Every split of `cards` into hands of the given sizes plus a Skat of two,
/// respecting the voids: for each seat whether some / all of the splits give
/// it a card of `class`.
fn enumerate(view: &PlayerView, class: CardSet) -> [Following; 3] {
    let mut played = CardSet::EMPTY;
    for t in &view.tricks {
        for card in t.cards {
            played.insert(card);
        }
    }
    let unseen: Vec<_> = (CardSet::ALL - played).iter().collect();
    struct Search {
        unseen: Vec<skat_core::Card>,
        sizes: [usize; 4],
        hands: [CardSet; 4],
        voids: [CardSet; 3],
        class: CardSet,
        count: usize,
        with: [usize; 3],
    }
    impl Search {
        fn go(&mut self, i: usize) {
            if i == self.unseen.len() {
                self.count += 1;
                for s in 0..3 {
                    if !(self.hands[s] & self.class).is_empty() {
                        self.with[s] += 1;
                    }
                }
                return;
            }
            let card = self.unseen[i];
            for p in 0..4 {
                if self.sizes[p] == 0 || (p < 3 && self.voids[p].contains(card)) {
                    continue;
                }
                self.sizes[p] -= 1;
                self.hands[p].insert(card);
                self.go(i + 1);
                self.hands[p].remove(card);
                self.sizes[p] += 1;
            }
        }
    }
    let mut search = Search {
        unseen,
        sizes: [
            usize::from(view.hand_sizes[0]),
            usize::from(view.hand_sizes[1]),
            usize::from(view.hand_sizes[2]),
            2,
        ],
        hands: [CardSet::EMPTY; 4],
        voids: view.proven_voids(),
        class,
        count: 0,
        with: [0; 3],
    };
    search.go(0);
    let (count, with) = (search.count, search.with);
    assert!(count > 0);
    with.map(|n| match n {
        0 => Absent,
        n if n == count => Certain,
        _ => Possible,
    })
}

fn compare(seeds: std::ops::Range<u64>, sizes: &[usize]) -> [usize; 3] {
    let games = [GRAND, KREUZ, GameType::Farbe(Suit::Herz)];
    let mut found = [0usize; 3];
    for seed in seeds {
        for game in games {
            for &cards in sizes {
                let Some(g) = random_position(seed, game, cards) else {
                    continue;
                };
                let all = views(&g);
                for suit in Suit::ALL {
                    let class = game.cards_of(Follow::Farbe(suit));
                    let reading = public_following(&all[0], suit);
                    if class.is_empty() {
                        assert_eq!(reading, None);
                        continue;
                    }
                    let reading = reading.expect("answered");
                    let expected = enumerate(&all[0], class);
                    assert_eq!(
                        reading.seats, expected,
                        "seed {seed}, {game:?}, {cards} cards, {suit:?}"
                    );
                    for view in &all {
                        assert_eq!(public_following(view, suit), Some(reading));
                        let s = sharpened_by_own_cards(view, suit).expect("answered");
                        for i in 0..3 {
                            assert_eq!(s.sharpened[i], s.private[i] != reading.seats[i]);
                        }
                        // Sharper answers never contradict the public ones.
                        for i in 0..3 {
                            if reading.seats[i] != Possible {
                                assert_eq!(s.private[i], reading.seats[i]);
                            }
                        }
                    }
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
fn public_reading_matches_full_enumeration() {
    let found = compare(0..6, &[21, 24, 27]);
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn public_reading_matches_full_enumeration_on_many_positions() {
    let found = compare(0..200, &[21, 24, 27]);
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}
