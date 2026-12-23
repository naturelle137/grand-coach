// SPDX-License-Identifier: EUPL-1.2

//! Seat-position detectors of a defender's lead (#759): lead through the
//! declarer, the short way to the partner and the lead into the declarer's
//! fork. Each fires only if the paired lines diverge on the lead, and names
//! only cards of the permitted view (own hand and the unseen cards).

mod common;

use common::{c, cards};
use skat_analysis::debrief::{PatternInput, Reason, detect_lead_position};
use skat_core::{Card, CompletedTrick, GameType, Seat, Suit};

use Seat::{Hinterhand as HH, Mittelhand as MH, Vorhand as VH};

fn herz() -> GameType {
    GameType::Farbe(Suit::Herz)
}

fn t(leader: Seat, raw: [&str; 3], winner: Seat) -> CompletedTrick {
    CompletedTrick {
        leader,
        cards: raw.map(c),
        winner,
    }
}

struct Spot {
    game: GameType,
    seat: Seat,
    declarer: Seat,
    own: &'static str,
    unseen: &'static str,
    chosen: &'static str,
    alternative: &'static str,
    chosen_line: Vec<CompletedTrick>,
    alternative_line: Vec<CompletedTrick>,
}

impl Spot {
    fn detect(&self) -> Option<Reason> {
        self.detect_with(None)
    }

    fn detect_with(&self, led: Option<Card>) -> Option<Reason> {
        let result = detect_lead_position(
            &PatternInput {
                game: self.game,
                seat: self.seat,
                declarer: self.declarer,
                own: cards(self.own),
                chosen: c(self.chosen),
                alternative: c(self.alternative),
                led,
                declarer_possible: None,
                known_points: 0,
                chosen_line: &self.chosen_line,
                alternative_line: &self.alternative_line,
            },
            cards(self.unseen),
        );
        if let Some(reason) = result {
            // No card outside the own hand and the unseen cards is named,
            // and no simulated card of the lines leaks into the reason.
            let named: Vec<Card> = match reason {
                Reason::LeadThrough { card, top } | Reason::ShortWay { card, top } => {
                    vec![card, top]
                }
                Reason::LeadInto { card, ass, ten } => vec![card, ass, ten],
                other => panic!("unexpected {other:?}"),
            };
            let visible = cards(self.own) | cards(self.unseen);
            assert!(named.iter().all(|&card| visible.contains(card)));
        }
        result
    }
}

#[test]
fn lead_through_the_declarer_names_lead_and_top_card() {
    // Vorhand defender, declarer in the middle, partner last.
    let spot = Spot {
        game: herz(),
        seat: VH,
        declarer: MH,
        own: "C7 S9 ST",
        unseen: "CA CT SA CK",
        chosen: "S9",
        alternative: "C7",
        chosen_line: vec![t(VH, ["S9", "SK", "S7"], MH)],
        alternative_line: vec![t(VH, ["C7", "C8", "CA"], HH)],
    };
    assert_eq!(
        spot.detect(),
        Some(Reason::LeadThrough {
            card: c("C7"),
            top: c("CA")
        })
    );
    // Hinterhand defender, declarer Vorhand directly behind (Grand).
    let spot = Spot {
        game: GameType::Grand,
        seat: HH,
        declarer: VH,
        own: "D7 H9",
        unseen: "DA DK H7",
        chosen: "H9",
        alternative: "D7",
        chosen_line: vec![t(HH, ["H9", "HT", "H8"], VH)],
        alternative_line: vec![t(HH, ["D7", "D8", "DA"], MH)],
    };
    // the partner (Mittelhand) plays last here: Hinterhand -> Vorhand -> Mittelhand
    assert_eq!(
        spot.detect(),
        Some(Reason::LeadThrough {
            card: c("D7"),
            top: c("DA")
        })
    );
    // Mittelhand defender, declarer Hinterhand, partner Vorhand last (Grand).
    let spot = Spot {
        game: GameType::Grand,
        seat: MH,
        declarer: HH,
        own: "S8 H9",
        unseen: "SA SK",
        chosen: "H9",
        alternative: "S8",
        chosen_line: vec![t(MH, ["H9", "HK", "H7"], HH)],
        alternative_line: vec![t(MH, ["S8", "S7", "SA"], VH)],
    };
    assert_eq!(
        spot.detect(),
        Some(Reason::LeadThrough {
            card: c("S8"),
            top: c("SA")
        })
    );
    // The highest unseen card is named, not a lower one.
    let spot = Spot {
        game: herz(),
        seat: VH,
        declarer: MH,
        own: "D7 S9",
        unseen: "DT DK D9 SA",
        chosen: "S9",
        alternative: "D7",
        chosen_line: vec![t(VH, ["S9", "S7", "S8"], MH)],
        alternative_line: vec![t(VH, ["D7", "D9", "DT"], HH)],
    };
    assert_eq!(
        spot.detect(),
        Some(Reason::LeadThrough {
            card: c("D7"),
            top: c("DT")
        })
    );
}

#[test]
fn short_way_to_the_partner_directly_behind() {
    for (game, seat, declarer, own, unseen, lead, top, partner, line) in [
        (
            herz(),
            VH,
            HH,
            "C9 S7",
            "CA CK",
            "C9",
            "CA",
            MH,
            ["C9", "CA", "CK"],
        ),
        (
            GameType::Grand,
            MH,
            VH,
            "D9 S7",
            "DA DK",
            "D9",
            "DA",
            HH,
            ["D9", "DA", "DK"],
        ),
        (
            GameType::Grand,
            HH,
            MH,
            "S9 H7",
            "SA SK",
            "S9",
            "SA",
            VH,
            ["S9", "SA", "SK"],
        ),
    ] {
        let spot = Spot {
            game,
            seat,
            declarer,
            own,
            unseen,
            chosen: own.split(' ').nth(1).unwrap(),
            alternative: lead,
            chosen_line: vec![t(seat, ["S7", "H8", "H7"], declarer)],
            alternative_line: vec![t(seat, line, partner)],
        };
        assert_eq!(
            spot.detect(),
            Some(Reason::ShortWay {
                card: c(lead),
                top: c(top)
            }),
            "{seat:?}"
        );
    }
}

#[test]
fn lead_into_the_fork_names_ass_and_zehn() {
    let spot = Spot {
        game: herz(),
        seat: VH,
        declarer: MH,
        own: "S9 C7",
        unseen: "SA ST CA",
        chosen: "S9",
        alternative: "C7",
        chosen_line: vec![t(VH, ["S9", "ST", "S7"], MH)],
        alternative_line: vec![t(VH, ["C7", "C8", "CA"], HH)],
    };
    assert_eq!(
        spot.detect(),
        Some(Reason::LeadInto {
            card: c("S9"),
            ass: c("SA"),
            ten: c("ST")
        })
    );
    let spot = Spot {
        game: GameType::Grand,
        seat: HH,
        declarer: VH,
        own: "D7 C8",
        unseen: "DA DT CA",
        chosen: "D7",
        alternative: "C8",
        chosen_line: vec![t(HH, ["D7", "DA", "D8"], VH)],
        alternative_line: vec![t(HH, ["C8", "C7", "CA"], MH)],
    };
    assert_eq!(
        spot.detect(),
        Some(Reason::LeadInto {
            card: c("D7"),
            ass: c("DA"),
            ten: c("DT")
        })
    );
}

fn base() -> Spot {
    Spot {
        game: herz(),
        seat: VH,
        declarer: MH,
        own: "C7 S9",
        unseen: "CA CK SA ST",
        chosen: "S9",
        alternative: "C7",
        chosen_line: vec![t(VH, ["S9", "SK", "S7"], MH)],
        alternative_line: vec![t(VH, ["C7", "C8", "CA"], HH)],
    }
}

#[test]
fn does_not_fire_without_the_paired_divergence_or_position() {
    // The base position fires (lead through, and the fork is not a lead-into
    // because the declarer's card is no Ass or Zehn).
    assert!(matches!(base().detect(), Some(Reason::LeadThrough { .. })));
    // Same winner in both lines: no divergence on this lead.
    let mut spot = base();
    spot.chosen_line = vec![t(VH, ["S9", "SK", "S7"], HH)];
    assert_eq!(spot.detect(), None);
    // The alternative is won by the leader, not the partner.
    let mut spot = base();
    spot.own = "CA S9";
    spot.alternative_line = vec![t(VH, ["CA", "C8", "CK"], VH)];
    spot.alternative = "CA";
    assert_eq!(spot.detect(), None);
    // The alternative gains nothing (no Augen in it).
    let mut spot = base();
    spot.alternative_line = vec![t(VH, ["C7", "C8", "C9"], HH)];
    assert_eq!(spot.detect(), None);
    // A card is already on the table: not a lead.
    assert_eq!(base().detect_with(Some(c("S7"))), None);
    // The viewer is the declarer.
    let mut spot = base();
    spot.declarer = VH;
    assert_eq!(spot.detect(), None);
    // Null has no such concept.
    let mut spot = base();
    spot.game = GameType::Null;
    assert_eq!(spot.detect(), None);
    // The partner's gain does not name a card nothing is left of.
    let mut spot = base();
    spot.unseen = "SA ST";
    assert_eq!(spot.detect(), None);
}

#[test]
fn the_fork_needs_the_declarer_directly_behind_and_both_cards_unseen() {
    // Declarer plays last: the fork is not a lead-into (short way instead).
    let spot = Spot {
        game: herz(),
        seat: VH,
        declarer: HH,
        own: "S9 C7",
        unseen: "SA ST CA",
        chosen: "S9",
        alternative: "C7",
        chosen_line: vec![t(VH, ["S9", "S7", "ST"], HH)],
        alternative_line: vec![t(VH, ["C7", "CA", "C8"], MH)],
    };
    assert!(matches!(spot.detect(), Some(Reason::ShortWay { .. })));
    // The Zehn is an own card: no fork.
    let mut spot = base();
    spot.own = "C7 S9 ST";
    spot.unseen = "CA CK SA";
    spot.chosen_line = vec![t(VH, ["S9", "SA", "S7"], MH)];
    assert!(matches!(spot.detect(), Some(Reason::LeadThrough { .. })));
}

#[test]
fn the_fork_needs_the_declarers_own_ass_or_zehn_in_the_line() {
    let mut spot = base();
    spot.chosen_line = vec![t(VH, ["S9", "SK", "S7"], MH)];
    assert!(matches!(spot.detect(), Some(Reason::LeadThrough { .. })));
    spot.chosen_line = vec![t(VH, ["S9", "SA", "S7"], MH)];
    assert!(matches!(spot.detect(), Some(Reason::LeadInto { .. })));
}
