// SPDX-License-Identifier: EUPL-1.2

//! Exact partner Trumpf range for a leading defender (#595).
//!
//! Fixtures are worked out by hand from the deal and the play in the
//! comments. The slow test compares the function with plain code over every
//! hidden distribution consistent with the view of random late positions.

mod common;

use common::*;
use skat_analysis::mechanism::declarer_trumpf;
use skat_analysis::partner_trumpf::{PartnerTrumpf, partner_trumpf};
use skat_analysis::sampling::HiddenCards;
use skat_core::{
    Action, Announcement, Deal, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
};

const VH_AT_18: [Action; 4] = [Action::Bid(18), Action::Hold, Action::Pass, Action::Pass];

fn announce(game: GameType) -> Action {
    Action::Announce(Announcement::plain(game))
}

fn grand_hand() -> [Action; 2] {
    [Action::Hand, announce(GameType::Grand)]
}

/// VH declarer at 18, then `setup`, then the cards; Kontra/Re declined.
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

fn decline_kontra(g: &mut Game) {
    while let Some(a) = [Action::KeinKontra, Action::KeinRe]
        .into_iter()
        .find(|a| g.legal_actions().contains(a))
    {
        g.apply(a).unwrap();
    }
}

fn to_move(g: &Game) -> PlayerView {
    g.view(g.current_seat().expect("a decision"))
}

fn range(view: &PlayerView) -> (u8, u8) {
    let r = partner_trumpf(view).unwrap();
    assert_eq!(r.none, r.max == 0);
    assert_eq!(r.some, r.min >= 1);
    (r.min, r.max)
}

/// Grand Hand by VH, who holds no Herz; MH holds no Bube.
fn grand_deal() -> Deal {
    deal(
        "CJ SJ HJ DJ CA CT CK S7 DA DT",
        "SA ST HA HT HK D7 D8 C7 C8 C9",
        "SK SQ S9 S8 HQ H9 H8 H7 DK DQ",
        "CQ D9",
    )
}

#[test]
fn all_four_buben_unseen_may_be_anywhere() {
    // VH leads S7, MH wins with SA, HH follows SK. MH leads and sees no
    // Bube: all four may be with HH (9 cards), VH (9) or in the Skat (2).
    let view = to_move(&play(grand_deal(), &grand_hand(), &["S7", "SA", "SK"]));
    assert_eq!(view.seat, Seat::Mittelhand);
    assert_eq!(range(&view), (0, 4));
    let r = partner_trumpf(&view).unwrap();
    assert!(!r.none && !r.some);
    assert_eq!(declarer_trumpf(&view).map(|d| (d.min, d.max)), Some((0, 4)));
}

/// The boundary deal: MH holds SJ HJ DJ, so CJ is the only unseen Trumpf.
fn one_unseen(hh_has_cj: bool, skat_has_cj: bool) -> Deal {
    let (vh, hh, skat) = match (hh_has_cj, skat_has_cj) {
        (false, false) => (
            "CJ HA HT HK CA CT CK S7 DA DT",
            "SK SQ S9 S8 HQ H9 H8 H7 DK DQ",
            "CQ D9",
        ),
        (true, false) => (
            "HQ HA HT HK CA CT CK S7 DA DT",
            "SK SQ S9 S8 CJ H9 H8 H7 DK DQ",
            "CQ D9",
        ),
        _ => (
            "CQ HA HT HK CA CT CK S7 DA DT",
            "SK SQ S9 S8 HQ H9 H8 H7 DK DQ",
            "CJ D9",
        ),
    };
    deal(vh, "SA ST SJ HJ DJ D7 D8 C7 C8 C9", hh, skat)
}

#[test]
fn boundary_one_unseen_trumpf_may_be_with_partner_declarer_or_skat() {
    // CJ is the only unseen Trumpf. HH, VH or the Skat may hold it, so the
    // partner holds 0 or 1 and neither "none" nor "some" is proven, and the
    // declarer is bounded the same way.
    let plays = ["S7", "SA", "SK"];
    let views: Vec<PlayerView> = [(false, false), (true, false), (false, true)]
        .into_iter()
        .map(|(h, s)| to_move(&play(one_unseen(h, s), &grand_hand(), &plays)))
        .collect();
    // The three deals look the same to MH.
    assert_eq!(views[0], views[1]);
    assert_eq!(views[0], views[2]);
    assert_eq!(range(&views[0]), (0, 1));
    assert_eq!(
        declarer_trumpf(&views[0]).map(|d| (d.min, d.max)),
        Some((0, 1))
    );
    let r = partner_trumpf(&views[0]).unwrap();
    assert!(!r.none && !r.some);
}

#[test]
fn all_trumpf_accounted_for_proves_none() {
    // MH wins with CJ and leads SJ, VH cannot follow Trumpf. MH holds HJ DJ,
    // CJ SJ are played: no Trumpf is unseen, the partner holds none.
    let d = deal(
        "SA ST HA HT CA CT CK S7 DA DT",
        "CJ SJ HJ DJ HK D7 D8 C7 C8 C9",
        "SK SQ S9 S8 HQ H9 H8 H7 DK DQ",
        "CQ D9",
    );
    let view = to_move(&play(
        d,
        &grand_hand(),
        &["S7", "CJ", "SK", "SJ", "SQ", "SA"],
    ));
    assert_eq!(range(&view), (0, 0));
    assert!(partner_trumpf(&view).unwrap().none);
}

#[test]
fn proven_void_partner_and_unknown_skat() {
    // MH wins with CJ and leads SJ; HH cannot follow suit (SQ is a Pik,
    // the Bube SJ is Trumpf in Grand): HH is void of Trumpf. VH plays HJ.
    // DJ is the only unseen Bube: with VH or in the Skat, never with HH.
    let d = |vh: &str, skat: &str| {
        deal(
            vh,
            "CJ SJ HK D7 D8 C7 C8 C9 DA DT",
            "SK SQ S9 S8 HQ H9 H8 H7 DK DQ",
            skat,
        )
    };
    let setup = grand_hand();
    let plays = ["S7", "CJ", "SK", "SJ", "SQ", "HJ"];
    let a = to_move(&play(
        d("HJ DJ SA ST HA HT CA CT CK S7", "CQ D9"),
        &setup,
        &plays,
    ));
    let b = to_move(&play(
        d("HJ CQ SA ST HA HT CA CT CK S7", "DJ D9"),
        &setup,
        &plays,
    ));
    assert_eq!(a, b);
    assert_eq!(range(&a), (0, 0));
    assert_eq!(declarer_trumpf(&a).map(|d| (d.min, d.max)), Some((0, 1)));
}

#[test]
fn farbspiel_refuses_when_the_declarer_leads_again() {
    // Kreuz by VH: Trumpf are CJ SJ HJ DJ and the eight Kreuz. MH holds
    // C9 and HJ (2 Trumpf); VH leads... HH leads nothing: MH leads trick 2
    // after winning trick 1 with the highest Trumpf it plays.
    let d = deal(
        "CJ SJ DJ CA CT CK CQ SA SK HA",
        "C9 HJ HK HQ H9 DA DK DQ D7 D8",
        "ST S9 S8 S7 H8 H7 DT D9 C8 C7",
        "HT SQ",
    );
    // VH leads CJ, MH follows C9, HH holds C8 C7 and must follow.
    let view = to_move(&play(
        d,
        &[Action::Hand, announce(GameType::Farbe(Suit::Kreuz))],
        &["CJ", "C9", "C8"],
    ));
    // VH won: VH leads again, so MH is not on lead. Refused.
    assert_eq!(partner_trumpf(&view), None);
}

#[test]
fn refuses_other_roles_phases_and_games() {
    // Declarer on lead, before the first card.
    let g = play(grand_deal(), &grand_hand(), &[]);
    assert_eq!(partner_trumpf(&to_move(&g)), None);
    // Defender in the middle of a trick.
    let g = play(grand_deal(), &grand_hand(), &["S7"]);
    assert_eq!(partner_trumpf(&to_move(&g)), None);
    // Defender on lead, then Null and Ouvert on the same view.
    let view = to_move(&play(grand_deal(), &grand_hand(), &["S7", "SA", "SK"]));
    assert!(partner_trumpf(&view).is_some());
    let mut refused = view.clone();
    refused.contract.as_mut().unwrap().game = GameType::Null;
    assert_eq!(partner_trumpf(&refused), None);
    let mut refused = view.clone();
    refused.contract.as_mut().unwrap().ouvert = true;
    assert_eq!(partner_trumpf(&refused), None);
    // Outside card play.
    let mut refused = view.clone();
    refused.phase = Phase::Ansage;
    assert_eq!(partner_trumpf(&refused), None);
    // Without a contract.
    let mut refused = view;
    refused.contract = None;
    assert_eq!(partner_trumpf(&refused), None);
}

#[test]
fn refuses_ouvert_and_null_games() {
    let g = play(
        deal(
            "CJ SJ HJ DJ CA CT CK S7 DA DT",
            "HA HT HK D7 D8 C7 C8 C9 DK DQ",
            "SA ST SK SQ S9 S8 HQ H9 H8 H7",
            "CQ D9",
        ),
        &[
            Action::Hand,
            Action::Announce(Announcement {
                ouvert: true,
                schneider: true,
                schwarz: true,
                ..Announcement::plain(GameType::Grand)
            }),
        ],
        &["S7"],
    );
    assert_eq!(partner_trumpf(&to_move(&g)), None);
}

/// Random position after VH declares a Hand game of `seed`'s type, then
/// `cards` cards chosen by a fixed rule.
fn random_position(seed: u64, cards: usize) -> Option<Game> {
    let game_type = match seed % 3 {
        0 => GameType::Grand,
        1 => GameType::Farbe(Suit::ALL[(seed / 3 % 4) as usize]),
        _ => GameType::Farbe(Suit::Herz),
    };
    let mut g = Game::new(seed, RuleConfig::default());
    let mut played = 0;
    let mut step = seed;
    while played < cards {
        decline_kontra(&mut g);
        let action = match g.phase() {
            Phase::Reizen if g.bid() == 0 && g.legal_actions().contains(&Action::Bid(18)) => {
                Action::Bid(18)
            }
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            Phase::Ansage => announce(game_type),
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

#[test]
fn never_contradicts_the_declarer_range() {
    let mut checked = 0;
    for seed in 0..300 {
        for cards in [3, 6, 9, 12, 15, 18, 21, 24] {
            let Some(g) = random_position(seed, cards) else {
                continue;
            };
            let view = to_move(&g);
            let Some(PartnerTrumpf { min, max, .. }) = partner_trumpf(&view) else {
                assert!(
                    view.declarer == Some(view.seat) || !view.current_trick.is_empty(),
                    "seed {seed}, cards {cards}"
                );
                continue;
            };
            let d = declarer_trumpf(&view).expect("same refusal rules");
            let unseen = HiddenCards::from_view(&view).unwrap().unseen();
            let trumps = view.contract.unwrap().game.trumps();
            let unseen = (unseen & trumps).len() as u8;
            // Every distribution splits the unseen Trumpf over partner,
            // declarer and Skat, so each range leaves room for the other.
            assert!(min <= max && d.min <= d.max);
            assert!(min + d.min <= unseen, "seed {seed}, cards {cards}");
            assert!(max + d.min <= unseen, "seed {seed}, cards {cards}");
            assert!(min + d.max <= unseen, "seed {seed}, cards {cards}");
            checked += 1;
        }
    }
    assert!(checked > 50, "only {checked} positions checked");
}

#[test]
#[ignore = "slow: CI only (docs/testing.md)"]
fn matches_every_compatible_distribution() {
    let mut checked = 0;
    for seed in 0..400 {
        for cards in [3, 6, 9, 12, 15, 18, 21, 24] {
            let Some(g) = random_position(seed, cards) else {
                continue;
            };
            let view = to_move(&g);
            let got = partner_trumpf(&view);
            let Some(declarer) = view.declarer else {
                continue;
            };
            if got.is_none() {
                continue;
            }
            let hidden = HiddenCards::from_view(&view).unwrap();
            let Some(worlds) = hidden.enumerate(20_000) else {
                continue;
            };
            let partner = Seat::ALL
                .into_iter()
                .find(|&s| s != view.seat && s != declarer)
                .unwrap();
            let trumps = view.contract.unwrap().game.trumps();
            let counts = worlds
                .iter()
                .map(|w| (w.hands[partner.index()] & trumps).len() as u8);
            let (min, max) = (counts.clone().min().unwrap(), counts.max().unwrap());
            let result = got.unwrap();
            assert_eq!(
                (result.min, result.max, result.none, result.some),
                (min, max, max == 0, min >= 1),
                "seed {seed}, cards {cards}"
            );
            checked += 1;
        }
    }
    assert!(checked > 50, "only {checked} positions checked");
}
