// SPDX-License-Identifier: EUPL-1.2

//! The rest of a drill's trick (#870). A drill position is the learner's
//! permitted view, so the cards of the seats still to play are unknown. They
//! come from one hypothetical deal consistent with that view, played by the
//! shared double-dummy solver: an example, never the real deal.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};
use skat_analysis::Meter;
use skat_analysis::double_dummy::{Position, Solver};
use skat_analysis::sampling::HiddenCards;
use skat_core::{Card, GameType, PlayerView, Seat};

/// Hypothetical deals tried for a telling example.
const WORLDS: usize = 8;
/// Solver work of one deal.
const NODES: u64 = 20_000_000;

/// The running trick played to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrickLine {
    /// Who led.
    pub leader: Seat,
    /// The three cards, in playing order.
    pub cards: [Card; 3],
    /// Who takes the trick.
    pub winner: Seat,
    /// The trick's card points.
    pub augen: u8,
    /// Per card: it comes from a hand the learner cannot see, so it is only
    /// an example.
    pub example: [bool; 3],
}

/// The trick after the coach's card and after the learner's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Continuation {
    /// After the better card.
    pub better: TrickLine,
    /// After the learner's card; none after a skip or the same card.
    pub own: Option<TrickLine>,
}

/// Both lines on the same hypothetical deal, preferably one in which the
/// better card shows its advantage. `None` if the view admits no deal or the
/// solver ran out of work. Deterministic in its arguments.
pub fn continuation(
    view: &PlayerView,
    better: Card,
    given: Option<Card>,
    seed: u64,
) -> Option<Continuation> {
    let contract = view.contract?;
    let declarer = view.declarer?;
    let hidden = HiddenCards::from_view(view).ok()?;
    let given = given.filter(|&c| c != better);
    let won: Vec<_> = view
        .tricks
        .iter()
        .filter(|t| t.winner == declarer)
        .collect();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    // How good the trick is for the learner's side; in Null the declarer
    // wants none and the defenders want to give it one.
    let worth = |line: &TrickLine| {
        let ours = (line.winner == declarer) == (view.seat == declarer);
        if contract.game == GameType::Null {
            // Good for the declarer: not taking it. For a defender: the
            // declarer taking it.
            if (line.winner == declarer) == (view.seat == declarer) {
                if view.seat == declarer { -1 } else { 1 }
            } else if view.seat == declarer {
                1
            } else {
                -1
            }
        } else if ours {
            i32::from(line.augen)
        } else {
            -i32::from(line.augen)
        }
    };
    let mut best: Option<(u8, Continuation)> = None;
    for _ in 0..WORLDS {
        let world = hidden.sample(&mut rng);
        let position = Position {
            game: contract.game,
            declarer,
            hands: world.hands,
            skat: world.skat,
            trick: view.current_trick,
            declarer_augen: won.iter().map(|t| t.augen()).sum(),
            declarer_tricks: won.len() as u8,
            tricks_played: view.tricks.len() as u8,
        };
        let Some(line) = finish(view, &position, better) else {
            continue;
        };
        let own = match given {
            Some(card) => match finish(view, &position, card) {
                Some(line) => Some(line),
                None => continue,
            },
            None => None,
        };
        let rank = match &own {
            Some(own) if worth(&line) > worth(own) => 2,
            Some(own) if worth(&line) == worth(own) => 1,
            Some(_) => 0,
            None => u8::from(worth(&line) >= 0) * 2,
        };
        let found = Continuation { better: line, own };
        if rank == 2 {
            return Some(found);
        }
        if best.is_none_or(|(r, _)| rank > r) {
            best = Some((rank, found));
        }
    }
    best.map(|(_, c)| c)
}

/// Plays `first` for the learner and then every other seat up to the end of
/// the running trick.
fn finish(view: &PlayerView, position: &Position, first: Card) -> Option<TrickLine> {
    if position.check().is_err() || !position.legal_cards().contains(first) {
        return None;
    }
    let leader = position.trick.leader.unwrap_or(view.seat);
    let mut p = *position;
    let mut solver = Solver::new(p.game, p.declarer);
    let mut meter = Meter::new(NODES, None);
    let mut cards: Vec<Card> = p.trick.cards.iter().flatten().copied().collect();
    let known = cards.len() + 1;
    cards.push(first);
    p.play(first);
    while cards.len() < 3 {
        let value = solver.solve(&p, &mut meter).ok()?;
        let seat = p.to_move();
        // A teammate winning so far gets the points, otherwise the cheapest
        // of the equally good cards goes.
        let led = cards[0];
        let top = (1..cards.len()).fold(0, |top, i| {
            if p.game.beats(cards[i], cards[top], led) {
                i
            } else {
                top
            }
        });
        let holder = Seat::from_index(leader.index() + top);
        let team = (holder == p.declarer) == (seat == p.declarer);
        let mut choices: Vec<Card> = p.legal_cards().iter().collect();
        choices.sort_by_key(|c| {
            let points = i32::from(c.augen());
            if team { -points } else { points }
        });
        let mut chosen = None;
        for card in choices {
            let mut child = p;
            child.play(card);
            if solver.solve(&child, &mut meter).ok()? == value {
                chosen = Some(card);
                break;
            }
        }
        let card = chosen?;
        cards.push(card);
        p.play(card);
    }
    let cards: [Card; 3] = cards.try_into().ok()?;
    let winner = Seat::from_index(leader.index() + skat_core::trick_winner(p.game, cards));
    let open = view.declarer_cards.map(|_| view.declarer);
    let example = std::array::from_fn(|i| {
        i >= known && open != Some(Some(Seat::from_index(leader.index() + i)))
    });
    Some(TrickLine {
        leader,
        cards,
        winner,
        augen: cards.iter().map(|c| c.augen()).sum(),
        example,
    })
}
