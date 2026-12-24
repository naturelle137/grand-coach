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
//! What nobody saw stays unknown. The hidden hands and the Skat are derived
//! once the tricks are in; before that, placeholders complete the deal. The
//! placeholders never reach the review: it analyses the learner's permitted
//! view only, and the recording window refuses the hindsight view of an
//! entered game.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Follow, Game, GameType, Phase, RuleConfig,
    RuleError, Seat,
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
        };
        entry.build()?;
        Ok(entry)
    }

    /// The learner's seat.
    pub fn learner(&self) -> Seat {
        self.learner
    }

    /// Enters the bidding by its result only: `declarer` won at `value`. The
    /// bids are synthesised and marked; the review does not judge them.
    /// Only possible before any step.
    pub fn enter_bid_result(&mut self, declarer: Seat, value: u16) -> Result<(), EntryError> {
        if !self.steps.is_empty() {
            return Err(EntryError::AlreadyStarted);
        }
        use EntryAction::{Bid, Hold, Pass};
        use Seat::{Hinterhand as H, Mittelhand as M, Vorhand as V};
        let step = |seat, action| EntryStep { seat, action };
        self.steps = match declarer {
            V => vec![
                step(M, Bid(value)),
                step(V, Hold),
                step(M, Pass),
                step(H, Pass),
            ],
            M => vec![step(M, Bid(value)), step(V, Pass), step(H, Pass)],
            H => vec![step(M, Pass), step(H, Bid(value)), step(V, Pass)],
        };
        self.synthesized = self.steps.len();
        let reached = self
            .build()
            .map(|b| b.game.declarer() == Some(declarer) && b.game.bid() == value);
        match reached {
            Ok(true) => Ok(()),
            other => {
                self.steps.clear();
                self.synthesized = 0;
                Err(other.err().unwrap_or(EntryError::BidResultUnreachable))
            }
        }
    }

    /// Enters the next step. On an error nothing changed.
    pub fn enter(&mut self, step: EntryStep) -> Result<(), EntryError> {
        let current = self.build()?;
        let expected = current.game.current_seat().ok_or(EntryError::GameOver)?;
        if expected != step.seat {
            return Err(EntryError::WrongSeat {
                expected,
                found: step.seat,
            });
        }
        self.steps.push(step);
        if let Err(error) = self.build() {
            self.steps.pop();
            return Err(error);
        }
        Ok(())
    }

    /// Takes back the last step; a synthesised bidding goes as a whole.
    pub fn undo(&mut self) -> Result<(), EntryError> {
        if self.steps.is_empty() {
            return Err(EntryError::NothingToUndo);
        }
        if self.steps.len() <= self.synthesized {
            self.steps.clear();
            self.synthesized = 0;
        } else {
            self.steps.pop();
        }
        Ok(())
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
        }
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
    pub fn recording(&self) -> Result<GameRecording, EntryError> {
        let built = self.build()?;
        let complete = built.derived();
        if built.ouvert && built.game.declarer() != Some(self.learner) && !complete {
            return Err(EntryError::OuvertHandUnknown);
        }
        let number: u32 = match self.learner {
            Seat::Vorhand => 1,
            Seat::Hinterhand => 2,
            Seat::Mittelhand => 3,
        };
        let session = SessionConfig {
            kontra_re: self.kontra_re,
            series: SeriesLength::Fixed(3),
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
