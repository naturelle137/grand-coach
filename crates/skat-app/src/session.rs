// SPDX-License-Identifier: EUPL-1.2

//! The session: one series of games between the human and two opponents.

use std::sync::atomic::{AtomicU64, Ordering};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use skat_ai::{Budget, Cancel, HybridOpponent, Level, Mephisto, NeuralOpponent, Opponent, Profile};
use skat_core::{Action, Event, Game, OmniscientView, Phase, RuleConfig, RuleError, Seat};

use crate::bidding_advice::{BiddingAdviceJob, BiddingAdviceResult};
use crate::coach::{
    CoachEvent, CoachJob, CoachResult, CoachSettings, CoachState, CoachView, DecisionKey, Pending,
};
use crate::context::DecisionContext;
use crate::quiz::{AssistSettings, QuizFeedback, QuizState};
use crate::recording::{GameRecording, RecordingContext, RecordingEnd, RecordingError};
use crate::series::{GameRecord, ScoreSheet, SeriesResult};
use crate::sort::sort_hand;
use crate::view::{CoachBasis, OpenCards, TableView, build_view, open_cards};

/// A player of the series. Player 0 is the human; players 1 and 2 are the
/// opponents, 1 sitting to the human's left (plays next), 2 to the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

impl PlayerId {
    /// The human player.
    pub const HUMAN: PlayerId = PlayerId(0);
    /// All players in clockwise order.
    pub const ALL: [PlayerId; 3] = [PlayerId(0), PlayerId(1), PlayerId(2)];

    /// Index `0..3`.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// The next player clockwise (to the left).
    pub const fn next(self) -> PlayerId {
        PlayerId((self.0 + 1) % 3)
    }

    /// `true` for the human player.
    pub const fn is_human(self) -> bool {
        self.0 == 0
    }

    /// Seat of this player in a deal by `dealer` (the dealer is Hinterhand,
    /// the player to the dealer's left Vorhand).
    pub const fn seat(self, dealer: PlayerId) -> Seat {
        Seat::from_index((self.0 as usize + 5 - dealer.0 as usize) % 3)
    }

    /// Player on `seat` in a deal by `dealer`.
    pub const fn on_seat(seat: Seat, dealer: PlayerId) -> PlayerId {
        PlayerId(((dealer.0 as usize + 1 + seat.index()) % 3) as u8)
    }
}

/// Length of a series (D-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeriesLength {
    /// A fixed number of games, thrown-in deals included (D-31).
    Fixed(u16),
    /// Free play: the human ends the series between games.
    Free,
}

/// Settings of a new session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WireSessionConfig")]
pub struct SessionConfig {
    /// Seed of the series; it fixes every deal (D-06, D-22).
    pub seed: u64,
    /// Series length.
    pub series: SeriesLength,
    /// Kontra/Re (D-03).
    pub kontra_re: bool,
    /// The opponents.
    pub opponents: Opponents,
    /// Independent engine for ordinary tables; Classic is omitted on the wire.
    #[serde(default, skip_serializing_if = "OpponentEngine::is_classic")]
    pub engine: OpponentEngine,
    /// What the human's table shows (D-68). Display only: it never changes
    /// the opponents, their seeds, the coach's analysis input or the
    /// scores. Missing in files written before it existed, which were all
    /// closed; a closed table is not written, so closed recordings keep
    /// their exact bytes.
    #[serde(default, skip_serializing_if = "TableDisplay::is_closed")]
    pub display: TableDisplay,
}

/// Ordinary-table engine, selected independently of per-seat levels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpponentEngine {
    /// Existing rule/search opponents, unchanged.
    #[default]
    Classic,
    /// Experimental temperature policy, with the corresponding Classic fallback.
    Neural,
    /// Experimental learned pre-play (#74): an imitation model decides
    /// Reizen, pickup, Drücken, Ansage and card play with the Classic
    /// fallback; Kontra/Re stays with the rules of thumb.
    PrePlay,
    /// Experimental learned proposals verified by search.
    Hybrid,
}

impl OpponentEngine {
    /// Whether this is the backwards-compatible default.
    pub fn is_classic(&self) -> bool {
        *self == Self::Classic
    }
}

/// Invalid pairing of an ordinary engine with a special table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidEngineConfig;

impl std::fmt::Display for InvalidEngineConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Learned engines require ordinary Easy, Medium or Strong levels")
    }
}

impl std::error::Error for InvalidEngineConfig {}

// Validate untrusted configuration at deserialisation, including recordings.
#[derive(Deserialize)]
struct WireSessionConfig {
    seed: u64,
    series: SeriesLength,
    kontra_re: bool,
    opponents: Opponents,
    #[serde(default)]
    engine: OpponentEngine,
    #[serde(default)]
    display: TableDisplay,
}

impl TryFrom<WireSessionConfig> for SessionConfig {
    type Error = InvalidEngineConfig;

    fn try_from(w: WireSessionConfig) -> Result<Self, Self::Error> {
        let config = w.into_config();
        config.validate()?;
        Ok(config)
    }
}

impl WireSessionConfig {
    fn into_config(self) -> SessionConfig {
        let w = self;
        SessionConfig {
            seed: w.seed,
            series: w.series,
            kontra_re: w.kontra_re,
            opponents: w.opponents,
            engine: w.engine,
            display: w.display,
        }
    }
}

// Recording headers validate the configuration together with historical policy
// provenance, so old greedy records may retain their unused Rookie setting.
pub(crate) fn deserialize_recorded_config<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<SessionConfig, D::Error> {
    WireSessionConfig::deserialize(d).map(WireSessionConfig::into_config)
}

/// What the human's table shows (D-68).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableDisplay {
    /// Only what the human may see at a real table (D-23).
    #[default]
    Closed,
    /// Open display: every hand and the Skat are shown to the human
    /// ([`crate::OpenCards`]). The opponents and the live coach keep exactly
    /// their closed-table information; only God Mode (D-62) lets the coach
    /// use the real deal.
    Open,
}

impl TableDisplay {
    /// `true` for the closed table.
    pub fn is_closed(&self) -> bool {
        *self == TableDisplay::Closed
    }
}

/// Who the opponents are (D-40, D-41).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Opponents {
    /// Each opponent with its own level: index 0 is player 1 (left),
    /// index 1 player 2 (right).
    Levels([Level; 2]),
    /// One opponent, drawn per series, plays Strong but forgets played
    /// cards ([`Profile::GOLDFISH`]); the other plays Medium.
    Goldfish,
    /// Both opponents see every card before card play. In card play a
    /// computer declarer keeps seeing every card while its partner plays
    /// Strong; against the human declarer both defenders see every card.
    Mephisto,
    /// God Mode (D-62): the opponents play as in [`Opponents::Mephisto`],
    /// but the human sees every card ([`crate::OpenCards`]) and the coach
    /// evaluates the options in the real deal.
    GodMode,
    /// Both opponents play cards with the learned card-play model (#73)
    /// from their own seat's view; bidding, Skat and announcements, and
    /// every decision the model cannot take, fall back to Classic Strong.
    /// Without a model file they play Classic Strong throughout
    /// ([`crate::neural_model_available`]).
    Neural,
    /// Temporary exact-search opponent and live coach preview.
    Experimental,
}

impl Opponents {
    /// `true` if Mephisto decides for the opponents (Mephisto and God
    /// Mode).
    pub fn mephisto(self) -> bool {
        matches!(self, Opponents::Mephisto | Opponents::GodMode)
    }

    /// `true` in God Mode: the human and the coach see every card.
    pub fn god_mode(self) -> bool {
        self == Opponents::GodMode
    }
}

impl Default for SessionConfig {
    fn default() -> SessionConfig {
        SessionConfig {
            seed: 0,
            series: SeriesLength::Fixed(36),
            kontra_re: false,
            opponents: Opponents::Levels([Level::Medium; 2]),
            engine: OpponentEngine::Classic,
            display: TableDisplay::Closed,
        }
    }
}

impl SessionConfig {
    /// Reject an independent engine on a special table (legacy Neural is retained).
    pub fn validate(&self) -> Result<(), InvalidEngineConfig> {
        if !self.engine.is_classic()
            && !matches!(self.opponents,
            Opponents::Levels(levels) if !levels.contains(&Level::Rookie))
        {
            return Err(InvalidEngineConfig);
        }
        Ok(())
    }

    /// Includes the historical Neural table, whose semantics stay unchanged.
    pub fn uses_neural(&self) -> bool {
        !self.engine.is_classic() || self.opponents == Opponents::Neural
    }

    /// `true` if the human's table shows every card: an explicitly open
    /// display or God Mode (D-62, D-68).
    pub fn shows_all_cards(&self) -> bool {
        self.display == TableDisplay::Open || self.opponents.god_mode()
    }

    /// What the live coach analyses (D-68): the real deal only in God Mode,
    /// otherwise the human's own view, open display or not.
    pub fn coach_basis(&self) -> CoachBasis {
        if self.opponents.god_mode() {
            CoachBasis::RealDeal
        } else {
            CoachBasis::OwnView
        }
    }

    /// Level of `player` when every opponent has one; `None` for the
    /// human and in special table modes.
    pub fn level(&self, player: PlayerId) -> Option<Level> {
        match (self.opponents, player.0) {
            (Opponents::Levels(levels), 1 | 2) => Some(levels[player.index() - 1]),
            _ => None,
        }
    }
}

/// What a frontend asks the session to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Enter the optional hypothetical live Abstich question.
    StartLiveAbstich,
    /// Enter the Augen question at the last seat instead of the default one.
    StartLiveAugen,
    /// Enter the trick-safety question at the declarer's first or second seat
    /// instead of the default one.
    StartLiveTrickSafety,
    /// Enter the public-reading question before a lead instead of the default
    /// one.
    StartLivePublicReading,
    /// Name the side suit and seat of the public-reading question; echoes the
    /// decision boundary.
    SelectLivePublicReading((u64, u32, usize), skat_core::Suit, skat_core::Seat),
    /// Enter the follow-suit question before a lead instead of the default one.
    StartLiveFollowSuit,
    /// Name the side suit and other seat of the follow-suit question; echoes
    /// the decision boundary.
    SelectLiveFollowSuit((u64, u32, usize), skat_core::Suit, skat_core::Seat),
    /// Enter and present the trick-news question before a lead instead of the
    /// default one.
    StartLiveTrickNews,
    /// Enter the higher-Trumpf question at a declarer lead instead of the
    /// default one.
    StartLiveTrumpfStanding,
    /// Enter the partner-lead question at a defender's lead instead of the default one.
    StartLivePartnerLead,
    /// Enter the suit-exposure question at a Null declarer lead instead of the
    /// default one.
    StartLiveNullExposure,
    /// Enter the Augen-target question before a lead instead of the default one.
    StartLiveAugenTarget,
    /// Name the side and threshold of the Augen-target question.
    SelectLiveAugenTarget((u64, u32, usize), crate::LiveTarget),
    /// Enter the Trumpf-range question at a defender's lead instead of the
    /// default one.
    StartLiveTrumpfRange,
    /// Name the seat role and bound of the Trumpf-range question.
    SelectLiveTrumpfRange((u64, u32, usize), crate::LiveRange),
    /// Enter the Trumpf question at a declarer lead instead of the default one.
    StartLiveTrumpf,
    /// Enter the Spitzen and game-value question at an own Reizen decision.
    StartLiveHandValue,
    /// Name the Farbspiel or Grand of the Reizen question; echoes the
    /// decision boundary.
    SelectLiveHandValue((u64, u32, usize), skat_core::GameType),
    /// Enter the discard question at the own Drücken decision.
    StartLiveDiscard,
    /// Name the Farbspiel or Grand and two own cards of the Drücken question;
    /// echoes the decision boundary. Nothing is discarded.
    SelectLiveDiscard((u64, u32, usize), skat_core::GameType, skat_core::CardSet),
    /// Select this legal candidate without playing it.
    SelectLiveAbstich((u64, u32, usize), skat_core::Card),
    /// Respond to the exact selected opportunity.
    LiveAbstich(crate::LiveAbstichId, crate::LiveAbstichAction),
    /// Return from the optional screen without answering.
    CloseLiveAbstich,
    /// Deliberately enter the guided card-play dialogue.
    StartGuided,
    /// Respond to a specific guided decision; never plays a card.
    Guided(crate::GuidedId, crate::GuidedAction),
    /// A game action of the human player.
    Act(Action),
    /// Let the opponent whose turn it is make one move. Frontends call this
    /// at their own pace so the human can follow the opponents' moves.
    AdvanceOpponent,
    /// Deal the next game of the series.
    NextGame,
    /// End a free-play series between games.
    EndSeries,
    /// Change the coach settings; the game and the opponents are not
    /// affected. Allowed at any time.
    SetCoach(CoachSettings),
    /// Change the assistance settings (counting aid, quiz); the game is not
    /// affected. Allowed at any time. Switching the quiz off drops a
    /// pending question.
    SetAssist(AssistSettings),
    /// Answer the pending quiz question with a number. Not a game action:
    /// the game and the human's turn are unchanged.
    AnswerQuiz(u8),
    /// Skip the pending quiz question; the answer is shown.
    SkipQuiz,
    /// Restore exact frozen help without releasing the question hold.
    RestoreQuizHelp,
    /// Ask the coach about the current decision of the human.
    RequestAdvice,
    /// Ask the coach for a concrete card at the declarer's opening lead of a
    /// Farbspiel with a choice of cards (#720). Only offered there
    /// ([`crate::CoachView::lead_available`]); the card is never played.
    RequestLead,
    /// Show the plan for the whole game at the current card decision
    /// ([`crate::CoachView::plan_available`], #833).
    RequestGamePlan,
    /// Ask for Kontra or Re advice at an own Kontra or Re decision (#754):
    /// the call, the own cards that decide it and one reason. Never says it.
    RequestKontraAdvice,
    /// Ask for the bid limit, game and Hand or pickup for the own ten
    /// cards at a Reizen decision (#731); not a game action.
    RequestBiddingAdvice,
    /// Ask for declaration advice at the Ansage (#741).
    RequestDeclarationAdvice,
    /// Put the coach's advice for the current decision away until the next
    /// decision or a new request; the game, the settings and the analyses
    /// are unchanged. Nothing is ever forced on the player.
    SkipAdvice,
    /// Play the action the warning held back, exactly once.
    ProceedAnyway,
    /// Withdraw the held action and decide again; the game is unchanged.
    Reconsider,
}

/// What happened. Contains only information the human may see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppEvent {
    /// Live question snapshot changed; consume `live_abstich_observations`.
    LiveAbstich,
    /// Explicit guided dialogue progress; in-memory consumer boundary only.
    Guided(crate::GuidedEvent),
    /// A new game was dealt.
    GameStarted {
        /// Game number in the series, from 1.
        number: u32,
        /// Dealer.
        dealer: PlayerId,
    },
    /// A game event from the rule engine (public information only). Its
    /// seats map to players through [`TableView::players`].
    Game {
        /// The event.
        event: Event,
        /// Player who acted or is named in the event, if any.
        player: Option<PlayerId>,
    },
    /// The game was finished or thrown in and entered on the score sheet.
    GameRecorded {
        /// The new line of the score sheet.
        record: GameRecord,
    },
    /// The series is over.
    SeriesFinished {
        /// Number of games played.
        games: u32,
    },
    /// The coach held back or released a human action.
    Coach(CoachEvent),
    /// A quiz question was settled.
    Quiz(QuizFeedback),
    /// Assistance-aware retrieval transition; stable ID for deduplication.
    Retrieval(crate::quiz::RetrievalEvent),
}

/// Why a command was rejected. The session is unchanged after an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppError {
    /// Candidate or response no longer belongs to the active live question.
    StaleLiveAbstich,
    /// The guided response belongs to another decision/session.
    StaleGuided,
    /// The guided dialogue is not offered here: the declarer's Farbspiel
    /// opening lead has the requested recommendation instead (#720).
    GuidedUnavailable,
    /// No opening-lead recommendation is available at this decision.
    NoLeadRecommendation,
    /// No own card decision with a plan for the whole game.
    NoGamePlan,
    /// This is no Kontra or Re decision.
    NoKontraDecision,
    /// The rule engine rejected the action.
    Rule(RuleError),
    /// It is an opponent's turn.
    NotYourTurn,
    /// It is not an opponent's turn.
    NoOpponentToMove,
    /// The opponent move was computed for an earlier position.
    StaleOpponentMove,
    /// The current game is not over yet.
    GameInProgress,
    /// The series is over; start a new session.
    SeriesFinished,
    /// Only a free-play series can be ended by the player.
    NotFreePlay,
    /// The human has no decision to take right now.
    NoDecision,
    /// Bidding advice is only possible at a Reizen decision.
    NotBidding,
    /// Declaration advice is only possible at an Ansage decision.
    NotAnnouncing,
    /// The coach is off.
    CoachOff,
    /// No action is held back by the coach.
    NothingPending,
    /// An action is held back by the coach: proceed or reconsider first.
    ActionPending,
    /// The coach result was computed for an earlier position or budget.
    StaleCoachResult,
    /// A quiz question is pending: answer or skip it first (or switch the
    /// quiz off). Neither a game action nor coach help is possible.
    QuestionPending,
    /// There is no pending quiz question.
    NoQuestion,
    /// A practice attempt is exactly one game: it never deals another game
    /// or ends a series. Return to the live series instead.
    PracticeAttempt,
}

/// An opponent decision to compute, possibly on another thread so the
/// frontend stays responsive. It holds the opponent's own view, which the
/// frontend cannot read.
#[derive(Clone, Debug)]
pub struct OpponentJob {
    level: Option<Level>,
    brain: Brain,
    position: Position,
}

/// How an opponent decides, with exactly the information it may use.
#[derive(Clone, Debug)]
enum Brain {
    Experimental(skat_ai::ExperimentalOpponent, Box<skat_core::PlayerView>),
    /// From its own seat's view (D-23).
    Fair(Opponent, Box<skat_core::PlayerView>),
    /// With every card known (Mephisto, D-41).
    Mephisto(Box<Game>),
    /// From its own seat's view with the learned model (D-07, D-23).
    Neural(Box<NeuralOpponent>, Box<skat_core::PlayerView>),
    Hybrid(Box<HybridOpponent>, Box<skat_core::PlayerView>),
}

/// Identifies the position an opponent move was computed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Position {
    lineage: u64,
    number: u32,
    actions: usize,
    player: u8,
}

impl OpponentJob {
    /// Player who decides.
    pub fn player(&self) -> PlayerId {
        PlayerId(self.position.player)
    }

    /// Level of that player for ordinary Classic/Neural tables; `None` in
    /// special table modes.
    pub fn level(&self) -> Option<Level> {
        self.level
    }

    /// `true` if this decision is taken with every card known.
    pub fn sees_all_cards(&self) -> bool {
        matches!(self.brain, Brain::Mephisto(_))
    }

    /// Lets the opponent sample at most `samples` distributions before card
    /// play ([`Opponent::limit_plan`]); opponents that do not plan ignore it.
    pub fn limit_plan(&mut self, samples: u32) {
        match &mut self.brain {
            Brain::Fair(opponent, _) => opponent.limit_plan(samples),
            Brain::Neural(opponent, _) => opponent.classic.limit_plan(samples),
            Brain::Hybrid(opponent, _) => opponent.plan_limit = Some(samples),
            Brain::Experimental(..) | Brain::Mephisto(_) => {}
        }
    }

    /// Everything the decision depends on except the session lineage
    /// (crate tests only).
    #[cfg(test)]
    pub(crate) fn decision_input(&self) -> String {
        let p = self.position;
        format!(
            "{:?}|{:?}|{}|{}|{}",
            self.level, self.brain, p.number, p.actions, p.player
        )
    }

    /// Computes the decision. `cancel` stops the analysis early; the move
    /// is then chosen from what was finished, or by the rules of thumb,
    /// and is always legal.
    pub fn run(&self, cancel: Option<&Cancel>) -> OpponentMove {
        self.run_explained(cancel).0
    }

    /// Computes a move and exposes its decision-level Neural fallback reason.
    pub fn run_explained(
        &self,
        cancel: Option<&Cancel>,
    ) -> (OpponentMove, Option<skat_nn::Fallback>) {
        let (decision, neural_fallback) = if let Brain::Neural(opponent, view) = &self.brain {
            let explained = opponent
                .decide_explained(view, cancel)
                .expect("legal decision");
            (explained.decision, explained.fallback)
        } else {
            (
                match &self.brain {
                    Brain::Experimental(o, v) => o.decide(v, cancel),
                    Brain::Fair(opponent, view) => opponent.decide(view, cancel),
                    Brain::Mephisto(game) => Mephisto.decide(game, cancel),
                    Brain::Neural(..) => unreachable!(),
                    Brain::Hybrid(opponent, view) => {
                        opponent.decide_explained(view, cancel).map(|d| d.decision)
                    }
                }
                .expect("an opponent always finds a legal action"),
                None,
            )
        };
        (
            OpponentMove {
                position: self.position,
                action: decision.action,
            },
            neural_fallback,
        )
    }
}

/// A computed opponent move, to be passed to [`Session::finish_opponent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpponentMove {
    position: Position,
    action: Action,
}

#[cfg(test)]
thread_local! {
    /// Fixture tests of recorded routes replay opponents that decide Hand,
    /// pickup and announcement by the rules of thumb (the levels before #777,
    /// `skat_ai::Profile::without_plan`); set per test thread.
    pub(crate) static RULES_PREPLAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The same for routes recorded while the levels still bid by the points
    /// formula (before #804); they keep the hand evaluation of #777.
    pub(crate) static POINTS_BIDDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The Classic opponent of `level`.
fn classic(level: Level, seed: u64) -> Opponent {
    #[cfg(test)]
    if RULES_PREPLAY.get() {
        return Opponent::rules_declaring(level, seed);
    }
    #[cfg(test)]
    if POINTS_BIDDING.get() {
        let mut opponent = Opponent::new(level, seed);
        opponent.profile.bidding = None;
        return opponent;
    }
    Opponent::new(level, seed)
}

/// Stream of the bidding advice's sampling seed, apart from the coach's.
const BIDDING_STREAM: u64 = 0x6269_6464_696e_6731;

/// A running series. All randomness comes from the configured seed, so the
/// same seed and the same human commands give the same series.
#[derive(Clone, Debug)]
pub struct Session {
    config: SessionConfig,
    neural: Option<crate::neural::FrozenNeural>,
    /// Source of the per-deal seeds.
    rng: ChaCha8Rng,
    /// Source of the opponents' seeds: another stream, so they reveal
    /// nothing about the deals.
    ai_rng: ChaCha8Rng,
    /// Seeds of players 1 and 2 for the current game.
    ai_seeds: [u64; 2],
    /// The forgetful opponent in the Goldfish mode, drawn per series.
    goldfish: PlayerId,
    /// Actions applied in the current game.
    actions: usize,
    pub(crate) game: Game,
    game_seed: u64,
    number: u32,
    pub(crate) dealer: PlayerId,
    sheet: ScoreSheet,
    recording: GameRecording,
    recordings: Vec<GameRecording>,
    finished: bool,
    /// Unique per session and practice attempt, so opponent moves and coach
    /// results never cross between sessions at equal positions (D-66, D-68).
    lineage: u64,
    /// `true` for an isolated practice attempt ([`Session::start_practice`]).
    practice: bool,
    /// The live coach; it never influences deals or opponents.
    pub(crate) coach: CoachState,
    /// The counting aid and quiz; they never influence deals or opponents.
    pub(crate) quiz: QuizState,
    pub(crate) guided: Option<crate::guided::GuidedState>,
    pub(crate) live_abstich: crate::live_abstich::LiveAbstichState,
    /// A settled live question whose card was played (#558); in memory only.
    pub(crate) live_compare: Option<crate::live_abstich::LiveCompare>,
    /// The frontend offers the live observation step (#546); off by default.
    pub(crate) live_observation_step: bool,
    /// The on-request bidding advice (#731); never influences the game.
    pub(crate) bidding: crate::bidding_advice::BiddingAdviceState,
}

impl Session {
    /// Starts a series and deals its first game. In the first game the
    /// human is Vorhand (player 2 deals).
    pub fn new(config: SessionConfig) -> Session {
        Self::try_new(config).expect("valid session configuration")
    }

    /// Validated creation for directly constructed, potentially untrusted settings.
    pub fn try_new(config: SessionConfig) -> Result<Session, InvalidEngineConfig> {
        config.validate()?;
        let neural = config
            .uses_neural()
            .then(|| crate::neural::FrozenNeural::load_for(&config).configured(&config));
        let mut rng = ChaCha8Rng::seed_from_u64(config.seed);
        let game_seed = rng.next_u64();
        let mut ai_rng = ChaCha8Rng::seed_from_u64(config.seed);
        ai_rng.set_stream(1);
        let goldfish = PlayerId(1 + (ai_rng.next_u64() % 2) as u8);
        let ai_seeds = [ai_rng.next_u64(), ai_rng.next_u64()];
        // The coach's own stream: its seed reveals nothing about the deals
        // and leaves the opponents' seeds untouched.
        let mut coach_rng = ChaCha8Rng::seed_from_u64(config.seed);
        coach_rng.set_stream(2);
        // Another stream for the quiz.
        let mut quiz_rng = ChaCha8Rng::seed_from_u64(config.seed);
        quiz_rng.set_stream(3);
        Ok(Session {
            neural: neural.clone(),
            config,
            rng,
            ai_rng,
            ai_seeds,
            goldfish,
            actions: 0,
            game: Game::new(game_seed, rule_config(config)),
            game_seed,
            number: 1,
            dealer: PlayerId(2),
            sheet: ScoreSheet::default(),
            recording: GameRecording::start(
                RecordingContext {
                    application_version: env!("CARGO_PKG_VERSION").into(),
                    neural: neural.as_ref().map(|n| n.provenance.clone()),
                    session: config,
                    number: 1,
                    dealer: PlayerId(2),
                    opponent_seeds: ai_seeds,
                    goldfish: (config.opponents == Opponents::Goldfish).then_some(goldfish),
                    totals: None,
                },
                game_seed,
                rule_config(config),
            ),
            recordings: Vec::new(),
            finished: matches!(config.series, SeriesLength::Fixed(0)),
            lineage: next_lineage(),
            practice: false,
            coach: CoachState::new(
                coach_rng.next_u64(),
                config.opponents == Opponents::Experimental,
            ),
            quiz: QuizState::new(quiz_rng.next_u64()),
            guided: None,
            live_abstich: Default::default(),
            live_compare: None,
            live_observation_step: false,
            bidding: Default::default(),
        })
    }

    /// Frozen model identity or load failure; absent for a Classic/special table.
    pub fn neural_provenance(&self) -> Option<&crate::NeuralProvenance> {
        self.neural.as_ref().map(|n| &n.provenance)
    }

    /// Settings of this session.
    pub fn config(&self) -> SessionConfig {
        self.config
    }

    /// Seed of the current deal (for "same deal again", D-06).
    pub fn game_seed(&self) -> u64 {
        self.game_seed
    }

    /// The human's view of the table; with an open display or in God Mode
    /// with every card ([`TableView::open_cards`], D-62, D-68).
    pub fn view(&self) -> TableView {
        let human_seat = PlayerId::HUMAN.seat(self.dealer);
        let view = self.game.view(human_seat);
        let open_cards = self.displayed_cards(view.contract.map(|c| c.game));
        let mut table = build_view(
            &self.config,
            self.number,
            self.dealer,
            &self.sheet,
            self.finished,
            self.opponent_to_move(),
            &view,
            open_cards,
            self.is_practice(),
            if self.quiz.withhold_coach() || self.guided.is_some() || self.live_abstich.open {
                // The answer must not leak through a hint or a note.
                {
                    let mut c = CoachView::withheld(self.coach.settings);
                    if self.guided.is_some() {
                        c.pending = self.coach.pending.clone();
                    }
                    c
                }
            } else {
                self.coach.view(
                    self.human_decision(),
                    self.game.current_seat().is_none(),
                    &view,
                )
            },
            {
                let mut aid = self.quiz.view(&view, self.dealer);
                if self.guided.is_some() || self.live_abstich.open {
                    aid.counting = crate::CountingState::Off;
                    aid.quiz.feedback = None;
                }
                aid
            },
        );
        // The game is over: the Skat is turned up beside the result.
        if matches!(view.phase, Phase::Beendet | Phase::Eingepasst) {
            let skat = self.game.omniscient_view().skat;
            table.end_skat = Some(sort_hand(skat, view.contract.map(|c| c.game)));
        }
        // Asked for explicitly at this decision; held back like every other
        // answer while a question or a dialogue is open.
        if !(self.quiz.withhold_coach() || self.guided.is_some() || self.live_abstich.open) {
            table.bidding_advice = self.bidding.view(self.human_decision());
        }
        table
    }

    /// What the score sheet shows of the series standing (#796): gaps to
    /// first place, games left and, with the coach on, the learner's chance of
    /// finishing first in words. `None` in a free series and in practice.
    pub fn series_standing(&self) -> Option<crate::SeriesStanding> {
        crate::SeriesContext::from_session(self).map(|context| {
            context.sheet_standing(self.coach.settings.level != crate::CoachLevel::Off)
        })
    }

    /// Display path (D-68): every card for the human's table with an open
    /// display or in God Mode. Returns display data only, which no analysis
    /// accepts; it never feeds the coach or the opponents.
    fn displayed_cards(&self, game: Option<skat_core::GameType>) -> Option<OpenCards> {
        self.config
            .shows_all_cards()
            .then(|| open_cards(&self.game.omniscient_view(), self.dealer, game))
    }

    /// Analysis path (D-62, D-68): the whole deal for the live coach, only in
    /// God Mode ([`CoachBasis::RealDeal`]). The display choice is never
    /// consulted, so an open display keeps the closed-view coach.
    fn coach_known_deal(&self) -> Option<OmniscientView> {
        (self.config.coach_basis() == CoachBasis::RealDeal).then(|| self.game.omniscient_view())
    }

    /// Coach settings.
    pub fn coach_settings(&self) -> CoachSettings {
        self.coach.settings
    }

    /// Sets the work budget of coach analyses (default
    /// [`Budget::INTERACTIVE`]); for tests and benchmarks. Results computed
    /// with another budget are not used.
    pub fn set_coach_budget(&mut self, budget: Budget) {
        self.coach.budget = budget;
    }

    /// Opt-in learned ordering of queued debriefing reviews. `None` restores
    /// Classic FIFO. No decision is dropped, and every displayed moment still
    /// requires ordinary analysis. Pending ordinary results remain valid.
    pub fn set_debrief_model(&mut self, model: Option<std::sync::Arc<skat_nn::NeuralModel>>) {
        self.coach.set_review_model(model);
    }

    /// Enables optional ordering with the bundled model, or restores Classic
    /// FIFO. A missing/invalid model leaves Classic active.
    pub fn set_learned_debrief(&mut self, enabled: bool) {
        self.set_debrief_model(enabled.then(crate::neural_model).and_then(Result::ok));
    }

    /// Whether a learned review-ordering model is selected (default: false).
    pub fn debrief_model_enabled(&self) -> bool {
        self.coach.review_model_enabled()
    }

    /// Work budget of coach analyses.
    pub fn coach_budget(&self) -> Budget {
        self.coach.budget
    }

    /// The current decision of the human, if any.
    pub(crate) fn human_decision(&self) -> Option<DecisionKey> {
        let seat = self.game.current_seat()?;
        (!self.finished && PlayerId::on_seat(seat, self.dealer).is_human()).then_some(DecisionKey {
            lineage: self.lineage,
            number: self.number,
            actions: self.actions,
        })
    }

    /// The coach analysis due now: for the human's current decision if the
    /// coach needs one and has none yet, otherwise for the oldest own
    /// decision played before its analysis finished (note and debriefing,
    /// [`CoachJob::is_review`]). Compute it with [`CoachJob::run`] (on any
    /// thread) and pass the result to [`Session::finish_coach`]. It holds
    /// only the human's view, in God Mode also the whole deal (D-62); never with an
    /// open display alone (D-68).
    pub fn coach_job(&self) -> Option<CoachJob> {
        if let Some(g) = &self.guided
            && g.permitted_dialogue()
        {
            return g
                .permitted_estimate_input()
                .map(|(key, view)| self.coach.job(key, view, None, None));
        }
        if let Some(key) = self.human_decision()
            && self.coach.wanted(key)
            && self.coach.result(key).is_none()
        {
            let seat = PlayerId::HUMAN.seat(self.dealer);
            return Some(self.coach.job(
                key,
                self.game.view(seat),
                self.coach_known_deal(),
                self.human_standing(),
            ));
        }
        self.coach.review_job()
    }

    /// The bidding-advice analysis due now, if the human asked for it at the
    /// current Reizen decision. Compute it with [`BiddingAdviceJob::run`] (on
    /// any thread) and pass the result to [`Session::finish_bidding_advice`].
    /// It holds only the human's permitted view, also in God Mode.
    pub fn bidding_advice_job(&self) -> Option<BiddingAdviceJob> {
        let key = self.human_decision().filter(|&k| self.bidding.due(k))?;
        let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
        let seed = skat_coach::decision_seed(self.coach.seed ^ BIDDING_STREAM, &view);
        Some(BiddingAdviceJob::new(
            key,
            view,
            self.coach.budget,
            seed,
            self.human_standing(),
        ))
    }

    /// A score sheet of one earlier game with these totals (by player).
    #[cfg(test)]
    pub(crate) fn seed_totals(&mut self, totals: [i32; 3]) {
        self.sheet.push(crate::GameRecord {
            number: 0,
            dealer: PlayerId(1),
            declarer: None,
            contract: None,
            bid: 0,
            result: None,
            points: totals,
            totals: [0; 3],
        });
    }

    /// The position of the next own decision.
    #[cfg(test)]
    pub(crate) fn coach_position(&self) -> usize {
        self.actions
    }

    /// The public series standing seen by the learner; `None` outside a
    /// running fixed-length series.
    fn human_standing(&self) -> Option<skat_analysis::series_odds::Standing> {
        crate::SeriesContext::from_session(self)
            .and_then(|context| context.standing(PlayerId::HUMAN))
    }

    /// Takes a finished bidding-advice analysis; stale results are rejected.
    pub fn finish_bidding_advice(
        &mut self,
        result: BiddingAdviceResult,
    ) -> Result<Vec<AppEvent>, AppError> {
        let key = self.human_decision().ok_or(AppError::StaleCoachResult)?;
        if !self.bidding.accept(key, result) {
            return Err(AppError::StaleCoachResult);
        }
        Ok(Vec::new())
    }

    /// Oldest pending review independently of the current foreground request.
    /// Uses the same permitted snapshot and optional review ordering as `coach_job`.
    pub fn coach_review_job(&self) -> Option<CoachJob> {
        if self.guided.as_ref().is_some_and(|g| g.permitted_dialogue()) {
            return None;
        }
        self.coach.review_job()
    }

    /// The next comparison of an own bidding, Hand or declaration decision
    /// with the advice (#760), due once the card reviews are finished. Run it
    /// like a review job and pass the result to [`Session::finish_coach`]; the
    /// post-game review is complete only after all of them.
    pub fn coach_pre_play_job(&self) -> Option<CoachJob> {
        if self.guided.as_ref().is_some_and(|g| g.permitted_dialogue()) {
            return None;
        }
        self.coach.pre_play_job()
    }

    /// The weaker card plays of the finished reviews with a better card named
    /// by the debrief, for the learning history (#743). Empty while the coach
    /// is off, in God Mode and for plays whose debrief was unclear.
    pub fn coach_mistakes(&self) -> Vec<crate::StoredMistake> {
        self.coach.mistakes()
    }

    /// The own pre-play decisions of the finished game with a clear gap, as
    /// drill positions for the learning history (#797). Empty while the coach
    /// is off, in God Mode and for incomplete reviews.
    pub fn coach_pre_moments(&self) -> Vec<crate::PreMoment> {
        self.coach.pre_moments()
    }

    /// The finished coach analysis of the human's current decision, with
    /// the full ranking. For tools and tests only: frontends show the
    /// [`crate::CoachView`], which never names the best option before the
    /// move (D-49).
    pub fn coach_result(&self) -> Option<&CoachResult> {
        self.coach.result(self.human_decision()?)
    }

    /// Stores a coach result for the decision it was computed for. If the
    /// warning held an action back waiting for it, the action is now either
    /// played (not weak, or no finished analysis to judge it) or held with
    /// a warning. Fails without changes if the decision changed meanwhile.
    pub fn finish_coach(&mut self, result: CoachResult) -> Result<Vec<AppEvent>, AppError> {
        if let Some(g) = &mut self.guided {
            let captured = g.capture(&result, self.coach.budget);
            if g.permitted_dialogue() && result.permitted_only() {
                // Keep these closed-view estimates scoped to this dialogue;
                // ordinary God Mode advice retains its own provenance.
                return if captured {
                    Ok(Vec::new())
                } else {
                    Err(AppError::StaleCoachResult)
                };
            }
        }
        if result.is_preview() {
            let key = self.human_decision().ok_or(AppError::StaleCoachResult)?;
            if !self.coach.accept_preview(key, result) {
                return Err(AppError::StaleCoachResult);
            }
            return Ok(Vec::new());
        }
        if self.coach.accept_review(&result) {
            return Ok(Vec::new());
        }
        let key = self.human_decision().ok_or(AppError::StaleCoachResult)?;
        if !self.coach.accept(key, result) {
            return Err(AppError::StaleCoachResult);
        }
        match self.coach.pending.clone() {
            Some(Pending::Checking { .. }) if self.quiz.is_pending() => {
                self.coach.pending = None;
                Ok(Vec::new())
            }
            Some(Pending::Checking { action }) => self.check(key, action),
            _ => Ok(Vec::new()),
        }
    }

    /// The warning check of a human action at `key`: plays it, holds it
    /// until the analysis is finished, or holds it with a warning.
    fn check(&mut self, key: DecisionKey, action: Action) -> Result<Vec<AppEvent>, AppError> {
        if !self.coach.settings.warnings {
            return self.play_own(key, action);
        }
        // Reject illegal actions before holding them back.
        self.game.validate(action).map_err(AppError::Rule)?;
        if self.coach.result(key).is_none() {
            self.coach.pending = Some(Pending::Checking { action });
            return Ok(vec![AppEvent::Coach(CoachEvent::Checking { action })]);
        }
        match self.coach.warning(key, action) {
            Some(warning) => {
                self.coach.pending = Some(Pending::Warning {
                    action,
                    warning: Box::new(warning),
                });
                Ok(vec![AppEvent::Coach(CoachEvent::Warned { action })])
            }
            None => self.play_own(key, action),
        }
    }

    /// Plays the human's own action at `key`; the coach keeps it for the
    /// note after the move and the debriefing (D-49).
    pub(crate) fn play_own(
        &mut self,
        key: DecisionKey,
        action: Action,
    ) -> Result<Vec<AppEvent>, AppError> {
        self.game.validate(action).map_err(AppError::Rule)?;
        let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
        let context = DecisionContext::new(key, self.dealer, &view, action);
        let standing = self.human_standing();
        self.coach
            .record(key, &view, self.coach_known_deal(), context, standing);
        self.apply(action)
    }

    /// `true` if an opponent has to act.
    pub fn opponent_to_move(&self) -> bool {
        !self.finished
            && self
                .game
                .current_seat()
                .is_some_and(|s| !PlayerId::on_seat(s, self.dealer).is_human())
    }

    /// The opponent decision due now, if an opponent has to act. Compute it
    /// with [`OpponentJob::run`] (on any thread) and apply the result with
    /// [`Session::finish_opponent`].
    pub fn opponent_job(&self) -> Option<OpponentJob> {
        if !self.opponent_to_move() {
            return None;
        }
        let seat = self.game.current_seat()?;
        let player = PlayerId::on_seat(seat, self.dealer);
        let seed = self.ai_seeds[player.index() - 1];
        // A fair opponent sees only its own seat's view (D-23).
        let fair = |opponent: Opponent| Brain::Fair(opponent, Box::new(self.game.view(seat)));
        let brain = match self.config.opponents {
            Opponents::Levels(_) if self.config.engine == OpponentEngine::Hybrid => {
                let level = self.config.level(player).unwrap();
                let mut opponent =
                    HybridOpponent::new(self.neural.as_ref().unwrap().model.clone(), seed);
                opponent.level = level;
                opponent.budget = level.profile().budget.unwrap_or(Budget {
                    samples: 1,
                    nodes_per_task: Budget::INTERACTIVE.nodes_per_task,
                });
                Brain::Hybrid(Box::new(opponent), Box::new(self.game.view(seat)))
            }
            Opponents::Levels(_) if self.config.uses_neural() => self.neural_brain(seat, seed),
            Opponents::Levels(levels) => fair(classic(levels[player.index() - 1], seed)),
            Opponents::Goldfish if player == self.goldfish => fair(Opponent {
                profile: Profile::GOLDFISH,
                seed,
            }),
            Opponents::Goldfish => fair(Opponent::new(Level::Medium, seed)),
            Opponents::Experimental => Brain::Experimental(
                skat_ai::ExperimentalOpponent {
                    seed,
                    samples: skat_ai::ExperimentalOpponent::SAMPLES,
                },
                Box::new(self.game.view(seat)),
            ),
            Opponents::Neural => self.neural_brain(seat, seed),
            Opponents::Mephisto | Opponents::GodMode => {
                let declarer = self.game.declarer();
                let partner = self.game.phase() == Phase::Spiel
                    && declarer.is_some_and(|d| {
                        d != seat && !PlayerId::on_seat(d, self.dealer).is_human()
                    });
                if partner {
                    fair(Opponent::new(Level::Strong, seed))
                } else {
                    Brain::Mephisto(Box::new(self.game.clone()))
                }
            }
        };
        Some(OpponentJob {
            level: self.config.level(player),
            brain,
            position: Position {
                lineage: self.lineage,
                number: self.number,
                actions: self.actions,
                player: player.0,
            },
        })
    }

    /// Applies an opponent move computed by [`OpponentJob::run`]. Fails
    /// without changes if the position changed in the meantime.
    pub fn finish_opponent(&mut self, mv: OpponentMove) -> Result<Vec<AppEvent>, AppError> {
        if self.finished {
            return Err(AppError::SeriesFinished);
        }
        match self.opponent_job() {
            Some(job) if job.position == mv.position => self.apply(mv.action),
            Some(_) => Err(AppError::StaleOpponentMove),
            None => Err(AppError::NoOpponentToMove),
        }
    }

    fn neural_brain(&self, seat: Seat, seed: u64) -> Brain {
        let frozen = self.neural.as_ref().expect("frozen at creation");
        let level = if frozen.provenance.uses_levels() {
            self.config
                .level(PlayerId::on_seat(seat, self.dealer))
                .unwrap_or(Level::Strong)
        } else {
            Level::Strong
        };
        let choice = if frozen.provenance.uses_levels() {
            skat_nn::Choice::Level(match level {
                Level::Easy => skat_nn::PolicyLevel::Easy,
                Level::Medium => skat_nn::PolicyLevel::Medium,
                Level::Strong => skat_nn::PolicyLevel::Strong,
                Level::Rookie => unreachable!("validated Neural level"),
            })
        } else {
            skat_nn::Choice::Policy
        };
        Brain::Neural(
            Box::new(
                NeuralOpponent::new(
                    self.neural
                        .as_ref()
                        .expect("frozen at creation")
                        .model
                        .clone(),
                    Opponent::new(level, seed),
                )
                .with_choice(choice),
            ),
            Box::new(self.game.view(seat)),
        )
    }

    /// Runs opponent moves until the human has to act or the game is over.
    pub fn run_opponents(&mut self) -> Vec<AppEvent> {
        let mut events = Vec::new();
        while self.opponent_to_move() {
            events.extend(
                self.execute(Command::AdvanceOpponent)
                    .expect("opponent can move"),
            );
        }
        events
    }

    /// Executes a command. On error nothing changes.
    pub fn execute(&mut self, command: Command) -> Result<Vec<AppEvent>, AppError> {
        match command {
            Command::StartLiveAbstich => return self.start_live_abstich(),
            Command::StartLiveAugen => return self.start_live_augen(),
            Command::StartLiveTrickSafety => return self.start_live_trick_safety(),
            Command::StartLivePublicReading => return self.start_live_public_reading(),
            Command::SelectLivePublicReading(boundary, suit, seat) => {
                return self.select_live_public_reading(boundary, suit, seat);
            }
            Command::StartLiveFollowSuit => return self.start_live_follow_suit(),
            Command::SelectLiveFollowSuit(boundary, suit, seat) => {
                return self.select_live_follow_suit(boundary, suit, seat);
            }
            Command::StartLiveTrickNews => return self.start_live_trick_news(),
            Command::StartLiveTrumpfStanding => return self.start_live_trumpf_standing(),
            Command::StartLivePartnerLead => return self.start_live_partner_lead(),
            Command::StartLiveNullExposure => return self.start_live_null_exposure(),
            Command::StartLiveAugenTarget => return self.start_live_augen_target(),
            Command::SelectLiveAugenTarget(boundary, target) => {
                return self.select_live_augen_target(boundary, target);
            }
            Command::StartLiveTrumpfRange => return self.start_live_trumpf_range(),
            Command::SelectLiveTrumpfRange(boundary, range) => {
                return self.select_live_trumpf_range(boundary, range);
            }
            Command::StartLiveTrumpf => return self.start_live_trumpf(),
            Command::StartLiveHandValue => return self.start_live_hand_value(),
            Command::SelectLiveHandValue(boundary, game) => {
                return self.select_live_hand_value(boundary, game);
            }
            Command::StartLiveDiscard => return self.start_live_discard(),
            Command::SelectLiveDiscard(boundary, game, cards) => {
                return self.select_live_discard(boundary, game, cards);
            }
            Command::SelectLiveAbstich(boundary, card) => {
                return self.select_live_abstich(boundary, card);
            }
            Command::LiveAbstich(id, action) => return self.respond_live_abstich(id, action),
            Command::CloseLiveAbstich => {
                self.live_abstich.open = false;
                return Ok(Vec::new());
            }
            _ => {}
        }
        if self.live_abstich.open
            && !matches!(command, Command::SetCoach(_) | Command::SetAssist(_))
        {
            return Err(AppError::QuestionPending);
        }
        if let Command::SetCoach(settings) = command {
            self.coach.settings = settings;
            if settings.level == crate::CoachLevel::Off {
                self.guided = None;
            }
            if !settings.warnings {
                // Nothing to check any more: the held action is withdrawn,
                // never played behind the human's back.
                self.coach.pending = None;
            }
            return Ok(Vec::new());
        }
        if let Command::SetAssist(settings) = command {
            self.guided = None;
            self.quiz.set(settings);
            self.refresh_quiz();
            if self.quiz.is_pending()
                && matches!(self.coach.pending, Some(Pending::Checking { .. }))
            {
                // A question now holds the decision: the action waiting
                // for the coach check is withdrawn, never played later.
                self.coach.pending = None;
            }
            return Ok(self
                .quiz
                .take_events()
                .into_iter()
                .map(AppEvent::Retrieval)
                .collect());
        }
        if let Command::Guided(id, action) = command {
            let g = self.guided.as_mut().ok_or(AppError::StaleGuided)?;
            let close = g.action(id, action, self.coach.settings.show_figures)?;
            let event = g.event(Some(action));
            if close {
                self.guided = None;
            }
            return Ok(vec![AppEvent::Guided(event)]);
        }
        if self.finished {
            return Err(AppError::SeriesFinished);
        }
        if self.is_practice() && matches!(command, Command::NextGame | Command::EndSeries) {
            return Err(AppError::PracticeAttempt);
        }
        if self.quiz.is_pending()
            && matches!(
                command,
                Command::Act(_)
                    | Command::RequestAdvice
                    | Command::RequestLead
                    | Command::RequestGamePlan
                    | Command::RequestKontraAdvice
                    | Command::RequestBiddingAdvice
                    | Command::RequestDeclarationAdvice
                    | Command::SkipAdvice
                    | Command::ProceedAnyway
                    | Command::Reconsider
            )
        {
            return Err(AppError::QuestionPending);
        }
        match command {
            Command::StartLiveAbstich
            | Command::StartLiveAugen
            | Command::StartLiveTrickSafety
            | Command::StartLivePublicReading
            | Command::SelectLivePublicReading(..)
            | Command::StartLiveFollowSuit
            | Command::SelectLiveFollowSuit(..)
            | Command::StartLiveTrickNews
            | Command::StartLiveTrumpfStanding
            | Command::StartLivePartnerLead
            | Command::StartLiveNullExposure
            | Command::StartLiveAugenTarget
            | Command::SelectLiveAugenTarget(..)
            | Command::StartLiveTrumpfRange
            | Command::SelectLiveTrumpfRange(..)
            | Command::StartLiveTrumpf
            | Command::StartLiveHandValue
            | Command::SelectLiveHandValue(..)
            | Command::StartLiveDiscard
            | Command::SelectLiveDiscard(..)
            | Command::SelectLiveAbstich(..)
            | Command::LiveAbstich(..)
            | Command::CloseLiveAbstich => unreachable!("handled above"),
            Command::StartGuided => {
                if self.coach.settings.level == crate::CoachLevel::Off {
                    return Err(AppError::CoachOff);
                }
                if self.quiz.is_pending() {
                    return Err(AppError::QuestionPending);
                }
                if self.coach.pending.is_some() {
                    return Err(AppError::ActionPending);
                }
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
                if skat_coach::play::is_opening_lead(&view) {
                    return Err(AppError::GuidedUnavailable);
                }
                self.guided = Some(crate::guided::GuidedState::new(
                    key,
                    &view,
                    self.coach.result(key).cloned(),
                ));
                Ok(vec![AppEvent::Guided(
                    self.guided.as_mut().expect("just entered").event(None),
                )])
            }
            Command::Guided(..) => unreachable!("handled before game-finished guard"),
            Command::SetAssist(_) => unreachable!("handled above"),
            Command::AnswerQuiz(answer) => self.settle_quiz(Some(answer)),
            Command::SkipQuiz => self.settle_quiz(None),
            Command::RestoreQuizHelp => {
                if !self.quiz.restore_help() {
                    return Err(AppError::NoQuestion);
                }
                Ok(self
                    .quiz
                    .take_events()
                    .into_iter()
                    .map(AppEvent::Retrieval)
                    .collect())
            }
            Command::Act(action) => {
                let seat = self.game.current_seat();
                if seat.is_some_and(|s| !PlayerId::on_seat(s, self.dealer).is_human()) {
                    return Err(AppError::NotYourTurn);
                }
                if self.coach.pending.is_some() {
                    return Err(AppError::ActionPending);
                }
                match self.human_decision() {
                    Some(key) => self.check(key, action),
                    None => self.apply(action),
                }
            }
            Command::SetCoach(_) => unreachable!("handled above"),
            Command::RequestAdvice => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                if self.coach.settings.level == crate::CoachLevel::Off {
                    return Err(AppError::CoachOff);
                }
                // A cancelled or failed analysis is computed again.
                if self.coach.result(key).is_some_and(|r| r.is_unavailable()) {
                    self.coach.cache = None;
                }
                // One more stage each time (D-49); nothing more once all
                // are shown.
                if let Some(stage) = self.coach.next_stage(key) {
                    self.coach.requested = Some((key, stage));
                }
                Ok(Vec::new())
            }
            Command::RequestLead => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                if self.coach.settings.level == crate::CoachLevel::Off {
                    return Err(AppError::CoachOff);
                }
                let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
                if !skat_coach::play::is_requestable(&view) {
                    return Err(AppError::NoLeadRecommendation);
                }
                if self.coach.result(key).is_some_and(|r| r.is_unavailable()) {
                    self.coach.cache = None;
                }
                self.coach.lead_requested = Some(key);
                Ok(Vec::new())
            }
            Command::RequestGamePlan => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                if self.coach.settings.level == crate::CoachLevel::Off {
                    return Err(AppError::CoachOff);
                }
                let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
                if !skat_coach::game_plan::is_requestable(&view) {
                    return Err(AppError::NoGamePlan);
                }
                if self.coach.result(key).is_some_and(|r| r.is_unavailable()) {
                    self.coach.cache = None;
                }
                self.coach.plan_requested = Some(key);
                Ok(Vec::new())
            }
            Command::RequestKontraAdvice => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                if self.coach.settings.level == crate::CoachLevel::Off {
                    return Err(AppError::CoachOff);
                }
                let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
                if !skat_coach::kontra::is_requestable(&view) {
                    return Err(AppError::NoKontraDecision);
                }
                if self.coach.result(key).is_some_and(|r| r.is_unavailable()) {
                    self.coach.cache = None;
                }
                self.coach.kontra_requested = Some(key);
                Ok(Vec::new())
            }
            Command::RequestBiddingAdvice => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                // While bidding and at "Hand or pickup" (#860).
                let phase = self.game.phase();
                if !matches!(
                    phase,
                    skat_core::Phase::Reizen | skat_core::Phase::SkatAufnahme
                ) {
                    return Err(AppError::NotBidding);
                }
                self.bidding.request(key);
                Ok(Vec::new())
            }
            Command::RequestDeclarationAdvice => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                if self.game.phase() != skat_core::Phase::Ansage {
                    return Err(AppError::NotAnnouncing);
                }
                self.bidding.request(key);
                Ok(Vec::new())
            }
            Command::SkipAdvice => {
                let key = self.human_decision().ok_or(AppError::NoDecision)?;
                if self.coach.settings.level == crate::CoachLevel::Off {
                    return Err(AppError::CoachOff);
                }
                self.coach.skipped = Some(key);
                self.coach.requested = None;
                self.coach.lead_requested = None;
                self.coach.plan_requested = None;
                self.coach.kontra_requested = None;
                Ok(Vec::new())
            }
            Command::ProceedAnyway => {
                let key = self.human_decision().ok_or(AppError::NothingPending)?;
                let pending = self.coach.pending.take().ok_or(AppError::NothingPending)?;
                let action = pending.action();
                self.coach.acknowledged.push((key, action));
                self.play_own(key, action)
                    .inspect_err(|_| self.coach.pending = Some(pending))
            }
            Command::Reconsider => {
                let pending = self.coach.pending.take().ok_or(AppError::NothingPending)?;
                let action = pending.action();
                if let (Some(key), Pending::Warning { .. }) = (self.human_decision(), &pending) {
                    // Choosing it again counts as confirmed (no second
                    // warning for the same action and position).
                    self.coach.acknowledged.push((key, action));
                }
                Ok(vec![AppEvent::Coach(CoachEvent::Withdrawn { action })])
            }
            Command::AdvanceOpponent => {
                let job = self.opponent_job().ok_or(AppError::NoOpponentToMove)?;
                self.finish_opponent(job.run(None))
            }
            Command::NextGame => {
                self.ensure_game_over()?;
                Ok(self.next_game())
            }
            Command::EndSeries => {
                if self.config.series != SeriesLength::Free {
                    return Err(AppError::NotFreePlay);
                }
                self.ensure_game_over()?;
                self.finished = true;
                Ok(vec![AppEvent::SeriesFinished {
                    games: self.sheet.records.len() as u32,
                }])
            }
        }
    }

    fn settle_quiz(&mut self, answer: Option<u8>) -> Result<Vec<AppEvent>, AppError> {
        let feedback = self.quiz.settle(answer).ok_or(AppError::NoQuestion)?;
        let mut events = vec![AppEvent::Quiz(feedback)];
        events.extend(self.quiz.take_events().into_iter().map(AppEvent::Retrieval));
        Ok(events)
    }

    /// Asks the question due at the human's current decision, if any.
    fn refresh_quiz(&mut self) {
        if self.finished || self.guided.is_some() || self.live_abstich.open {
            return;
        }
        let view = self.game.view(PlayerId::HUMAN.seat(self.dealer));
        self.quiz.refresh(self.human_decision(), &view);
    }

    fn ensure_game_over(&self) -> Result<(), AppError> {
        if self.game.current_seat().is_some() {
            Err(AppError::GameInProgress)
        } else {
            Ok(())
        }
    }

    pub(crate) fn apply(&mut self, action: Action) -> Result<Vec<AppEvent>, AppError> {
        let before = self.game.current_seat();
        let core_events = self.game.apply(action).map_err(AppError::Rule)?;
        if self.guided.as_ref().is_some_and(|g| g.expires_on(before)) {
            self.guided = None;
        }
        let guided_event = self.guided.as_mut().and_then(|g| {
            let previous = g.step();
            g.applied(before, action, &core_events);
            (previous != g.step()).then(|| g.event(None))
        });
        self.recording.actions.push(action);
        self.recording.end = RecordingEnd::of(&self.game);
        self.actions += 1;
        self.note_live_compare(before, action);
        self.live_abstich = Default::default();
        self.coach.decision_changed();
        self.quiz.decision_changed();
        let mut events: Vec<AppEvent> = core_events
            .into_iter()
            .map(|event| AppEvent::Game {
                event,
                player: event_seat(&event).map(|s| PlayerId::on_seat(s, self.dealer)),
            })
            .collect();
        events.extend(guided_event.map(AppEvent::Guided));
        if matches!(self.game.phase(), Phase::Beendet | Phase::Eingepasst) {
            events.extend(self.record_game());
        }
        self.refresh_quiz();
        events.extend(self.quiz.take_events().into_iter().map(AppEvent::Retrieval));
        Ok(events)
    }

    fn record_game(&mut self) -> Vec<AppEvent> {
        if self.is_practice() {
            // A practice attempt never scores, records or ends a series.
            return Vec::new();
        }
        self.recordings.push(self.recording.clone());
        let dealer = self.dealer;
        let result = self.game.result().copied();
        let mut points = [0; 3];
        if let Some(result) = result {
            let by_seat = result.seeger_fabian();
            for seat in Seat::ALL {
                points[PlayerId::on_seat(seat, dealer).index()] = by_seat[seat.index()];
            }
        }
        let record = self.sheet.push(GameRecord {
            number: self.number,
            dealer,
            declarer: self.game.declarer().map(|s| PlayerId::on_seat(s, dealer)),
            contract: self.game.contract(),
            bid: if result.is_some() { self.game.bid() } else { 0 },
            result,
            points,
            totals: [0; 3],
        });
        let mut events = vec![AppEvent::GameRecorded { record }];
        if let SeriesLength::Fixed(n) = self.config.series
            && self.sheet.records.len() >= usize::from(n)
        {
            self.finished = true;
            events.push(AppEvent::SeriesFinished {
                games: self.sheet.records.len() as u32,
            });
        }
        events
    }

    fn next_game(&mut self) -> Vec<AppEvent> {
        self.number += 1;
        self.dealer = self.dealer.next();
        self.game_seed = self.rng.next_u64();
        self.ai_seeds = [self.ai_rng.next_u64(), self.ai_rng.next_u64()];
        self.actions = 0;
        self.coach.game_changed();
        self.quiz.game_changed();
        self.live_abstich = Default::default();
        self.live_compare = None;
        self.guided = None;
        self.game = Game::new(self.game_seed, rule_config(self.config));
        self.recording = GameRecording::start(
            RecordingContext {
                application_version: env!("CARGO_PKG_VERSION").into(),
                neural: self.neural.as_ref().map(|n| n.provenance.clone()),
                session: self.config,
                number: self.number,
                dealer: self.dealer,
                opponent_seeds: self.ai_seeds,
                goldfish: self.goldfish(),
                totals: matches!(self.config.series, SeriesLength::Fixed(_))
                    .then(|| self.sheet.totals()),
            },
            self.game_seed,
            rule_config(self.config),
        );
        vec![AppEvent::GameStarted {
            number: self.number,
            dealer: self.dealer,
        }]
    }

    /// Changes with every action, deal and end of the series.
    pub(crate) fn position(&self) -> (u32, usize, bool) {
        (self.number, self.actions, self.finished)
    }

    /// Number of the current game in the series, from 1.
    pub fn number(&self) -> u32 {
        self.number
    }

    /// The forgetful opponent if the session plays the Goldfish mode.
    pub fn goldfish(&self) -> Option<PlayerId> {
        (self.config.opponents == Opponents::Goldfish).then_some(self.goldfish)
    }

    /// `true` for an isolated practice attempt ([`Session::start_practice`]).
    pub fn is_practice(&self) -> bool {
        self.practice
    }

    /// Starts a fresh, isolated practice attempt of a recorded deal, before
    /// bidding. `self` (normally the live series) is only read for its coach
    /// and assistance settings and coach budget; it is never changed.
    ///
    /// The whole untrusted recording is validated first, including its legal
    /// history and end. The attempt then has the recording's exact cards,
    /// rules, game number, dealer and seats, series configuration (opponent
    /// mode and levels, Kontra/Re, God Mode and open display), the recorded opponent
    /// seeds and Goldfish identity. The recorded actions are never replayed:
    /// every decision is taken anew. Ordinary opponents and the closed-view
    /// coach get only their own seat's view as in the live game (D-23).
    ///
    /// RNG policy: the coach seed is derived exactly as in the original
    /// series (stream 2 of the recorded series seed), so the same position
    /// is analysed with the same samples; the quiz uses a separate practice
    /// stream (4) so its opportunity IDs never collide with the live series.
    /// No deal or series RNG is ever advanced.
    ///
    /// The attempt is one game: [`Command::NextGame`] and
    /// [`Command::EndSeries`] fail with [`AppError::PracticeAttempt`]; the
    /// result enters neither a score sheet nor a recording, and
    /// [`Session::export_current_recording_privileged`] returns `None`. Each
    /// attempt has a unique lineage, so opponent moves and coach results of
    /// another session or attempt are rejected as stale.
    pub fn start_practice(&self, recording: &GameRecording) -> Result<Session, RecordingError> {
        // Entire validation before anything is built (header, deal, history, end).
        recording.reconstruct_privileged(recording.actions.len())?;
        // A partly entered club game holds placeholders for the unseen cards:
        // there is no deal to practise against (D-84).
        if recording.entered.is_some_and(|e| !e.complete) {
            return Err(RecordingError::IncompleteEntry);
        }
        let lineage = next_lineage();
        let context = &recording.context;
        let config = context.session;
        let stream = |n: u64| {
            let mut rng = ChaCha8Rng::seed_from_u64(config.seed);
            rng.set_stream(n);
            rng
        };
        let mut coach = CoachState::new(
            stream(2).next_u64(),
            config.opponents == Opponents::Experimental,
        );
        coach.settings = self.coach.settings;
        coach.budget = self.coach.budget;
        let mut quiz = QuizState::new(stream(PRACTICE_QUIZ_STREAM).next_u64());
        quiz.set(self.quiz.settings);
        quiz.take_events();
        let mut practice = Session {
            neural: config
                .uses_neural()
                .then(|| crate::neural::FrozenNeural::for_practice(context.neural.as_ref())),
            config,
            // Never advanced: a practice attempt deals no further game.
            rng: stream(0),
            ai_rng: stream(1),
            ai_seeds: context.opponent_seeds,
            goldfish: context.goldfish.unwrap_or(PlayerId(1)),
            actions: 0,
            game: Game::from_deal(recording.deal, recording.rules),
            game_seed: recording.seed,
            number: context.number,
            dealer: context.dealer,
            sheet: ScoreSheet::default(),
            recording: GameRecording::start(context.clone(), recording.seed, recording.rules),
            recordings: Vec::new(),
            finished: false,
            lineage,
            practice: true,
            coach,
            quiz,
            guided: None,
            live_abstich: Default::default(),
            live_compare: None,
            live_observation_step: false,
            bidding: Default::default(),
        };
        practice.refresh_quiz();
        practice.quiz.take_events();
        Ok(practice)
    }

    /// Explicit privileged local export: reveals the deal and action history.
    /// Not for ordinary table views, opponents or live coach analysis.
    /// A zero-length series has no recording.
    /// A practice attempt has none: it can never overwrite or add a recording.
    pub fn export_current_recording_privileged(&self) -> Option<GameRecording> {
        (!self.is_practice() && !matches!(self.config.series, SeriesLength::Fixed(0)))
            .then(|| self.recording.clone())
    }

    /// The labelled moments of the finished game's post-game review (#735),
    /// for the learning history; `None` while the game runs, the review is
    /// incomplete, the coach is off, nothing is listed or in practice.
    pub fn post_game_record(&self) -> Option<crate::PostGameRecord> {
        if self.is_practice() || self.game.current_seat().is_some() || !self.coach.post_game_ready()
        {
            return None;
        }
        let recording = self.export_current_recording_privileged()?;
        crate::PostGameRecord::of(
            crate::strategic::recording_fingerprint(&recording),
            &self.coach.post_game(),
            self.coach.series_decisions(),
        )
    }

    /// The finished game for the game log (#867), dated `date` (Unix
    /// seconds); its mistakes are added once the post-game review is
    /// complete. `None` while the game runs, in practice, in God Mode and
    /// with the open display.
    pub fn logged_game(&self, date: u64) -> Option<crate::LoggedGame> {
        if self.is_practice() || self.game.current_seat().is_some() {
            return None;
        }
        let recording = self.export_current_recording_privileged()?;
        let mut game = crate::LoggedGame::of(&recording, date)?;
        if self.coach.post_game_ready() {
            game.review = Some(self.coach.logged_review());
        }
        Some(game)
    }

    /// The recurring mistakes of this series (#745) from the labelled moments
    /// in `history`; empty in practice.
    pub fn series_mistakes(&self, history: &crate::LearningHistory) -> crate::SeriesMistakes {
        if self.is_practice() {
            return crate::SeriesMistakes::default();
        }
        crate::SeriesMistakes::of(history, &self.recordings)
    }

    /// The finished practice attempt as a privileged in-memory recording, for
    /// [`crate::PracticeComparison`] only. `None` for a live session and
    /// while the attempt is unfinished; it is never stored or exported.
    pub fn finished_practice_privileged(&self) -> Option<GameRecording> {
        (self.is_practice() && !matches!(RecordingEnd::of(&self.game), RecordingEnd::InProgress))
            .then(|| self.recording.clone())
    }

    /// Completed privileged recordings in game order, retained across NextGame.
    /// These are separate from score-sheet entries and never modified by replay.
    pub fn completed_recordings_privileged(&self) -> &[GameRecording] {
        &self.recordings
    }

    /// Score sheet so far.
    pub fn sheet(&self) -> &ScoreSheet {
        &self.sheet
    }

    /// Result of the series once it is over.
    pub fn series_result(&self) -> Option<SeriesResult> {
        self.finished.then(|| self.sheet.result())
    }
}

/// A fresh session lineage; never repeats within a process (D-66, D-68).
fn next_lineage() -> u64 {
    static LINEAGE: AtomicU64 = AtomicU64::new(1);
    LINEAGE.fetch_add(1, Ordering::Relaxed)
}

/// Quiz stream of a practice attempt; 0-3 are the live series streams.
const PRACTICE_QUIZ_STREAM: u64 = 4;

fn rule_config(config: SessionConfig) -> RuleConfig {
    RuleConfig {
        kontra_re: config.kontra_re,
    }
}

/// Seat named in a core event, if any.
fn event_seat(event: &Event) -> Option<Seat> {
    match *event {
        Event::Bid { seat, .. }
        | Event::Held { seat, .. }
        | Event::Passed { seat }
        | Event::Kontra { seat }
        | Event::KeinKontra { seat }
        | Event::Re { seat }
        | Event::KeinRe { seat }
        | Event::CardPlayed { seat, .. } => Some(seat),
        Event::BiddingWon { declarer, .. }
        | Event::HandChosen { declarer }
        | Event::SkatTaken { declarer }
        | Event::Discarded { declarer }
        | Event::Announced { declarer, .. }
        | Event::Revealed { declarer, .. } => Some(declarer),
        Event::TrickWon { trick } => Some(trick.winner),
        Event::GameFinished { result } => Some(result.outcome.declarer),
        Event::Eingepasst => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_rotate_with_the_dealer() {
        for dealer in PlayerId::ALL {
            assert_eq!(dealer.seat(dealer), Seat::Hinterhand);
            assert_eq!(dealer.next().seat(dealer), Seat::Vorhand);
            for player in PlayerId::ALL {
                assert_eq!(PlayerId::on_seat(player.seat(dealer), dealer), player);
            }
        }
        assert_eq!(PlayerId::HUMAN.seat(PlayerId(2)), Seat::Vorhand);
    }
}

#[cfg(test)]
#[path = "guided_tests.rs"]
mod guided_tests;

#[cfg(test)]
#[path = "engine_tests.rs"]
mod engine_tests;

#[cfg(test)]
#[path = "live_abstich_tests.rs"]
mod live_abstich_tests;
