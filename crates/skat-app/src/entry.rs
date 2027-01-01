// SPDX-License-Identifier: EUPL-1.2

//! Entering a game played at a real table (#794, D-84). The learner types in
//! what they know, step by step: the own ten cards, the bidding (the whole
//! sequence, or only its result), Hand or Skat pickup, the discard, the
//! announcement, Kontra/Re and the tricks card by card. Every step is checked
//! at once against the rules and against what the earlier steps proved
//! (a card used twice, a card from the own hand at another seat, a suit a
//! seat already showed void, the wrong seat). The result is a privileged
//! recording with an "entered" marker ([`crate::EnteredInfo`]) that the
//! recording review reads like the recording of an app game.
//!
//! The series score is no step of the game: it is optional ([`EntrySeries`],
//! #913) and can be set or cleared at any time. With it the review judges
//! Bidding, Hand and the announcement by the standing, as the app does in a
//! series; without it the review judges the single game and says so.
//!
//! What nobody saw stays unknown. The hidden hands and the Skat are derived
//! once the tricks are in; before that, placeholders complete the deal. The
//! placeholders never reach the review: it analyses the learner's permitted
//! view only, and the recording window refuses the hindsight view of an
//! entered game.
//!
//! Any entered step, a card of the own hand and the bidding result can be
//! replaced (#829). The learner types actions, never seats, so a correction
//! replays the entered actions and derives each seat again. The steps from the
//! first one that no longer fits are kept ([`EntryBlock`]) and join the game
//! again as soon as they fit; only [`EntryGame::remove`] and
//! [`EntryGame::drop_kept`] discard them.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use skat_core::{
    Action, Announcement, BidRecord, Call, Card, CardSet, Deal, Follow, Game, GameType,
    KontraLevel, Phase, RuleConfig, RuleError, Seat, kontra_eligible,
};

use crate::recording::{ENTERED_FORMAT, EnteredInfo, RECORDING_ENGINE, RecordingContext};
use crate::{GameRecording, PlayerId, RecordingEnd, RecordingError, SeriesLength, SessionConfig};

/// One thing a player did, as the learner remembers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryAction {
    /// Said a bid value.
    Bid(u16),
    /// Held the bid.
    Hold,
    /// Passed.
    Pass,
    /// Played Hand.
    Hand,
    /// Picked up the Skat. The learner as declarer names the two cards;
    /// at another seat they are unknown (`None`).
    TakeSkat(Option<[Card; 2]>),
    /// Discarded two cards. The learner as declarer names them; at another
    /// seat they are unknown (`None`) and derived from the tricks.
    Discard(Option<[Card; 2]>),
    /// Announced the game.
    Announce(Announcement),
    /// Played a card.
    Play(Card),
    /// Said Kontra.
    Kontra,
    /// Declined Kontra (Ouvert decision round).
    KeinKontra,
    /// Answered Kontra with Re.
    Re,
    /// Answered Kontra without Re.
    KeinRe,
}

/// An [`EntryAction`] of the player in `seat`; the seat is checked against
/// whose turn it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryStep {
    /// The acting seat, as the learner sees the table.
    pub seat: Seat,
    /// What the seat did.
    pub action: EntryAction,
}

impl EntryAction {
    /// The place of this kind of step in a game. A replacement takes the old
    /// step's place only when both are of the same kind.
    fn kind(self) -> u8 {
        match self {
            Self::Bid(_) | Self::Hold | Self::Pass => 0,
            Self::Hand | Self::TakeSkat(_) => 1,
            Self::Discard(_) => 2,
            Self::Announce(_) => 3,
            Self::Kontra | Self::KeinKontra => 4,
            Self::Re | Self::KeinRe => 5,
            Self::Play(_) => 6,
        }
    }
}

/// Most games a series standing may have left after the entered game.
pub const MAX_GAMES_AFTER: u16 = 99;

/// Largest series total, either way, that a standing may name.
pub const MAX_SERIES_TOTAL: i32 = 99_999;

/// The score sheet of the table's series as it was when the entered game was
/// dealt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntrySeries {
    /// Seeger-Fabian totals of the learner, the left and the right
    /// neighbour (index: [`PlayerId`]).
    pub totals: [i32; 3],
    /// Games still to be played after this one; 0 in the last game.
    pub games_after: u16,
}

/// The first kept step that does not fit the corrected game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryBlock {
    /// What was entered.
    pub action: EntryAction,
    /// Why it does not fit now.
    pub error: EntryError,
    /// The step is not wrong: another step has to be entered before it.
    pub waiting: bool,
    /// The trick it belongs to (1 to 10), for a card.
    pub trick: Option<u8>,
    /// Entered steps kept behind the game, this one included.
    pub kept: usize,
}

/// Why a step was refused. The game is unchanged. Frontends show
/// [`EntryError::message`] translated, never the variant name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryError {
    /// The own hand needs exactly ten different cards.
    HandSize {
        /// Cards given.
        found: u8,
    },
    /// The own hand and the bidding cannot be changed once steps exist.
    AlreadyStarted,
    /// Another seat is to act.
    WrongSeat {
        /// The seat whose turn it is.
        expected: Seat,
        /// The seat entered.
        found: Seat,
    },
    /// The game is over; no further step fits.
    GameOver,
    /// This card was already played or named.
    CardUsedTwice {
        /// The card.
        card: Card,
    },
    /// The card is in the learner's own hand (or their known Skat), so
    /// another seat cannot have played it.
    CardInOwnHand {
        /// The card.
        card: Card,
    },
    /// The seat showed void in this card's suit or Trumpf earlier.
    ShownVoid {
        /// The seat.
        seat: Seat,
        /// The card.
        card: Card,
    },
    /// The learner named a card that is not in their hand.
    CardNotInHand {
        /// The card.
        card: Card,
    },
    /// The learner must follow suit with this card.
    MustFollowSuit {
        /// The card.
        card: Card,
    },
    /// The learner as declarer must name the two Skat cards.
    SkatRequired,
    /// Only the learner as declarer knows the Skat they picked up.
    SkatNotKnown,
    /// The Skat needs two different cards that are not in the own hand.
    SkatInvalid,
    /// The learner as declarer must name the two discarded cards.
    DiscardRequired,
    /// Only the learner as declarer knows what they discarded.
    DiscardNotKnown,
    /// The bidding result does not lead to this declarer and value.
    BidResultUnreachable,
    /// Nothing to take back.
    NothingToUndo,
    /// The entered cards cannot be dealt consistently: the tricks contradict
    /// each other or the known cards.
    Inconsistent,
    /// An Ouvert game needs every card of the declarer when the learner
    /// defends; enter the whole game first.
    OuvertHandUnknown,
    /// A series standing outside [`MAX_GAMES_AFTER`] or
    /// [`MAX_SERIES_TOTAL`].
    SeriesInvalid,
    /// The core refused the action (bid too low, invalid announcement, …).
    Rule(RuleError),
    /// The recording built from the entry did not validate.
    Recording(RecordingError),
}

/// A value of an [`EntryError::message`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryArg {
    /// A card, for the frontend to name.
    Card(Card),
    /// A seat.
    Seat(Seat),
    /// A phase.
    Phase(Phase),
    /// A number.
    Number(u32),
}

impl EntryError {
    /// The message key in `assets/i18n` (German and English) and its
    /// arguments, so frontends translate and no text lives here.
    pub fn message(&self) -> (&'static str, Vec<(&'static str, EntryArg)>) {
        use EntryArg::{Card as C, Number as N, Phase as P, Seat as S};
        match *self {
            Self::HandSize { found } => (
                "entry-error-hand-size",
                vec![("count", N(u32::from(found)))],
            ),
            Self::AlreadyStarted => ("entry-error-already-started", vec![]),
            Self::WrongSeat { expected, found } => (
                "entry-error-wrong-seat",
                vec![("expected", S(expected)), ("found", S(found))],
            ),
            Self::GameOver => ("entry-error-game-over", vec![]),
            Self::CardUsedTwice { card } => {
                ("entry-error-card-used-twice", vec![("card", C(card))])
            }
            Self::CardInOwnHand { card } => {
                ("entry-error-card-in-own-hand", vec![("card", C(card))])
            }
            Self::ShownVoid { seat, card } => (
                "entry-error-shown-void",
                vec![("seat", S(seat)), ("card", C(card))],
            ),
            Self::CardNotInHand { card } => ("error-card-not-in-hand", vec![("card", C(card))]),
            Self::MustFollowSuit { card } => ("error-must-follow-suit", vec![("card", C(card))]),
            Self::SkatRequired => ("entry-error-skat-required", vec![]),
            Self::SkatNotKnown => ("entry-error-skat-not-known", vec![]),
            Self::SkatInvalid => ("entry-error-skat-invalid", vec![]),
            Self::DiscardRequired => ("entry-error-discard-required", vec![]),
            Self::DiscardNotKnown => ("entry-error-discard-not-known", vec![]),
            Self::BidResultUnreachable => ("entry-error-bid-result", vec![]),
            Self::NothingToUndo => ("entry-error-nothing-to-undo", vec![]),
            Self::Inconsistent => ("entry-error-inconsistent", vec![]),
            Self::OuvertHandUnknown => ("entry-error-ouvert-hand-unknown", vec![]),
            Self::SeriesInvalid => ("entry-error-series", vec![]),
            Self::Rule(error) => match error {
                RuleError::GameOver => ("error-game-over", vec![]),
                RuleError::UnexpectedAction { phase } => {
                    ("error-unexpected-action", vec![("phase", P(phase))])
                }
                RuleError::InvalidBidValue { value } => (
                    "error-invalid-bid-value",
                    vec![("value", N(u32::from(value)))],
                ),
                RuleError::BidTooLow { value, current } => (
                    "error-bid-too-low",
                    vec![
                        ("value", N(u32::from(value))),
                        ("current", N(u32::from(current))),
                    ],
                ),
                RuleError::InvalidDiscard => ("error-invalid-discard", vec![]),
                RuleError::InvalidAnnouncement => ("error-invalid-announcement", vec![]),
                RuleError::NullValueBelowBid { value, bid } => (
                    "error-null-value-below-bid",
                    vec![("value", N(u32::from(value))), ("bid", N(u32::from(bid)))],
                ),
                RuleError::CardNotInHand { card } => {
                    ("error-card-not-in-hand", vec![("card", C(card))])
                }
                RuleError::MustFollowSuit { card } => {
                    ("error-must-follow-suit", vec![("card", C(card))])
                }
                RuleError::KontraNotAllowed => ("error-kontra-not-allowed", vec![]),
            },
            Self::Recording(_) => ("entry-error-recording", vec![]),
        }
    }
}

/// What follows from a complete entry: the cards each seat played from its
/// ten and the Skat at the end of the game (the declarer's discard).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryDerived {
    /// Cards each seat played, in seat order (index = [`Seat::index`]).
    pub hands: [Vec<Card>; 3],
    /// The two cards in the Skat when the game ended.
    pub skat: Vec<Card>,
}

/// The state of the entry for a frontend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryView {
    /// The learner's seat.
    pub learner: Seat,
    /// The learner's own ten cards.
    pub hand: Vec<Card>,
    /// Phase of the entered game.
    pub phase: Phase,
    /// Whose action is entered next; none when the game is over.
    pub expected: Option<Seat>,
    /// Non-card actions the seat can have taken (bids, Hold/Pass, Hand or
    /// pickup, announcements, Kontra/Re). A pickup or discard of the learner
    /// still needs its cards.
    pub legal: Vec<EntryAction>,
    /// Cards to pick from for the learner's discard (the hand plus the
    /// Skat), when it is the learner's discard.
    pub discard_from: Vec<Card>,
    /// Cards the next seat can still have played. For another seat these are
    /// all cards not yet seen, minus those proven impossible; the learner's
    /// list is exactly their legal cards.
    pub playable: Vec<Card>,
    /// Cards played so far, grouped by trick (completed ones and the
    /// current one), each with its seat.
    pub tricks: Vec<Vec<(Seat, Card)>>,
    /// Current bid.
    pub bid: u16,
    /// Declarer, once bidding is over.
    pub declarer: Option<Seat>,
    /// Whether the declarer plays Hand, once decided.
    pub hand_game: Option<bool>,
    /// The announced game, once entered.
    pub announcement: Option<Announcement>,
    /// The bids were synthesised from the bidding result.
    pub bid_result_only: bool,
    /// Steps entered (a synthesised bidding counts with its steps).
    pub steps: usize,
    /// Derived hidden hands and Skat, once every card is known.
    pub derived: Option<EntryDerived>,
    /// The steps of the game in order; their index is what
    /// [`EntryGame::replace`] and [`EntryGame::remove`] take.
    pub log: Vec<EntryStep>,
    /// Leading steps of `log` that stand for a bidding result.
    pub synthesized: usize,
    /// Set while a correction keeps steps that do not fit.
    pub blocked: Option<EntryBlock>,
    /// Kontra/Re is on and the synthesised bidding does not let every
    /// defender say Kontra (D-26.1); the bid sequence would.
    pub kontra_needs_sequence: bool,
}

/// A real-table game being entered. Plain data (the steps); everything else
/// is derived from them, so a stored entry can be reopened and continued.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryGame {
    learner: Seat,
    hand: CardSet,
    kontra_re: bool,
    /// Leading steps synthesised from a bidding result.
    synthesized: usize,
    steps: Vec<EntryStep>,
    /// Entered actions behind a step that does not fit; see [`EntryBlock`].
    #[serde(default)]
    later: Vec<EntryAction>,
    /// The series standing, if the learner gave it.
    #[serde(default)]
    series: Option<EntrySeries>,
    /// Earlier states, for [`EntryGame::undo`].
    #[serde(skip)]
    history: Vec<State>,
}

/// What a change of the entry replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    hand: CardSet,
    synthesized: usize,
    steps: Vec<EntryStep>,
    later: Vec<EntryAction>,
}

/// The derived state of the entered steps.
struct Built {
    game: Game,
    deal: Deal,
    /// Learner's Skat when picked up.
    pickup: Option<CardSet>,
    game_type: Option<GameType>,
    ouvert: bool,
    played: [Vec<Card>; 3],
    voids: [Vec<Follow>; 3],
    tricks: Vec<Vec<(Seat, Card)>>,
    /// Placeholder cards still held by the seats.
    extras: [CardSet; 3],
}

impl Built {
    fn derived(&self) -> bool {
        self.extras.iter().all(|e| e.is_empty())
    }
}

fn pair(cards: [Card; 2]) -> Option<CardSet> {
    let set = CardSet::single(cards[0]) | CardSet::single(cards[1]);
    (set.len() == 2).then_some(set)
}

impl EntryGame {
    /// Starts an entry: the learner's `seat` and own ten cards.
    pub fn new(learner: Seat, hand: &[Card], kontra_re: bool) -> Result<EntryGame, EntryError> {
        let set: CardSet = hand.iter().copied().collect();
        if hand.len() != 10 || set.len() != 10 {
            return Err(EntryError::HandSize {
                found: set.len() as u8,
            });
        }
        let entry = EntryGame {
            learner,
            hand: set,
            kontra_re,
            synthesized: 0,
            steps: Vec::new(),
            later: Vec::new(),
            series: None,
            history: Vec::new(),
        };
        entry.build()?;
        Ok(entry)
    }

    /// The learner's seat.
    pub fn learner(&self) -> Seat {
        self.learner
    }

    /// Sets or clears the series standing. It is not a step: [`Self::undo`]
    /// leaves it alone.
    pub fn set_series(&mut self, series: Option<EntrySeries>) -> Result<(), EntryError> {
        if series.is_some_and(|s| {
            s.games_after > MAX_GAMES_AFTER
                || s.totals
                    .iter()
                    .any(|t| t.unsigned_abs() > MAX_SERIES_TOTAL.unsigned_abs())
        }) {
            return Err(EntryError::SeriesInvalid);
        }
        self.series = series;
        Ok(())
    }

    /// Enters the bidding by its result only: `declarer` won at `value`. The
    /// bids are synthesised and marked; the review does not judge them.
    /// Only possible before any step.
    pub fn enter_bid_result(&mut self, declarer: Seat, value: u16) -> Result<(), EntryError> {
        if !self.steps.is_empty() {
            return Err(EntryError::AlreadyStarted);
        }
        self.replace_bid_result(declarer, value)
    }

    /// Replaces the bidding, however it was entered, by a result. The steps
    /// after the bidding stay as far as they fit.
    pub fn replace_bid_result(&mut self, declarer: Seat, value: u16) -> Result<(), EntryError> {
        use EntryAction::{Bid, Hold, Pass};
        let mut actions = match declarer {
            Seat::Vorhand => vec![Bid(value), Hold, Pass, Pass],
            Seat::Mittelhand => vec![Bid(value), Pass, Pass],
            Seat::Hinterhand => vec![Pass, Bid(value), Pass],
        };
        let synthesized = actions.len();
        actions.extend(self.after_bidding());
        let next = self.replayed(self.hand, synthesized, &actions);
        if let Some(error) = next.first_error(synthesized) {
            return Err(error);
        }
        let built = next.entry.build()?;
        if built.game.declarer() != Some(declarer) || built.game.bid() != value {
            return Err(EntryError::BidResultUnreachable);
        }
        self.commit(next.entry);
        Ok(())
    }

    /// Takes the bidding out so that the sequence can be entered. The later
    /// steps are kept and return once the bidding is over.
    pub fn reopen_bidding(&mut self) {
        let mut next = self.clone();
        next.later = self.after_bidding();
        next.steps.clear();
        next.synthesized = 0;
        self.commit(next);
    }

    /// Enters the next step. On an error nothing changed. While steps are
    /// kept, a step of the same kind as the first of them takes its place.
    pub fn enter(&mut self, step: EntryStep) -> Result<(), EntryError> {
        let current = self.build()?;
        let expected = current.game.current_seat().ok_or(EntryError::GameOver)?;
        if expected != step.seat {
            return Err(EntryError::WrongSeat {
                expected,
                found: step.seat,
            });
        }
        self.replace(self.steps.len(), step.action)
    }

    /// Replaces the step at `index` of [`EntryView::log`] (its length: the
    /// next step) with `action`. An action of another kind is put in before
    /// the old step. Later steps stay as far as they fit; on an error
    /// (`action` itself does not fit there) nothing changed. The bids of a
    /// synthesised bidding are replaced by [`EntryGame::replace_bid_result`].
    pub fn replace(&mut self, index: usize, action: EntryAction) -> Result<(), EntryError> {
        if index < self.synthesized || index > self.steps.len() {
            return Err(EntryError::AlreadyStarted);
        }
        let mut actions = self.actions_entered();
        match actions.get_mut(index) {
            Some(old) if old.kind() == action.kind() => *old = action,
            _ => actions.insert(index, action),
        }
        let next = self.replayed(self.hand, self.synthesized, &actions);
        if let Some(error) = next.first_error(index + 1) {
            return Err(error);
        }
        self.commit(next.entry);
        Ok(())
    }

    /// Takes the step at `index` out (the length of the log: the first kept
    /// step), for a call or step that never happened.
    pub fn remove(&mut self, index: usize) -> Result<(), EntryError> {
        let mut actions = self.actions_entered();
        if index < self.synthesized || index >= actions.len() || index > self.steps.len() {
            return Err(EntryError::NothingToUndo);
        }
        actions.remove(index);
        let next = self.replayed(self.hand, self.synthesized, &actions);
        self.commit(next.entry);
        Ok(())
    }

    /// Discards every kept step.
    pub fn drop_kept(&mut self) {
        let mut next = self.clone();
        next.later.clear();
        self.commit(next);
    }

    /// Exchanges a card of the own hand. The steps stay as far as they fit.
    pub fn replace_hand(&mut self, old: Card, new: Card) -> Result<(), EntryError> {
        if !self.hand.contains(old) {
            return Err(EntryError::CardNotInHand { card: old });
        }
        if self.hand.contains(new) {
            return Err(EntryError::CardUsedTwice { card: new });
        }
        let mut hand: CardSet = self.hand.iter().filter(|&c| c != old).collect();
        hand.insert(new);
        let next = self.replayed(hand, self.synthesized, &self.actions_entered());
        if let Some(error) = next.first_error(self.synthesized) {
            return Err(error);
        }
        self.commit(next.entry);
        Ok(())
    }

    /// Takes back the last change: a step, a bidding result or a correction.
    pub fn undo(&mut self) -> Result<(), EntryError> {
        if let Some(state) = self.history.pop() {
            self.hand = state.hand;
            self.synthesized = state.synthesized;
            self.steps = state.steps;
            self.later = state.later;
            return Ok(());
        }
        // A reopened entry has no history: take back the last step.
        if self.steps.pop().is_none() {
            return Err(EntryError::NothingToUndo);
        }
        if self.steps.len() < self.synthesized {
            self.steps.clear();
            self.synthesized = 0;
        }
        Ok(())
    }

    /// The state before the step at `index`, to show what can replace it.
    pub fn view_before(&self, index: usize) -> EntryView {
        let mut before = self.clone();
        before.steps.truncate(index);
        before.later.clear();
        before.view()
    }

    fn actions_entered(&self) -> Vec<EntryAction> {
        self.steps
            .iter()
            .map(|s| s.action)
            .chain(self.later.iter().copied())
            .collect()
    }

    fn after_bidding(&self) -> Vec<EntryAction> {
        self.actions_entered()
            .into_iter()
            .filter(|a| a.kind() > 0)
            .collect()
    }

    fn commit(&mut self, next: EntryGame) {
        let before = State {
            hand: self.hand,
            synthesized: self.synthesized,
            steps: std::mem::take(&mut self.steps),
            later: std::mem::take(&mut self.later),
        };
        self.history.push(before);
        self.hand = next.hand;
        self.synthesized = next.synthesized;
        self.steps = next.steps;
        self.later = next.later;
    }

    /// Types `actions` in again, each for the seat whose turn it then is,
    /// until one does not fit; that one and the rest are kept.
    fn replayed(&self, hand: CardSet, synthesized: usize, actions: &[EntryAction]) -> Replayed {
        let mut entry = EntryGame {
            hand,
            synthesized,
            steps: Vec::new(),
            later: Vec::new(),
            history: Vec::new(),
            ..*self
        };
        let mut error = None;
        for (index, &action) in actions.iter().enumerate() {
            if let Err(e) = entry.push(action) {
                error = Some(e);
                entry.later = actions[index..].to_vec();
                break;
            }
        }
        Replayed { entry, error }
    }

    fn push(&mut self, action: EntryAction) -> Result<(), EntryError> {
        let seat = self
            .build()?
            .game
            .current_seat()
            .ok_or(EntryError::GameOver)?;
        self.steps.push(EntryStep { seat, action });
        if let Err(error) = self.build() {
            self.steps.pop();
            return Err(error);
        }
        Ok(())
    }

    fn block(&self, game: &Game) -> Option<EntryBlock> {
        let &action = self.later.first()?;
        let mut probe = self.clone();
        let error = probe.push(action).err()?;
        let phase = match game.phase() {
            Phase::Reizen => 0,
            Phase::SkatAufnahme => 1,
            Phase::Druecken => 2,
            Phase::Ansage => 3,
            Phase::Spiel => 6,
            Phase::Beendet | Phase::Eingepasst => u8::MAX,
        };
        let cards = self
            .steps
            .iter()
            .filter(|s| matches!(s.action, EntryAction::Play(_)))
            .count();
        Some(EntryBlock {
            action,
            error,
            waiting: action.kind() > phase,
            trick: matches!(action, EntryAction::Play(_)).then(|| (cards / 3 + 1) as u8),
            kept: self.later.len(),
        })
    }

    /// The state for display.
    pub fn view(&self) -> EntryView {
        let built = self.build().expect("entered steps were validated");
        let game = &built.game;
        let expected = game.current_seat();
        let mut legal = Vec::new();
        let mut playable = Vec::new();
        let mut discard_from = Vec::new();
        for action in game.legal_actions() {
            match action {
                Action::Bid(v) => legal.push(EntryAction::Bid(v)),
                Action::Hold => legal.push(EntryAction::Hold),
                Action::Pass => legal.push(EntryAction::Pass),
                Action::Hand => legal.push(EntryAction::Hand),
                Action::TakeSkat => legal.push(EntryAction::TakeSkat(None)),
                Action::Announce(a) => legal.push(EntryAction::Announce(a)),
                Action::Kontra => legal.push(EntryAction::Kontra),
                Action::KeinKontra => legal.push(EntryAction::KeinKontra),
                Action::Re => legal.push(EntryAction::Re),
                Action::KeinRe => legal.push(EntryAction::KeinRe),
                Action::Discard(_) | Action::Play(_) => {}
            }
        }
        if game.phase() == Phase::Druecken {
            if expected == Some(self.learner) {
                let skat = built.pickup.unwrap_or(CardSet::EMPTY);
                discard_from = (self.hand | skat).iter().collect();
            } else {
                legal.push(EntryAction::Discard(None));
            }
        }
        if let Some(seat) = expected
            && game
                .legal_actions()
                .iter()
                .any(|a| matches!(a, Action::Play(_)))
        {
            playable = if seat == self.learner {
                game.legal_actions()
                    .iter()
                    .filter_map(|a| match a {
                        Action::Play(c) => Some(*c),
                        _ => None,
                    })
                    .collect()
            } else {
                let used: CardSet = self.hand
                    | built.pickup.unwrap_or(CardSet::EMPTY)
                    | built.played.iter().flatten().copied().collect::<CardSet>();
                CardSet::ALL
                    .difference(used)
                    .iter()
                    .filter(|&c| {
                        built
                            .game_type
                            .is_none_or(|gt| !built.voids[seat.index()].contains(&gt.follow(c)))
                    })
                    .collect()
            };
        }
        EntryView {
            learner: self.learner,
            hand: self.hand.iter().collect(),
            phase: game.phase(),
            expected,
            legal,
            discard_from,
            playable,
            tricks: built.tricks.clone(),
            bid: game.bid(),
            declarer: game.declarer(),
            hand_game: self.steps.iter().find_map(|s| match s.action {
                EntryAction::Hand => Some(true),
                EntryAction::TakeSkat(_) => Some(false),
                _ => None,
            }),
            announcement: self.steps.iter().find_map(|s| match s.action {
                EntryAction::Announce(a) => Some(a),
                _ => None,
            }),
            bid_result_only: self.synthesized > 0,
            steps: self.steps.len(),
            derived: self.derived_of(&built),
            log: self.steps.clone(),
            synthesized: self.synthesized,
            blocked: self.block(game),
            kontra_needs_sequence: self.kontra_needs_sequence(game),
        }
    }

    fn kontra_needs_sequence(&self, game: &Game) -> bool {
        let Some(declarer) = game.declarer() else {
            return false;
        };
        if !self.kontra_re || self.synthesized == 0 || game.kontra() != KontraLevel::None {
            return false;
        }
        let mut bid = 0;
        let mut history = Vec::new();
        for s in &self.steps[..self.synthesized] {
            let call = match s.action {
                EntryAction::Bid(value) => {
                    bid = value;
                    Call::Bid(value)
                }
                EntryAction::Hold => Call::Hold(bid),
                _ => Call::Pass,
            };
            history.push(BidRecord { seat: s.seat, call });
        }
        Seat::ALL
            .into_iter()
            .any(|seat| seat != declarer && !kontra_eligible(&history, seat))
    }

    /// The hidden hands and the Skat, once the entered tricks determine
    /// every card; `None` before ("Rest unbekannt").
    pub fn derived(&self) -> Option<EntryDerived> {
        let built = self.build().ok()?;
        self.derived_of(&built)
    }

    fn derived_of(&self, built: &Built) -> Option<EntryDerived> {
        if !built.derived() || !matches!(built.game.phase(), Phase::Beendet) {
            return None;
        }
        let skat = built.game.omniscient_view().skat;
        Some(EntryDerived {
            hands: [0, 1, 2].map(|i| built.played[i].clone()),
            skat: skat.iter().collect(),
        })
    }

    /// The privileged recording of the entry with the "entered" marker. A
    /// partial entry ends in progress; the review then covers what was
    /// entered.
    ///
    /// While steps are kept ([`EntryBlock`]) there is no recording: it would
    /// drop them.
    pub fn recording(&self) -> Result<GameRecording, EntryError> {
        let built = self.build()?;
        if let Some(block) = self.block(&built.game) {
            return Err(block.error);
        }
        let complete = built.derived();
        if built.ouvert && built.game.declarer() != Some(self.learner) && !complete {
            return Err(EntryError::OuvertHandUnknown);
        }
        let number: u32 = match self.learner {
            Seat::Vorhand => 1,
            Seat::Hinterhand => 2,
            Seat::Mittelhand => 3,
        };
        // The number only places the learner's seat (it repeats every three
        // games), so the series ends as many games after it as the sheet says.
        let length = match self.series {
            Some(s) => number as u16 + s.games_after,
            None => 3,
        };
        let session = SessionConfig {
            kontra_re: self.kontra_re,
            series: SeriesLength::Fixed(length),
            ..SessionConfig::default()
        };
        let recording = GameRecording {
            format: ENTERED_FORMAT,
            engine: RECORDING_ENGINE.into(),
            context: RecordingContext {
                application_version: env!("CARGO_PKG_VERSION").into(),
                neural: None,
                session,
                number,
                dealer: PlayerId(((number + 1) % 3) as u8),
                opponent_seeds: [0, 0],
                goldfish: None,
                totals: self.series.map(|s| s.totals),
            },
            seed: 0,
            rules: RuleConfig {
                kontra_re: self.kontra_re,
            },
            deal: built.deal,
            actions: self.actions(&built),
            end: RecordingEnd::of(&built.game),
            entered: Some(EnteredInfo {
                bid_sequence: self.synthesized == 0,
                complete,
            }),
        };
        recording
            .reconstruct_privileged(recording.actions.len())
            .map_err(EntryError::Recording)?;
        Ok(recording)
    }

    fn actions(&self, built: &Built) -> Vec<Action> {
        self.steps
            .iter()
            .map(|s| self.core_action(built, s.action))
            .collect()
    }

    fn core_action(&self, built: &Built, action: EntryAction) -> Action {
        match action {
            EntryAction::Bid(v) => Action::Bid(v),
            EntryAction::Hold => Action::Hold,
            EntryAction::Pass => Action::Pass,
            EntryAction::Hand => Action::Hand,
            EntryAction::TakeSkat(_) => Action::TakeSkat,
            EntryAction::Discard(Some(cards)) => {
                Action::Discard(pair(cards).expect("validated discard"))
            }
            // The opponent's discard is the Skat of the completed deal.
            EntryAction::Discard(None) => Action::Discard(built.deal.skat()),
            EntryAction::Announce(a) => Action::Announce(a),
            EntryAction::Play(c) => Action::Play(c),
            EntryAction::Kontra => Action::Kontra,
            EntryAction::KeinKontra => Action::KeinKontra,
            EntryAction::Re => Action::Re,
            EntryAction::KeinRe => Action::KeinRe,
        }
    }

    /// Reads what the steps prove, completes the deal with placeholders and
    /// replays the steps through the core.
    fn build(&self) -> Result<Built, EntryError> {
        let learner = self.learner;
        let mut pickup: Option<CardSet> = None;
        let mut announcement: Option<Announcement> = None;
        let mut played: [Vec<Card>; 3] = [vec![], vec![], vec![]];
        let mut voids: [Vec<Follow>; 3] = [vec![], vec![], vec![]];
        let mut tricks: Vec<Vec<(Seat, Card)>> = Vec::new();
        let mut used = BTreeSet::new();
        for step in &self.steps {
            let seat = step.seat;
            match step.action {
                EntryAction::TakeSkat(skat) => match (seat == learner, skat) {
                    (true, None) => return Err(EntryError::SkatRequired),
                    (false, Some(_)) => return Err(EntryError::SkatNotKnown),
                    (true, Some(cards)) => {
                        let set = pair(cards).ok_or(EntryError::SkatInvalid)?;
                        if !set.is_disjoint(self.hand) {
                            return Err(EntryError::SkatInvalid);
                        }
                        pickup = Some(set);
                    }
                    (false, None) => {}
                },
                EntryAction::Discard(cards) => match (seat == learner, cards) {
                    (true, None) => return Err(EntryError::DiscardRequired),
                    (false, Some(_)) => return Err(EntryError::DiscardNotKnown),
                    (true, Some(cards)) => {
                        if pair(cards).is_none() {
                            return Err(EntryError::Rule(RuleError::InvalidDiscard));
                        }
                    }
                    (false, None) => {}
                },
                EntryAction::Announce(a) => announcement = Some(a),
                EntryAction::Play(card) => {
                    if !used.insert(card) {
                        return Err(EntryError::CardUsedTwice { card });
                    }
                    if seat != learner
                        && (self.hand.contains(card) || pickup.is_some_and(|s| s.contains(card)))
                    {
                        return Err(EntryError::CardInOwnHand { card });
                    }
                    if tricks.last().is_none_or(|t| t.len() == 3) {
                        tricks.push(Vec::new());
                    }
                    let trick = tricks.last_mut().expect("a trick was just ensured");
                    if let Some(gt) = announcement.map(|a| a.game) {
                        let class = gt.follow(card);
                        if seat != learner && voids[seat.index()].contains(&class) {
                            return Err(EntryError::ShownVoid { seat, card });
                        }
                        if let Some(&(_, led)) = trick.first() {
                            let led = gt.follow(led);
                            if class != led && !voids[seat.index()].contains(&led) {
                                voids[seat.index()].push(led);
                            }
                        }
                    }
                    trick.push((seat, card));
                    played[seat.index()].push(card);
                }
                _ => {}
            }
        }
        let game_type = announcement.map(|a| a.game);
        // Complete the deal: every unseen card goes to a seat that can hold
        // it or into the Skat, by a deterministic maximum matching.
        let others: Vec<Seat> = Seat::ALL.into_iter().filter(|&s| s != learner).collect();
        let known = self.hand | pickup.unwrap_or(CardSet::EMPTY);
        let mut seen = known;
        for &seat in &others {
            for &c in &played[seat.index()] {
                seen.insert(c);
            }
        }
        let pool: Vec<Card> = CardSet::ALL.difference(seen).iter().collect();
        let mut caps = [0usize; 3];
        for (i, &seat) in others.iter().enumerate() {
            caps[i] = 10usize
                .checked_sub(played[seat.index()].len())
                .ok_or(EntryError::Inconsistent)?;
        }
        caps[2] = if pickup.is_some() { 0 } else { 2 };
        if caps.iter().sum::<usize>() != pool.len() {
            return Err(EntryError::Inconsistent);
        }
        let allowed = |card: Card, group: usize| match group {
            2 => true,
            g => game_type.is_none_or(|gt| !voids[others[g].index()].contains(&gt.follow(card))),
        };
        let groups = assign(&pool, caps, &allowed).ok_or(EntryError::Inconsistent)?;
        let mut extras = [CardSet::EMPTY; 3];
        let mut hidden_skat = CardSet::EMPTY;
        for (&card, &group) in pool.iter().zip(&groups) {
            match group {
                2 => hidden_skat.insert(card),
                g => extras[others[g].index()].insert(card),
            };
        }
        let mut hands = [CardSet::EMPTY; 3];
        for seat in Seat::ALL {
            hands[seat.index()] = if seat == learner {
                self.hand
            } else {
                extras[seat.index()] | played[seat.index()].iter().copied().collect::<CardSet>()
            };
        }
        let deal = Deal::new(hands, pickup.unwrap_or(hidden_skat))
            .map_err(|_| EntryError::Inconsistent)?;
        // Replay through the core, the one judge of legality.
        let mut game = Game::from_deal(
            deal,
            RuleConfig {
                kontra_re: self.kontra_re,
            },
        );
        let draft = Built {
            game: game.clone(),
            deal,
            pickup,
            game_type,
            ouvert: announcement.is_some_and(|a| a.ouvert),
            played,
            voids,
            tricks,
            extras,
        };
        for step in &self.steps {
            let expected = game.current_seat().ok_or(EntryError::GameOver)?;
            if expected != step.seat {
                return Err(EntryError::WrongSeat {
                    expected,
                    found: step.seat,
                });
            }
            let action = self.core_action(&draft, step.action);
            game.apply(action).map_err(|e| match e {
                RuleError::CardNotInHand { card } => EntryError::CardNotInHand { card },
                RuleError::MustFollowSuit { card } => EntryError::MustFollowSuit { card },
                RuleError::GameOver => EntryError::GameOver,
                other => EntryError::Rule(other),
            })?;
        }
        Ok(Built { game, ..draft })
    }
}

/// Assigns each card to a group with free capacity that allows it, or fails.
/// Kuhn's augmenting paths over the capacity slots; cards and groups are
/// visited in a fixed order, so the result is deterministic.
fn assign(
    cards: &[Card],
    caps: [usize; 3],
    allowed: &dyn Fn(Card, usize) -> bool,
) -> Option<Vec<usize>> {
    let slots: Vec<usize> = (0..3).flat_map(|g| vec![g; caps[g]]).collect();
    let mut owner: Vec<Option<usize>> = vec![None; slots.len()];
    fn augment(
        card: usize,
        cards: &[Card],
        slots: &[usize],
        allowed: &dyn Fn(Card, usize) -> bool,
        owner: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for slot in 0..slots.len() {
            if seen[slot] || !allowed(cards[card], slots[slot]) {
                continue;
            }
            seen[slot] = true;
            let free = match owner[slot] {
                None => true,
                Some(other) => augment(other, cards, slots, allowed, owner, seen),
            };
            if free {
                owner[slot] = Some(card);
                return true;
            }
        }
        false
    }
    for card in 0..cards.len() {
        let mut seen = vec![false; slots.len()];
        if !augment(card, cards, &slots, allowed, &mut owner, &mut seen) {
            return None;
        }
    }
    let mut groups = vec![0; cards.len()];
    for (slot, card) in owner.iter().enumerate() {
        groups[(*card)?] = slots[slot];
    }
    Some(groups)
}

/// An entry typed in again, with why it stopped early.
struct Replayed {
    entry: EntryGame,
    error: Option<EntryError>,
}

impl Replayed {
    /// The error if fewer than `needed` actions fitted.
    fn first_error(&self, needed: usize) -> Option<EntryError> {
        self.error.filter(|_| self.entry.steps.len() < needed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_core::{Rank, Suit};

    fn card(suit: Suit, rank: Rank) -> Card {
        Card::new(suit, rank)
    }

    #[test]
    fn entry_matching_respects_capacity_and_voids() {
        let cards: Vec<Card> = (0..4).map(|i| Card::from_index(i).unwrap()).collect();
        // Card 0 only fits group 0; card 1 only group 1.
        let allowed = |c: Card, g: usize| match (c.index(), g) {
            (0, g) => g == 0,
            (1, g) => g == 1,
            _ => true,
        };
        let groups = assign(&cards, [2, 1, 1], &allowed).unwrap();
        assert_eq!(groups[0], 0);
        assert_eq!(groups[1], 1);
        assert_eq!(groups.iter().filter(|&&g| g == 0).count(), 2);
        // Too many cards that fit nowhere else than group 2 (capacity 1).
        let only_two = |_: Card, g: usize| g == 2;
        assert!(assign(&cards[..2], [1, 1, 1], &only_two).is_none());
    }

    #[test]
    fn entry_rejects_a_bad_hand() {
        let nine: Vec<Card> = (0..9).map(|i| Card::from_index(i).unwrap()).collect();
        assert_eq!(
            EntryGame::new(Seat::Vorhand, &nine, false).unwrap_err(),
            EntryError::HandSize { found: 9 }
        );
        let mut dup: Vec<Card> = (0..10).map(|i| Card::from_index(i).unwrap()).collect();
        dup[9] = dup[0];
        assert!(matches!(
            EntryGame::new(Seat::Vorhand, &dup, false),
            Err(EntryError::HandSize { found: 9 })
        ));
        let _ = card(Suit::Kreuz, Rank::Ass);
    }
}
