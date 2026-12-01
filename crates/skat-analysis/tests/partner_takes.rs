// SPDX-License-Identifier: EUPL-1.2

//! Exact question whether the partner can take a defender lead.

mod common;

use common::{c, deal};
use skat_analysis::{
    Knowledge,
    partner_takes::{PartnerTakes, partner_takes},
};
use skat_core::{
    Action, Announcement, Card, CardSet, Game, GameType, Phase, PlayerView, RuleConfig, Seat, Suit,
    trick_winner,
};

fn game(seed: u64, kind: GameType, hand: bool, plays: usize) -> Game {
    let mut game = Game::new(seed, RuleConfig::default());
    let mut played = 0;
    while game.phase() != Phase::Spiel || played < plays {
        let legal = game.legal_actions();
        let action = match game.phase() {
            Phase::Reizen if game.current_seat() == Some(Seat::Vorhand) => legal
                .iter()
                .copied()
                .find(|a| *a == Action::Bid(18))
                .unwrap_or(Action::Hold),
            Phase::Reizen => Action::Pass,
            Phase::SkatAufnahme if hand => Action::Hand,
            Phase::SkatAufnahme => Action::TakeSkat,
            Phase::Druecken => {
                Action::Discard(game.view(Seat::Vorhand).hand.iter().take(2).collect())
            }
            Phase::Ansage => Action::Announce(Announcement::plain(kind)),
            Phase::Spiel => {
                let a = *legal
                    .iter()
                    .find(|a| matches!(a, Action::Play(_)))
                    .unwrap_or(&legal[0]);
                if matches!(a, Action::Play(_)) {
                    played += 1;
                }
                a
            }
            _ => panic!("game ended early"),
        };
        game.apply(action).unwrap();
    }
    game
}

// Reference: enumerate every distribution of the unseen cards over the two
/// other hands and the unknown Skat, then every legal pair of plays.
fn enumerate(view: &PlayerView, lead: Card) -> (bool, bool) {
    let game = view.contract.unwrap().game;
    let declarer = view.declarer.unwrap();
    let k = Knowledge::from_view(view);
    let cards: Vec<Card> = k.unseen().iter().collect();
    let seats: Vec<Seat> = Seat::ALL.into_iter().filter(|s| *s != view.seat).collect();
    let class = game.cards_of(game.follow(lead));
    let mut caps = [
        view.hand_sizes[seats[0].index()],
        view.hand_sizes[seats[1].index()],
        if view.own_skat.is_some() { 0 } else { 2 },
    ];
    let mut hands = [CardSet::EMPTY; 3];
    let mut out = (false, false);
    #[allow(clippy::too_many_arguments)]
    fn walk(
        cards: &[Card],
        k: &Knowledge,
        seats: &[Seat],
        caps: &mut [u8; 3],
        hands: &mut [CardSet; 3],
        ctx: (&PlayerView, GameType, Seat, Card, CardSet),
        out: &mut (bool, bool),
    ) {
        let Some((&card, rest)) = cards.split_first() else {
            if caps == &[0, 0, 0] {
                judge(seats, hands, ctx, out);
            }
            return;
        };
        for place in 0..3 {
            if caps[place] == 0 || (place < 2 && k.voids[seats[place].index()].contains(card)) {
                continue;
            }
            caps[place] -= 1;
            hands[place].insert(card);
            walk(rest, k, seats, caps, hands, ctx, out);
            hands[place].remove(card);
            caps[place] += 1;
        }
    }
    fn judge(
        seats: &[Seat],
        hands: &[CardSet; 3],
        (view, game, declarer, lead, class): (&PlayerView, GameType, Seat, Card, CardSet),
        out: &mut (bool, bool),
    ) {
        let legal = |hand: CardSet| -> Vec<Card> {
            let follow = hand & class;
            if follow.is_empty() {
                hand.iter().collect()
            } else {
                follow.iter().collect()
            }
        };
        let hand_of = |seat: Seat| hands[seats.iter().position(|s| *s == seat).unwrap()];
        let order = [
            Seat::from_index(view.seat.index() + 1),
            Seat::from_index(view.seat.index() + 2),
        ];
        for x in legal(hand_of(order[0])) {
            for y in legal(hand_of(order[1])) {
                let w = trick_winner(game, [lead, x, y]);
                // Index 0 is the leader, who is no partner.
                if w > 0 && order[w - 1] != declarer {
                    out.0 = true;
                } else {
                    out.1 = true;
                }
            }
        }
    }
    walk(
        &cards,
        &k,
        &seats,
        &mut caps,
        &mut hands,
        (view, game, declarer, lead, class),
        &mut out,
    );
    out
}

fn expected(view: &PlayerView, lead: Card) -> PartnerTakes {
    match enumerate(view, lead) {
        (true, true) => PartnerTakes::Possible,
        (true, false) => PartnerTakes::Certain,
        (false, true) => PartnerTakes::Absent,
        (false, false) => panic!("no continuation"),
    }
}

#[test]
fn exact_answers_match_full_enumeration_on_late_positions() {
    let mut seen = [0usize; 3];
    for seed in 0..60 {
        for (kind, plays) in [
            (GameType::Grand, 18),
            (GameType::Grand, 24),
            (GameType::Farbe(Suit::Kreuz), 21),
            (GameType::Farbe(Suit::Kreuz), 27),
            (GameType::Farbe(Suit::Herz), 24),
        ] {
            for hand in [false, true] {
                let game = game(seed, kind, hand, plays);
                let Some(seat) = game.current_seat() else {
                    continue;
                };
                let view = game.view(seat);
                if view.declarer == Some(seat) {
                    for card in view.hand.iter() {
                        assert!(partner_takes(&view, card).is_none());
                    }
                    continue;
                }
                for card in view.hand.iter() {
                    let legal = view.legal_actions.contains(&Action::Play(card));
                    let got = partner_takes(&view, card);
                    assert_eq!(got.is_some(), legal);
                    if let Some(got) = got {
                        assert_eq!(got, expected(&view, card), "seed {seed} {kind:?} {card:?}");
                        seen[got as usize] += 1;
                    }
                }
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "coverage {seen:?}");
    assert!(seen[0] > 20 && seen[1] > 20, "coverage {seen:?}");
}

/// Hand game by `declarer` (Mittelhand or Hinterhand); Vorhand defends and leads.
fn start_as(deal: skat_core::Deal, declarer: Seat, kind: GameType) -> Game {
    let mut g = Game::from_deal(deal, RuleConfig::default());
    let bidding = match declarer {
        Seat::Mittelhand => [Action::Bid(18), Action::Pass, Action::Pass],
        _ => [Action::Pass, Action::Bid(18), Action::Pass],
    };
    for action in bidding {
        g.apply(action).unwrap();
    }
    g.apply(Action::Hand).unwrap();
    g.apply(Action::Announce(Announcement::plain(kind)))
        .unwrap();
    assert_eq!(g.view(Seat::Vorhand).declarer, Some(declarer));
    assert_eq!(g.current_seat(), Some(Seat::Vorhand));
    g
}

/// Vorhand holds all seven Karo side cards and three Buben; only CJ is unseen.
fn karo_deal() -> skat_core::Deal {
    deal(
        "DA DT DK DQ D9 D8 D7 SJ HJ DJ",
        "CJ HA HT HK HQ H9 H8 H7 CA CT",
        "CK CQ C9 C8 C7 SA ST SK SQ S9",
        "S8 S7",
    )
}

#[test]
fn top_lead_never_lets_the_partner_win_in_either_seat_order() {
    for declarer in [Seat::Mittelhand, Seat::Hinterhand] {
        let g = start_as(
            deal(
                "CJ SJ HJ DJ CA CT CK CQ C9 C8",
                "SA ST SK SQ S9 S8 S7 HA HT HK",
                "HQ H9 H8 H7 DA DT DK DQ D9 D8",
                "C7 D7",
            ),
            declarer,
            GameType::Grand,
        );
        let v = g.view(Seat::Vorhand);
        assert_eq!(partner_takes(&v, c("CJ")), Some(PartnerTakes::Absent));
        // Any Ass lead can be trumped only by a Bube, and all are held.
        assert_eq!(partner_takes(&v, c("CA")), Some(PartnerTakes::Absent));
    }
}

#[test]
fn boundary_only_beating_card_may_lie_in_the_unknown_skat() {
    // Vorhand leads D7 holding all other Karo: nobody can follow, so only a
    // Bube beats it. Only CJ is unseen of the Buben; it may be in the
    // partner's hand, but also with the declarer or in the Skat.
    for declarer in [Seat::Mittelhand, Seat::Hinterhand] {
        let g = start_as(karo_deal(), declarer, GameType::Grand);
        let v = g.view(Seat::Vorhand);
        assert_eq!(partner_takes(&v, c("D7")), Some(PartnerTakes::Possible));
        // Own DJ is a Trumpf: led, it beats all but CJ, so the partner can
        // still win with it only through CJ, which the declarer might also
        // hold: Possible, never Certain.
        assert_eq!(partner_takes(&v, c("DJ")), Some(PartnerTakes::Possible));
        assert_eq!(partner_takes(&v, c("HJ")), Some(PartnerTakes::Possible));
        // Not a legal play.
        assert_eq!(partner_takes(&v, c("CJ")), None);
    }
}

#[test]
fn refusals() {
    let g = start_as(karo_deal(), Seat::Mittelhand, GameType::Grand);
    let v = g.view(Seat::Vorhand);
    // Declarer view, defender not to lead.
    assert!(partner_takes(&g.view(Seat::Mittelhand), c("CA")).is_none());
    assert!(partner_takes(&g.view(Seat::Hinterhand), c("CA")).is_none());
    let mut changed = v.clone();
    changed.contract.as_mut().unwrap().game = GameType::Null;
    assert!(partner_takes(&changed, c("D7")).is_none());
    changed.contract.as_mut().unwrap().game = GameType::Grand;
    changed.contract.as_mut().unwrap().ouvert = true;
    assert!(partner_takes(&changed, c("D7")).is_none());
    let mut early = v.clone();
    early.phase = Phase::Ansage;
    assert!(partner_takes(&early, c("D7")).is_none());
    // A card already in the trick.
    let mut g2 = g.clone();
    g2.apply(Action::Play(c("D7"))).unwrap();
    assert!(partner_takes(&g2.view(Seat::Mittelhand), c("HA")).is_none());
    assert!(partner_takes(&g2.view(Seat::Hinterhand), c("SA")).is_none());
}

#[test]
fn hidden_deals_do_not_change_the_answer() {
    let make = |mh: &str, hh: &str, skat: &str| {
        start_as(
            deal("DA DT DK DQ D9 D8 D7 SJ HJ DJ", mh, hh, skat),
            Seat::Mittelhand,
            GameType::Grand,
        )
    };
    let a = make(
        "CJ HA HT HK HQ H9 H8 H7 CA CT",
        "CK CQ C9 C8 C7 SA ST SK SQ S9",
        "S8 S7",
    );
    let b = make(
        "S8 HA HT HK HQ H9 H8 H7 CA CT",
        "CK CQ C9 C8 C7 SA ST SK SQ S9",
        "CJ S7",
    );
    let c2 = make(
        "S8 HA HT HK HQ H9 H8 H7 CA CT",
        "CJ CQ C9 C8 C7 SA ST SK SQ S9",
        "CK S7",
    );
    for card in ["D7", "DA", "DJ", "HJ", "SJ"] {
        let want = partner_takes(&a.view(Seat::Vorhand), c(card));
        assert!(want.is_some());
        assert_eq!(want, partner_takes(&b.view(Seat::Vorhand), c(card)));
        assert_eq!(want, partner_takes(&c2.view(Seat::Vorhand), c(card)));
    }
}
