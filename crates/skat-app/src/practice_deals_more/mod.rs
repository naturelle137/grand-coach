// SPDX-License-Identifier: EUPL-1.2

//! Seeded fresh positions for families that otherwise end after a few
//! catalogue cases (#615, #679): the Augen balance, the next lead, Drücken,
//! hand structure and game value.
//! Each generator draws a legal deal from a seed, plays it with the
//! deterministic baseline opponent on every seat and returns the permitted
//! view of the seat that decides, the family question and the family, as a
//! [`FreshPosition`]. Contract: `docs/practice-catalogue.md`.
//!
//! * [`augen_balance_position`]: the last seat of a Farbspiel or Grand trick
//!   (declarer or defender) and the Augen a side still lacks after a named
//!   legal card ([`PracticeFamily::AugenBalance`]).
//! * [`next_lead_position`]: the same moment; who leads the next trick and
//!   where the declarer then plays ([`PracticeFamily::NextLead`]).
//! * [`druecken_position`]: the declarer's twelve cards and a named legal
//!   discard for a named game ([`PracticeFamily::Druecken`]).
//! * [`hand_structure_position`]: a bidder's ten cards and the own Trumpf or
//!   Spitzen of a named game ([`PracticeFamily::HandStructure`]).
//! * [`game_value_position`]: a Hand declarer's ten cards and the lowest
//!   value of a named game reaching the bid ([`PracticeFamily::GameValue`]).
//!
//! The position is only returned when the shared analysis supports the
//! question (the same function that gives the feedback). Each generator
//! tries at most [`ATTEMPTS`] deals (`seed`, `seed + 1`, ...) and returns
//! `None` when none yields a position; nothing is guessed. The same seed
//! always gives the same position. Only the acting seat's permitted view,
//! the question and the family are returned: no answer, seed or hidden card.
//! No session, history or catalogue format is touched.

use crate::practice_catalogue::{
    BalanceTarget, DiscardFact, HandFact, PracticeFamily, PracticePosition,
};
use crate::practice_deals::FreshPosition;
use skat_ai::BaselineOpponent;
use skat_analysis::mechanism::{augen_balance, next_lead};
use skat_analysis::preplay::{
    GameValues, Reach, commitment, discard_effect, game_values, structures,
};
use skat_core::{Action, Card, Game, GameType, Phase, PlayerView, RuleConfig, Suit};

pub use crate::practice_deals::ATTEMPTS;

#[cfg(test)]
mod tests;

/// The Farbspiele and Grand a pre-play question can name.
const TRUMP_GAMES: [GameType; 5] = [
    GameType::Farbe(Suit::Kreuz),
    GameType::Farbe(Suit::Pik),
    GameType::Farbe(Suit::Herz),
    GameType::Farbe(Suit::Karo),
    GameType::Grand,
];

/// The moves a deal offers, as `(view, candidate)` pairs chosen by `pick`;
/// the baseline opponent plays every seat.
fn candidates<T>(seed: u64, pick: impl Fn(&PlayerView) -> Vec<T>) -> Option<Vec<(PlayerView, T)>> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        for t in pick(&view) {
            found.push((view.clone(), t));
        }
        let action = BaselineOpponent.decide(&view)?;
        game.apply(action).ok()?;
    }
    Some(found)
}

/// The seed picks one candidate of the deal.
fn choose<T>(seed: u64, mut found: Vec<(PlayerView, T)>) -> Option<(PlayerView, T)> {
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    Some(found.swap_remove(usize::try_from(seed % n).ok()?))
}

/// The legal last-seat cards of a non-Ouvert Farbspiel or Grand trick.
fn last_seat_cards(view: &PlayerView) -> Vec<Card> {
    let suit_or_grand = view
        .contract
        .is_some_and(|c| c.game != GameType::Null && !c.ouvert);
    if !suit_or_grand || view.phase != Phase::Spiel || view.current_seat != Some(view.seat) {
        return Vec::new();
    }
    view.legal_actions
        .iter()
        .filter_map(|&a| match a {
            Action::Play(card) => Some(card),
            _ => None,
        })
        .collect()
}

/// Draw a deal from `seed` and return a moment in which a seat plays the last
/// card of a trick and a named legal card has an exact Augen balance for one
/// of the three targets; the seed picks the moment, card and target. Family
/// [`PracticeFamily::AugenBalance`]. `None` when no attempt yields one.
pub fn augen_balance_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| balance_from_deal(seed.wrapping_add(i)))
}

fn balance_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        let mut out = Vec::new();
        for card in last_seat_cards(view) {
            let Some(b) = augen_balance(view, card) else {
                continue;
            };
            for target in [
                BalanceTarget::DeclarerTo61,
                BalanceTarget::DefendersTo60,
                BalanceTarget::DefendersTo31,
            ] {
                if target.count(&b).is_some() {
                    out.push((card, target));
                }
            }
        }
        out
    })?;
    let (view, (card, target)) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_balance(view, card, target),
        PracticeFamily::AugenBalance,
    ))
}

/// Draw a deal from `seed` and return a moment in which a seat plays the last
/// card of a Farbspiel or Grand trick, with a named legal card as the
/// question: who leads the next trick and where does the declarer play then.
/// The seed picks the moment and the card. Family
/// [`PracticeFamily::NextLead`]. `None` when no attempt yields one.
pub fn next_lead_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| next_lead_from_deal(seed.wrapping_add(i)))
}

fn next_lead_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        last_seat_cards(view)
            .into_iter()
            .filter(|&c| next_lead(view, Action::Play(c)).is_some())
            .collect()
    })?;
    let (view, card) = choose(seed, found)?;
    Some(FreshPosition::new(
        PracticePosition::live_next_lead(view, card),
        PracticeFamily::NextLead,
    ))
}

/// Draw a deal from `seed` and return the declarer's twelve-card Drücken
/// view (the deal is bid and picked up by the baseline opponent) with a
/// named legal discard, a named game (a Farbspiel or Grand) and a fact (the
/// Augen of the discard or the side suits left open); the seed picks them.
/// No discard or game is recommended. Family [`PracticeFamily::Druecken`].
/// `None` when no attempt yields one (for example Hand games).
pub fn druecken_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| druecken_from_deal(seed.wrapping_add(i)))
}

fn druecken_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if view.phase == Phase::Druecken && view.declarer == Some(view.seat) {
            vec![()]
        } else {
            Vec::new()
        }
    })?;
    let (view, ()) = found.into_iter().next()?;
    let discards: Vec<_> = view
        .legal_actions
        .iter()
        .filter_map(|&a| match a {
            Action::Discard(cards) => Some(cards),
            _ => None,
        })
        .collect();
    let n = u64::try_from(discards.len()).ok().filter(|&n| n > 0)?;
    let cards = discards[usize::try_from(seed % n).ok()?];
    let game = TRUMP_GAMES[usize::try_from((seed / n) % 5).ok()?];
    let fact = if (seed / (5 * n)).is_multiple_of(2) {
        DiscardFact::Augen
    } else {
        DiscardFact::OpenSuits
    };
    discard_effect(&view, game, cards)?;
    Some(FreshPosition::new(
        PracticePosition::live_discard(view, cards, game, fact),
        PracticeFamily::Druecken,
    ))
}

/// Draw a deal from `seed` and return one bidding decision of it (the
/// baseline opponent bids) with the number of own Trumpf or Spitzen of a
/// named game (a Farbspiel or Grand) among the seat's ten cards; the seed
/// picks the decision, game and fact. The Skat stays unknown and no bid or
/// game is recommended. Family [`PracticeFamily::HandStructure`]. `None`
/// when no attempt yields one.
pub fn hand_structure_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| structure_from_deal(seed.wrapping_add(i)))
}

fn structure_from_deal(seed: u64) -> Option<FreshPosition> {
    let found = candidates(seed, |view| {
        if view.phase == Phase::Reizen {
            vec![()]
        } else {
            Vec::new()
        }
    })?;
    let n = u64::try_from(found.len()).ok().filter(|&n| n > 0)?;
    let (view, ()) = choose(seed, found)?;
    let game = TRUMP_GAMES[usize::try_from((seed / n) % 5).ok()?];
    let fact = if (seed / (5 * n)).is_multiple_of(2) {
        HandFact::Spitzen
    } else {
        HandFact::Trumpf
    };
    structures(&view).iter().find(|s| s.game == game)?;
    Some(FreshPosition::new(
        PracticePosition::live_structure(view, game, fact),
        PracticeFamily::HandStructure,
    ))
}

/// [`game_values`] lists only Hand and Hand Ouvert, not Hand with Schneider
/// or Schwarz announced. Their lowest reaching value is the lowest of all
/// Hand contracts only if Hand reaches `bid`, or if not even Hand with
/// Schwarz announced (four levels above Hand, ISkO 5.1) does.
fn lowest_is_listed(values: &GameValues, bid: u16) -> bool {
    let (Some(hand), Some(base)) = (values.hand, values.game.base_value()) else {
        return false;
    };
    hand.low >= bid || hand.low + 4 * base < bid
}

/// Draw a deal from `seed`, let the baseline opponent bid it and the
/// declarer play Hand, and return that declarer's view with the lowest value
/// of a named game (a Farbspiel or Grand) that reaches the bid whatever the
/// Skat holds; the seed picks among the games with such a Hand contract,
/// leaving out those where an announced Schneider or Schwarz would be lower.
/// Neither the bid nor the game is recommended. Family
/// [`PracticeFamily::GameValue`]. `None` when no attempt yields one (for
/// example every seat passes).
pub fn game_value_position(seed: u64) -> Option<FreshPosition> {
    (0..ATTEMPTS).find_map(|i| value_from_deal(seed.wrapping_add(i)))
}

fn value_from_deal(seed: u64) -> Option<FreshPosition> {
    let mut game = Game::new(seed, RuleConfig { kontra_re: false });
    while game.phase() == Phase::Reizen {
        let view = game.view(game.current_seat()?);
        game.apply(BaselineOpponent.decide(&view)?).ok()?;
    }
    if game.phase() != Phase::SkatAufnahme {
        return None;
    }
    game.apply(Action::Hand).ok()?;
    let view = game.view(game.current_seat()?);
    let bid = commitment(&view)?;
    let reached: Vec<GameType> = game_values(&view)
        .into_iter()
        .filter(|v| TRUMP_GAMES.contains(&v.game))
        .filter(|v| v.against(bid).iter().any(|c| c.reach == Reach::Reached))
        .filter(|v| lowest_is_listed(v, bid))
        .map(|v| v.game)
        .collect();
    let n = u64::try_from(reached.len()).ok().filter(|&n| n > 0)?;
    let asked = reached[usize::try_from(seed % n).ok()?];
    Some(FreshPosition::new(
        PracticePosition::live_lowest_value(view, asked),
        PracticeFamily::GameValue,
    ))
}
