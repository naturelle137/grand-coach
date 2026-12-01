// SPDX-License-Identifier: EUPL-1.2

//! What the last completed trick newly proves (`trick_news`).
//!
//! Fixtures are worked out by hand from the deal and the play.
//! `trick_news_matches_full_enumeration` compares the function with plain
//! code over every distribution of the hidden cards that fits the view, on
//! random late positions.

mod common;

use common::*;
use skat_analysis::trick_news::{TrickNews, TrumpfRange, trick_news};
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Follow, Game, GameType, Phase, PlayerView,
    RuleConfig, Seat, Suit,
};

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

fn range(min: u8, max: u8) -> TrumpfRange {
    TrumpfRange { min, max }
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

/// Grand where every Bube is VH's and everybody follows Herz.
fn grand_all_follow() -> Deal {
    deal(
        "CJ SJ HJ DJ HA CA CT SA ST DA",
        "HT HK HQ H9 C9 C8 S9 D9 D8 D7",
        "H8 H7 CK CQ C7 SK SQ S8 S7 DK",
        "DT DQ",
    )
}

#[test]
fn a_second_void_and_unchanged_trumps_after_trick_two() {
    // VH leads trick 3. Trick 2 (SK, D7, S7): MH showed no Pik. The Trumpf
    // C8 C7 are unseen both before and after: MH or the Skat hold them, HH
    // is void since trick 1.
    let g = play(kreuz_low(), &[Action::Hand, announce(KREUZ)], &KREUZ_PLAY);
    let news = trick_news(&g.view(Seat::Vorhand)).unwrap();
    assert_eq!(news.completed, 2);
    assert_eq!(news.new_voids, [None, Some(Follow::Farbe(Suit::Pik)), None]);
    let [mh, hh] = news.trumpf;
    assert_eq!(mh.seat, Seat::Mittelhand);
    assert_eq!((mh.before, mh.after), (range(0, 2), range(0, 2)));
    assert!(!mh.played_trumpf && !mh.changed());
    assert_eq!(hh.seat, Seat::Hinterhand);
    assert_eq!((hh.before, hh.after), (range(0, 0), range(0, 0)));
    assert!(!news.is_empty());
}

#[test]
fn a_trump_void_and_a_narrowed_range_after_trick_one() {
    // Trick 1: CJ, C9, D8. HH did not follow Trumpf. Before: C9 C8 C7 may be
    // in MH, HH or the Skat. After: C8 C7 only in MH or the Skat.
    let g = play(
        kreuz_low(),
        &[Action::Hand, announce(KREUZ)],
        &KREUZ_PLAY[..3],
    );
    let news = trick_news(&g.view(Seat::Vorhand)).unwrap();
    assert_eq!(news.completed, 1);
    assert_eq!(news.new_voids, [None, None, Some(Follow::Trumpf)]);
    let [mh, hh] = news.trumpf;
    assert_eq!((mh.before, mh.after), (range(0, 3), range(0, 2)));
    assert!(mh.played_trumpf);
    assert!(!mh.changed(), "playing a Trumpf alone is no news");
    assert_eq!((hh.before, hh.after), (range(0, 3), range(0, 0)));
    assert!(hh.changed());
}

#[test]
fn a_known_discard_decides() {
    // VH takes the Skat C8 C7 and discards it again: the two Trumpf are in
    // nobody's hand, so only C9 is unseen before trick 1.
    let setup = [
        Action::TakeSkat,
        Action::Discard(cards("C8 C7")),
        announce(KREUZ),
    ];
    let g = play(kreuz_low(), &setup, &KREUZ_PLAY[..3]);
    let news = trick_news(&g.view(Seat::Vorhand)).unwrap();
    let [mh, hh] = news.trumpf;
    assert_eq!((mh.before, mh.after), (range(0, 1), range(0, 0)));
    assert_eq!((hh.before, hh.after), (range(0, 1), range(0, 0)));
    assert_eq!(news.new_voids, [None, None, Some(Follow::Trumpf)]);
}

#[test]
fn a_trick_without_new_information_is_empty_not_refused() {
    // Trick 1: HA, HT, H8. Everybody follows and no Trumpf is unseen.
    let g = play(
        grand_all_follow(),
        &[Action::Hand, announce(GRAND)],
        &["HA", "HT", "H8"],
    );
    for seat in Seat::ALL {
        let news = trick_news(&g.view(seat)).expect("answered, not refused");
        assert!(news.is_empty(), "{seat:?}: {news:?}");
        assert_eq!(news.new_voids, [None; 3]);
        for shift in news.trumpf {
            assert_eq!(shift.before, shift.after);
        }
    }
}

#[test]
fn a_repeated_void_is_not_new() {
    // After trick 2 VH leads trick 3 and HH, void in Trumpf since trick 1,
    // is not reported again for trick 2 (it followed Pik).
    let g = play(kreuz_low(), &[Action::Hand, announce(KREUZ)], &KREUZ_PLAY);
    let news = trick_news(&g.view(Seat::Hinterhand)).unwrap();
    assert_eq!(news.new_voids[Seat::Hinterhand.index()], None);
    assert_eq!(news.trumpf[0].seat, Seat::Vorhand);
    assert_eq!(news.trumpf[1].seat, Seat::Mittelhand);
}

#[test]
fn the_answer_does_not_depend_on_the_hidden_deal() {
    let setup = [Action::Hand, announce(KREUZ)];
    for n in [3, 6] {
        let a = trick_news(&play(kreuz_low(), &setup, &KREUZ_PLAY[..n]).view(Seat::Vorhand));
        let b =
            trick_news(&play(kreuz_low_swapped(), &setup, &KREUZ_PLAY[..n]).view(Seat::Vorhand));
        assert!(a.is_some());
        assert_eq!(a, b);
    }
}

#[test]
fn refused_outside_a_lead_with_a_completed_trick() {
    let setup = [Action::Hand, announce(KREUZ)];
    // No completed trick, before and after the first card.
    for cards in [&KREUZ_PLAY[..0], &KREUZ_PLAY[..1]] {
        let g = play(kreuz_low(), &setup, cards);
        for seat in Seat::ALL {
            assert_eq!(trick_news(&g.view(seat)), None);
        }
    }
    // A card of the second trick is on the table.
    let g = play(kreuz_low(), &setup, &KREUZ_PLAY[..4]);
    assert_eq!(trick_news(&g.view(Seat::Mittelhand)), None);
    // Before card play.
    let g = Game::from_deal(kreuz_low(), RuleConfig::default());
    assert_eq!(trick_news(&g.view(Seat::Vorhand)), None);
    // Null.
    let g = play(
        grand_all_follow(),
        &[Action::Hand, announce(GameType::Null)],
        &["HA", "HT", "H8"],
    );
    assert_eq!(trick_news(&g.view(Seat::Vorhand)), None);
    // Ouvert.
    let ouvert = Announcement {
        game: GRAND,
        schneider: true,
        schwarz: true,
        ouvert: true,
    };
    let g = play(
        grand_all_follow(),
        &[Action::Hand, Action::Announce(ouvert)],
        &["HA", "HT", "H8"],
    );
    assert_eq!(trick_news(&g.view(Seat::Vorhand)), None);
    // Finished game: no seat to move.
    let mut g = Game::new(5, RuleConfig::default());
    while g.phase() != Phase::Beendet && g.phase() != Phase::Eingepasst {
        let legal = g.legal_actions();
        let a = legal
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Announce(_)))
            .unwrap_or(legal[0]);
        g.apply(a).unwrap();
    }
    assert_eq!(trick_news(&g.view(Seat::Vorhand)), None);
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
            Phase::SkatAufnahme if seed.is_multiple_of(2) => Action::Hand,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => {
                let legal = g.legal_actions();
                step = step.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                legal[(step >> 33) as usize % legal.len()]
            }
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

/// For each seat other than the viewer the fewest and most Trumpf over every
/// split of the hidden cards (two hands, plus a Skat of two unless the
/// viewer knows its discard) that respects the voids.
fn enumerate(view: &PlayerView, trumps: CardSet) -> [Option<TrumpfRange>; 3] {
    let mut seen = view.hand;
    seen |= view.own_skat.unwrap_or_default();
    for t in &view.tricks {
        for card in t.cards {
            seen.insert(card);
        }
    }
    let unseen: Vec<Card> = (CardSet::ALL - seen).iter().collect();
    let mut places: Vec<(Option<Seat>, usize)> = Seat::ALL
        .into_iter()
        .filter(|&s| s != view.seat)
        .map(|s| (Some(s), usize::from(view.hand_sizes[s.index()])))
        .collect();
    if view.own_skat.is_none() {
        places.push((None, 2));
    }
    struct Search {
        unseen: Vec<Card>,
        places: Vec<(Option<Seat>, usize)>,
        trumps: CardSet,
        voids: [CardSet; 3],
        held: [u8; 3],
        found: [Option<(u8, u8)>; 3],
        any: bool,
    }
    impl Search {
        fn go(&mut self, i: usize) {
            if i == self.unseen.len() {
                self.any = true;
                for s in 0..3 {
                    if self.places.iter().any(|p| p.0.map(Seat::index) == Some(s)) {
                        let n = self.held[s];
                        self.found[s] =
                            Some(self.found[s].map_or((n, n), |(a, b)| (a.min(n), b.max(n))));
                    }
                }
                return;
            }
            let card = self.unseen[i];
            for p in 0..self.places.len() {
                let (seat, left) = self.places[p];
                if left == 0 || seat.is_some_and(|s| self.voids[s.index()].contains(card)) {
                    continue;
                }
                self.places[p].1 -= 1;
                let trump = self.trumps.contains(card);
                if let (Some(s), true) = (seat, trump) {
                    self.held[s.index()] += 1;
                }
                self.go(i + 1);
                if let (Some(s), true) = (seat, trump) {
                    self.held[s.index()] -= 1;
                }
                self.places[p].1 += 1;
            }
        }
    }
    let mut search = Search {
        unseen,
        places,
        trumps,
        voids: view.proven_voids(),
        held: [0; 3],
        found: [None; 3],
        any: false,
    };
    search.go(0);
    assert!(search.any);
    search
        .found
        .map(|f| f.map(|(min, max)| TrumpfRange { min, max }))
}

fn compare(seeds: std::ops::Range<u64>, sizes: &[usize]) -> (usize, usize) {
    let games = [GRAND, KREUZ, GameType::Farbe(Suit::Herz)];
    let (mut with_void, mut empty) = (0, 0);
    for seed in seeds {
        for game in games {
            for &cards in sizes {
                let (Some(now), Some(then)) = (
                    random_position(seed, game, cards),
                    random_position(seed, game, cards - 3),
                ) else {
                    continue;
                };
                for seat in Seat::ALL {
                    let (view, prior) = (now.view(seat), then.view(seat));
                    let news: TrickNews = trick_news(&view).expect("answered");
                    let trumps = game.trumps();
                    let (after, before) = (enumerate(&view, trumps), enumerate(&prior, trumps));
                    let (void_now, void_then) = (view.proven_voids(), prior.proven_voids());
                    for shift in news.trumpf {
                        let i = shift.seat.index();
                        assert_eq!(Some(shift.after), after[i], "seed {seed} {game:?} {cards}");
                        assert_eq!(
                            Some(shift.before),
                            before[i],
                            "seed {seed} {game:?} {cards}"
                        );
                    }
                    for s in Seat::ALL {
                        let new = void_now[s.index()] - void_then[s.index()];
                        let expected = new.iter().next().map(|card| game.follow(card));
                        assert_eq!(news.new_voids[s.index()], expected);
                    }
                    with_void += usize::from(news.new_voids.iter().any(Option::is_some));
                    empty += usize::from(news.is_empty());
                }
            }
        }
    }
    (with_void, empty)
}

#[test]
fn trick_news_matches_full_enumeration() {
    let (with_void, empty) = compare(0..6, &[18, 21, 24]);
    assert!(with_void > 0 && empty > 0, "{with_void} {empty}");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn trick_news_matches_full_enumeration_on_many_positions() {
    let (with_void, empty) = compare(0..200, &[18, 21, 24]);
    assert!(with_void > 0 && empty > 0, "{with_void} {empty}");
}
