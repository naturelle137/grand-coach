// SPDX-License-Identifier: EUPL-1.2

//! The ordering of equally good cards (#862) on one fixed Grand Hand of
//! Vorhand: each principle, who can still win a trick, and the finer result.

use skat_analysis::equal_order::{
    FINER_AUGEN, Principle, Reach, expected_augen, finer_equals, follows, habit, order, reach,
};
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Game, GameType, Phase, PlayerView, Rank, RuleConfig,
    Seat, Suit,
};

fn c(suit: Suit, rank: Rank) -> Card {
    Card::new(suit, rank)
}

fn kreuz(r: Rank) -> Card {
    c(Suit::Kreuz, r)
}
fn pik(r: Rank) -> Card {
    c(Suit::Pik, r)
}
fn herz(r: Rank) -> Card {
    c(Suit::Herz, r)
}
fn karo(r: Rank) -> Card {
    c(Suit::Karo, r)
}

/// Vorhand declares Grand Hand; `plays` are then made in turn.
fn position(plays: &[Card]) -> PlayerView {
    use Rank::{Acht, Ass, Bube, Dame, Koenig, Neun, Sieben, Zehn};
    let set = |cards: &[Card]| cards.iter().copied().collect::<CardSet>();
    let vorhand = set(&[
        kreuz(Bube),
        pik(Bube),
        herz(Ass),
        herz(Koenig),
        karo(Koenig),
        karo(Zehn),
        karo(Acht),
        pik(Ass),
        pik(Zehn),
        kreuz(Dame),
    ]);
    let mittelhand = set(&[
        herz(Bube),
        karo(Bube),
        karo(Ass),
        karo(Dame),
        karo(Neun),
        kreuz(Koenig),
        kreuz(Neun),
        kreuz(Acht),
        pik(Koenig),
        pik(Dame),
    ]);
    let hinterhand = set(&[
        kreuz(Ass),
        kreuz(Zehn),
        kreuz(Sieben),
        herz(Zehn),
        herz(Dame),
        herz(Neun),
        herz(Acht),
        herz(Sieben),
        pik(Neun),
        pik(Acht),
    ]);
    let deal = Deal::new(
        [vorhand, mittelhand, hinterhand],
        set(&[pik(Sieben), karo(Sieben)]),
    )
    .expect("a full deal");
    let mut game = Game::from_deal(deal, RuleConfig { kontra_re: false });
    while game.phase() != Phase::Spiel {
        let legal = game.legal_actions();
        let action = match game.phase() {
            Phase::Reizen if game.current_seat() == Some(Seat::Vorhand) => *legal
                .iter()
                .find(|a| matches!(a, Action::Bid(18) | Action::Hold))
                .expect("Vorhand bids"),
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme => Action::Hand,
            _ => Action::Announce(Announcement::plain(GameType::Grand)),
        };
        game.apply(action).expect("legal");
    }
    for &card in plays {
        game.apply(Action::Play(card)).expect("legal card");
    }
    game.view(game.current_seat().expect("running"))
}

fn first(view: &PlayerView, cards: &[Card]) -> (Card, Option<Principle>) {
    let o = order(view, cards);
    (o.cards[0], o.principle)
}

#[test]
fn a_lost_trick_gets_the_fewest_augen() {
    let view = position(&[herz(Rank::Ass), kreuz(Rank::Acht)]);
    let (dame, neun) = (herz(Rank::Dame), herz(Rank::Neun));
    assert!(reach(&view, dame).unwrap().lost());
    assert_eq!(
        first(&view, &[dame, neun]),
        (neun, Some(Principle::FewestIntoLostTrick))
    );
    assert_eq!(follows(&view, neun), Some(Principle::FewestIntoLostTrick));
    assert_eq!(follows(&view, dame), None);
}

#[test]
fn the_partners_sure_trick_gets_the_augen_but_the_ass_stays() {
    let view = position(&[karo(Rank::Koenig), karo(Rank::Ass)]);
    let (ass, ten, low) = (kreuz(Rank::Ass), kreuz(Rank::Zehn), herz(Rank::Sieben));
    assert_eq!(
        reach(&view, low),
        Some(Reach {
            card: false,
            partner: true,
            opponent: false
        })
    );
    assert_eq!(
        first(&view, &[ass, ten, low]),
        (ten, Some(Principle::KeepAce))
    );
    assert_eq!(
        first(&view, &[low, ten]),
        (ten, Some(Principle::MostIntoPartnerTrick))
    );
}

#[test]
fn only_the_partner_can_still_win_the_second_card() {
    let view = position(&[karo(Rank::Koenig)]);
    let r = reach(&view, karo(Rank::Neun)).unwrap();
    assert!(!r.card && r.partner && r.opponent, "{r:?}");
    assert!(reach(&view, karo(Rank::Ass)).unwrap().card);
}

#[test]
fn a_defender_leads_no_trumpf_and_a_long_suit_to_the_partner() {
    let view = position(&[herz(Rank::Ass), herz(Rank::Bube), herz(Rank::Sieben)]);
    assert_eq!(view.seat, Seat::Mittelhand);
    let (bube, pik_dame, kreuz_neun) = (karo(Rank::Bube), pik(Rank::Dame), kreuz(Rank::Neun));
    assert_eq!(
        first(&view, &[bube, pik_dame]),
        (pik_dame, Some(Principle::NoTrumpLead))
    );
    assert_eq!(
        first(&view, &[pik(Rank::Koenig), kreuz(Rank::Koenig)]),
        (kreuz(Rank::Koenig), Some(Principle::LongToPartner))
    );
    assert_eq!(order(&view, &[bube, pik_dame, kreuz_neun]).cards[2], bube);
}

#[test]
fn a_defender_leads_a_short_suit_through_the_declarer() {
    let view = position(&[herz(Rank::Koenig), kreuz(Rank::Acht), herz(Rank::Zehn)]);
    assert_eq!(view.seat, Seat::Hinterhand);
    assert_eq!(
        first(&view, &[herz(Rank::Neun), pik(Rank::Neun)]),
        (pik(Rank::Neun), Some(Principle::ShortThroughDeclarer))
    );
}

#[test]
fn from_equals_the_lowest_and_a_side_card_before_a_trumpf() {
    let view = position(&[]);
    let (ten, eight) = (karo(Rank::Zehn), karo(Rank::Acht));
    assert_eq!(
        first(&view, &[ten, eight]),
        (eight, Some(Principle::LowFromEquals))
    );
    assert_eq!(habit(&view, &[ten, pik(Rank::Bube), eight]), eight);
    let one = order(&view, &[ten]);
    assert_eq!((one.cards, one.principle), (vec![ten], None));
}

#[test]
fn the_finer_result_keeps_only_cards_near_the_best() {
    let (a, b, d) = (karo(Rank::Ass), karo(Rank::Zehn), karo(Rank::Acht));
    let augen = [(a, 60.0), (b, 60.0 - FINER_AUGEN), (d, 55.0)];
    assert_eq!(finer_equals(&[a, b, d], &augen), vec![a, b]);
    assert_eq!(finer_equals(&[a, b, d], &[]), vec![a, b, d]);
}

#[test]
fn expected_augen_are_those_of_the_viewing_party_and_repeatable() {
    // Last to a lost trick: every Augen given away is missing at the end.
    let view = position(&[herz(Rank::Ass), kreuz(Rank::Acht)]);
    let cards = [herz(Rank::Zehn), herz(Rank::Neun), herz(Rank::Acht)];
    let run = || expected_augen(&view, &cards, None, 8, 3, 100_000_000, None).unwrap();
    let augen = run();
    assert_eq!(augen, run());
    assert!(augen[1].1 > augen[0].1, "{augen:?}");
    // Neun and Acht touch and count the same.
    assert_eq!(augen[1].1, augen[2].1);
    assert!(augen.iter().all(|&(_, a)| (0.0..=120.0).contains(&a)));
}
