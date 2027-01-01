// SPDX-License-Identifier: EUPL-1.2

//! Application interface of Grand-Coach (D-12): session, commands, events
//! and view models as plain, serialisable data. Frontends use only this
//! crate; it re-exports the core data types they need to display.
//!
//! One human (player 0) plays a series against two opponents (players 1
//! and 2): each with its own strength [`Level`] (D-40), or one of the table
//! modes Goldfish and Mephisto ([`Opponents`], D-41). Series semantics:
//! D-31 in `docs/decisions.md`. Opponent decisions can be computed off the
//! UI thread with [`Session::opponent_job`].
//!
//! ```
//! use skat_app::{Command, Level, Opponents, Session, SessionConfig, SeriesLength};
//!
//! let mut session = Session::new(SessionConfig {
//!     seed: 7,
//!     series: SeriesLength::Fixed(3),
//!     kontra_re: false,
//!     opponents: Opponents::Levels([Level::Easy, Level::Easy]),
//!     ..SessionConfig::default()
//! });
//! while !session.view().series_finished {
//!     session.run_opponents();
//!     let view = session.view();
//!     let command = match view.legal_actions.first() {
//!         Some(&action) => Command::Act(action),
//!         None => Command::NextGame,
//!     };
//!     session.execute(command).unwrap();
//! }
//! assert_eq!(session.view().sheet.records.len(), 3);
//! ```

mod bidding_advice;
#[cfg(test)]
mod bidding_agreement_tests;
mod coach;
mod context;
mod data_dir;
mod entry;
mod evenings;
mod figures;
mod game_log;
mod guided;
mod learning;
mod learning_io;
mod live_abstich;
pub use live_abstich::{
    LiveAbstichAction, LiveAbstichEntry, LiveAbstichId, LiveAbstichObservation, LiveAbstichView,
    LiveAugen, LiveAugenTarget, LiveCompareView, LiveEvidence, LiveHandValue, LiveKind,
    LiveObservationEntry, LiveRange, LiveTarget, ReplayQuestionView,
};
mod mechanism_responses;
mod neural;
mod post_game;
mod practice_comparison;
mod pre_play;
mod quiz;
mod recording;
mod recording_io;
mod replay_coach;
mod replay_review;
mod series;
#[cfg(test)]
mod series_bidding_tests;
mod series_context;
mod series_decision;
#[cfg(test)]
mod series_review_tests;
mod series_save;
mod series_summary;
mod session;
mod sort;
mod strategic;
#[cfg(test)]
mod tests;
mod training;

/// Legal versioned permitted-view cases for future focused practice.
pub mod practice_catalogue;
/// Seeded fresh positions for the side-Ass theme.
pub mod practice_deals;
/// Seeded fresh positions for the remaining-Trumpf and proven-void families.
pub mod practice_deals_counting;
/// Seeded fresh positions for the Augen balance, next-lead and Drücken families.
pub mod practice_deals_more;
/// Seeded fresh positions for the Null declarer's overtake question.
pub mod practice_deals_null;
/// Seeded fresh positions for the Null stay-under and suit-exposure questions.
pub mod practice_deals_null_more;
/// Seeded fresh positions for partner overtaking.
pub mod practice_deals_partner;
/// Seeded fresh positions for what the public cards prove about following.
pub mod practice_deals_public;
/// Seeded fresh positions for the reachable-Augen and defender Trumpf-range families.
pub mod practice_deals_ranges;
/// Seeded fresh positions for the trick-news and follow-suit questions.
pub mod practice_deals_reading;
/// Seeded fresh positions for trick safety and leading to the partner.
pub mod practice_deals_safety;
/// Seeded fresh positions for the opposing-Trumpf and higher-Trumpf families.
pub mod practice_deals_trumpf;
mod view;

pub use bidding_advice::{
    BIDDING_SAMPLES, BiddingAdviceJob, BiddingAdviceResult, BiddingAdviceView,
};
pub use coach::{
    Advice, BetterWhy, CoachEvent, CoachJob, CoachLevel, CoachResult, CoachSettings, CoachView,
    Debriefing, DebriefingMoment, KontraReview, KontraState, LastMove, LeadState, Pending,
    PlanState, Unavailable,
};
pub use context::DecisionContext;
pub use data_dir::{HISTORY_FILE, data_dir};
pub use entry::{
    EntryAction, EntryArg, EntryBlock, EntryDerived, EntryError, EntryGame, EntrySeries, EntryStep,
    EntryView,
};
pub use evenings::{
    ClubGame, EVENINGS_FORMAT, Evening, EveningGame, Evenings, MAX_EVENINGS_BYTES,
    MAX_KEPT_RECORDINGS,
};
pub use figures::{
    FAMILIAR_WEIGHT, FIGURES, Figure, FigureId, FigurePool, Gender, RARE_WEIGHT, SeriesCast,
};
pub use game_log::{
    COMPARISON_GAMES, DETECTOR_KONTRA, DETECTOR_VERSION, Drill, GAME_LOG_FORMAT, GameLog, Headline,
    LoggedGame, LoggedMistake, LoggedReview, MAX_GAME_LOG_BYTES, MAX_LOGGED_GAMES, Progress,
    Results, ThemeProgress, Trend,
};
pub use learning::{
    AttemptId, AttemptKind, COMPARISON_WINDOW, CategoryCounts, ContextCount, LEARNING_FORMAT,
    LEARNING_FORMATS_READ, LIMITED_OBSERVATIONS, LearningAttempt, LearningContext, LearningEntry,
    LearningError, LearningHistory, LearningRow, LearningSummary, LearningTopic,
    MAX_LEARNING_ATTEMPTS, MAX_LEARNING_EVENTS, Observations, ProvenanceCount, Recorded,
    ResponseCategory, ResponseCounts, ResponseWindow, RetrievalCounts, TopicComparison,
};
pub use learning_io::{LearningFileError, MAX_LEARNING_BYTES};
pub use mechanism_responses::{
    MechanismComparison, MechanismCounts, MechanismExposure, MechanismResponse, MechanismRow,
};
pub use neural::{
    NeuralIdentity, NeuralProvenance, neural_model, neural_model_available, pre_play_model,
    pre_play_model_available,
};
pub use post_game::{
    BidStep, DETECTOR_GAP, HandFacts, MAX_POST_GAME_ITEMS, MomentRole, OverbidReview, PostGameItem,
    PostGameMoment, PostGameRecord, PostGameReview,
};
pub use practice_comparison::{ComparisonRow, PracticeComparison};
pub use pre_play::{
    DETECTOR_BID_OVER_LIMIT, DETECTOR_BID_PASSED, DETECTOR_DECLARATION_ANNOUNCEMENT,
    DETECTOR_DECLARATION_GAME, DETECTOR_HAND_MISSED, DETECTOR_HAND_UNNEEDED, PRE_PLAY_SAMPLES,
    PrePlayAdvice,
};
pub use quiz::{
    AssistSettings, AssistView, AssistanceLevel, CountingState, CountingView, LessonFamily,
    LessonRevision, OpportunityId, QUESTION_AFTER_TRICKS, QuestionId, QuizFeedback, QuizOutcome,
    QuizView, RetrievalAction, RetrievalEvent,
};
pub use recording::{
    ENTERED_FORMAT, EnteredInfo, GameRecording, MAX_RECORDING_ACTIONS, PrivilegedRecordingPosition,
    RECORDING_ENGINE, RECORDING_FORMAT, RecordingContext, RecordingEnd, RecordingError,
};
pub use recording_io::{MAX_RECORDING_BYTES, RecordingFileError};
pub use replay_coach::{
    REPLAY_COACH_SEED, REPLAY_COACH_TIME_LIMIT, RecordedDecision, ReplayCoach, ReplayCoachJob,
    ReplayCoachResult, ReplayCoachView, ReplayComment, ReplayPerspective, ReplayStale,
    ReplayStatus,
};
pub use replay_review::{
    ClubRecord, REPLAY_REVIEW_DECISION_LIMIT, REPLAY_REVIEW_TIME_LIMIT, ReplayReviewJob,
    ReplayReviewResult, ReviewEnd, ReviewMoment, ReviewStatus, ReviewSummary, ReviewUnavailable,
};
pub use series::{GameRecord, ScoreSheet, SeriesResult};
pub use series_context::{
    DistributionError, Outcome, SeriesContext, SeriesStanding, first_place_probability,
};
pub use series_decision::{CLEAR_GAIN, SeriesDecision, SeriesDecisionKind};
pub use series_save::{SERIES_FILE, SeriesStore, Stored};
pub use series_summary::{
    MIN_PATTERN_INSTANCES, MistakeFilter, PatternInstance, SeriesDecisionItem, SeriesMistakes,
    SeriesPattern,
};
pub use session::{
    AppError, AppEvent, Command, InvalidEngineConfig, OpponentEngine, OpponentJob, OpponentMove,
    Opponents, PlayerId, SeriesLength, Session, SessionConfig, TableDisplay,
};
pub use skat_ai::{Budget, Cancel, Level};
/// Exact counting facts and question kinds (D-64); frontends translate them.
pub use skat_analysis::counting::{AugenCount, Derivation, QuestionKind, TrumpfCount, Voids};
/// Structured coach explanations (D-13); frontends translate them.
pub use skat_coach as coach_model;
pub use sort::sort_hand;
pub use strategic::{
    KindCounts, STRATEGIC_WINDOW, StrategicObservation, StrategicOverview, StrategicReview,
    StrategicRow, StrategicSummary, StrategicTrend,
};
pub use training::{
    TrainingCommand, TrainingError, TrainingFixture, TrainingSession, TrainingTask, TrainingTopic,
    TrainingTrick, TrainingView,
};
pub use view::{CoachBasis, OpenCards, PlayedCard, ResultView, SeatInfo, TableView, TrickView};

/// Core data types shown by frontends.
pub use skat_core::{
    Action, Announcement, BidRecord, Call, Card, CardSet, Contract, Deal, Event, Follow,
    GameResult, GameType, KontraLevel, OmniscientView, Phase, PlayerView, Rank, RuleConfig,
    RuleError, Seat, Spitzen, Suit, ValueCalculation, ValueLevel, reizwerte,
};

pub use guided::{
    GuidedAction, GuidedAnnounceCandidate, GuidedAnnounceRule, GuidedAnswer, GuidedBidRule,
    GuidedBranch, GuidedEarlyCondition, GuidedEvent, GuidedGameBranch, GuidedId, GuidedKeep,
    GuidedKontra, GuidedKontraCall, GuidedKontraExclusion, GuidedKontraObservation,
    GuidedKontraRule, GuidedPreRule, GuidedPreplay, GuidedReizen, GuidedStep, GuidedView,
};

pub use training::{
    CardTheme, Continuation, DRILL_POSITIONS, FocusAction, FocusAnswer, FocusCommand, FocusEntry,
    FocusTask, FocusView, FreshEntry, FreshSource, MAX_STORED_MISTAKES, MAX_STORED_PRE,
    MistakeAction, MistakeEntry, MistakeError, MistakeFeedback, MistakeSession, MistakeView,
    NULL_CANDIDATE_PERCENT, NULL_LOOK_LOW_CARDS, NullLine, ObservationCounts, ObservationEntry,
    ObservationResponse, ObservationView, PRE_DRILL_POSITIONS, PreAnswer, PreEntry, PreFeedback,
    PreMoment, PreReason, PreRecent, PreSession, PreTheme, PreThemeError, PreView, PriorExposure,
    RowSource, StaleRow, StoredMistake, TableEntry, TableRow, ThemeError, ThemeFeedback,
    ThemeRecent, ThemeSession, ThemeView, TrickLine, ValidationCounts, ValidationEvidence,
    ValidationResponse, ValidationSummary, bid_ladder, continuation, focus_expected,
    pre_theme_of_detector, pre_theme_table, replace_stale, scan_deal, scan_pre_deal, stale_rows,
    theme_table,
};
