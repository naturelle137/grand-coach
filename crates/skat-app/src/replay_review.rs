// SPDX-License-Identifier: EUPL-1.2

//! Bounded review of a completed recording or an entered club game (M7,
//! D-69, #850): the post-game teacher review. Every recorded human decision
//! with a choice goes through the live coach's own queue
//! ([`CoachState`]), one analysis at a time and in game order, from the
//! human's historical permitted view. The listed items, the better choices
//! and their reasons are therefore those of the review after playing the
//! same game. Nothing here analyses, ranks or thresholds on its own, and no
//! hindsight or concealed card is ever used. The shared D-58 moments of the
//! same reviews feed the learning history (#13).
//!
//! Review jobs and results are their own types: they cannot be passed to
//! [`crate::Session::finish_coach`] or [`crate::ReplayCoach::finish`], and
//! never reach opponents or practice attempts.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use skat_ai::{Budget, Cancel};
use skat_coach::{ComparedOption, Concept, Moment, MoveReview, moments, review};
use skat_core::PlayerView;

use crate::PlayerId;
use crate::coach::{
    CoachJob, CoachLevel, CoachResult, CoachState, DecisionKey, KontraReview, Unavailable,
};
use crate::context::DecisionContext;
use crate::post_game::PostGameReview;
use crate::recording::RecordingEnd;
use crate::replay_coach::{ReplayCoach, ReplayComment, ReplayPerspective, ReplayStale};

/// Wall-clock limit a frontend gives one decision of the review on top of
/// its sample and node budget. A decision that reaches it counts as
/// unavailable, never as a judgement, and the review goes on.
pub const REPLAY_REVIEW_DECISION_LIMIT: Duration = Duration::from_secs(20);

/// Wall-clock limit a frontend gives the whole review. Reaching it ends the
/// review as [`ReviewEnd::TimeLimit`]: moments are then selected among the
/// decisions analysed so far and labelled as such.
pub const REPLAY_REVIEW_TIME_LIMIT: Duration = Duration::from_secs(120);

/// Identifies one review analysis: opened recording, review generation,
/// decision, budget and seed. A result is accepted only for exactly the
/// outstanding key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ReviewKey {
    source: u64,
    generation: u64,
    decision: usize,
    prefix: usize,
    budget: Budget,
    seed: u64,
}

/// The analyses of one recorded decision: the jobs the coach's queue holds for
/// it. Holds only the human's permitted view before the action; there
/// is no hindsight review.
#[derive(Clone, Debug)]
pub struct ReplayReviewJob {
    key: ReviewKey,
    jobs: Vec<CoachJob>,
}

impl ReplayReviewJob {
    /// Analyses the recorded action with the shared coach, as after playing
    /// it. `cancel` (with [`REPLAY_REVIEW_DECISION_LIMIT`]) stops it.
    pub fn run(&self, cancel: Option<&Cancel>) -> ReplayReviewResult {
        ReplayReviewResult {
            key: self.key,
            results: self.jobs.iter().map(|job| job.run(cancel)).collect(),
        }
    }

    /// Index of the decision in [`ReplayCoach::decisions`].
    pub fn decision(&self) -> usize {
        self.key.decision
    }

    /// Sampling seed, from the permitted view alone as for the historical
    /// single comment.
    pub fn seed(&self) -> u64 {
        self.key.seed
    }

    /// Work budget.
    pub fn budget(&self) -> Budget {
        self.key.budget
    }

    /// The permitted view analysed (the human's, before the action).
    pub fn view(&self) -> &PlayerView {
        self.jobs[0].permitted_view()
    }
}

/// A finished review analysis for [`ReplayCoach::finish_review`].
///
/// ```compile_fail
/// fn leak(coach: &mut skat_app::ReplayCoach, r: skat_app::ReplayReviewResult) {
///     let _ = coach.finish(r);
/// }
/// ```
///
/// ```compile_fail
/// fn leak(live: &mut skat_app::Session, r: skat_app::ReplayReviewResult) {
///     let _ = live.finish_coach(r);
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ReplayReviewResult {
    key: ReviewKey,
    results: Vec<CoachResult>,
}

impl ReplayReviewResult {
    /// Index of the decision in [`ReplayCoach::decisions`].
    pub fn decision(&self) -> usize {
        self.key.decision
    }

    /// `true` if the analysis was cancelled (by its deadline).
    pub fn cancelled(&self) -> bool {
        self.results
            .iter()
            .any(|r| r.failure() == Some(Unavailable::Cancelled))
    }
}

/// Why the review cannot be requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewUnavailable {
    /// The recording ends with a decision outstanding: its game is not
    /// over, so it is not reviewed as a whole.
    Incomplete,
    /// The recording has no recorded human action.
    NoDecisions,
}

/// How a review ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewEnd {
    /// Every eligible decision was attempted.
    Finished,
    /// The learner cancelled it.
    Cancelled,
    /// [`REPLAY_REVIEW_TIME_LIMIT`] was reached.
    TimeLimit,
}

/// One selected moment with where it happened.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReviewMoment {
    /// Index of the decision in [`ReplayCoach::decisions`]; selecting it
    /// navigates to the same comment before the action.
    pub decision: usize,
    /// The shared moment (D-58): kind, concept, lesson and review.
    pub moment: Moment,
    /// The legal alternative the choice is compared with.
    pub alternative: Option<ComparedOption>,
    /// The human's permitted table before the action.
    pub context: DecisionContext,
}

/// The result of a review, possibly partial.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReviewSummary {
    /// How it ended.
    pub end: ReviewEnd,
    /// Recorded human decisions.
    pub decisions: u32,
    /// Of these, with only one legal option (never analysed).
    pub forced: u32,
    /// Decisions with a choice: the decisions the review covers.
    pub eligible: u32,
    /// Eligible decisions analysed with a comment.
    pub analysed: u32,
    /// Of the analysed, with a provisional (incomplete) analysis.
    pub provisional: u32,
    /// Eligible decisions whose analysis reached its limit or failed.
    pub unavailable: u32,
    /// The focus the moments were selected with.
    pub focus: Option<Concept>,
    /// The post-game teacher review of the analysed decisions.
    pub review: PostGameReview,
    /// A later series game whose recording stores no score: judged as a
    /// single game.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single_game: bool,
    /// The Kontra and Re decisions, as after playing.
    pub kontra_reviews: Vec<KontraReview>,
    /// Zero to three D-58 moments among the analysed decisions, in game
    /// order (learning history).
    pub moments: Vec<ReviewMoment>,
}

impl ReviewSummary {
    /// `true` only if every eligible decision was analysed: then the
    /// moments are selected from the whole recording.
    pub fn exhaustive(&self) -> bool {
        self.analysed == self.eligible
    }

    /// Eligible decisions not attempted (cancelled or time limit).
    pub fn pending(&self) -> u32 {
        self.eligible - self.analysed - self.unavailable
    }
}

/// What an entered game's finished review leaves for drills and the series
/// summary (#794). Storing is idempotent per recording and move.
#[derive(Clone, Debug, PartialEq)]
pub struct ClubRecord {
    /// The labelled listed decisions, for the series summary.
    pub post_game: Option<crate::PostGameRecord>,
    /// The weaker card plays with a better card, for the own-mistake drill.
    pub mistakes: Vec<crate::StoredMistake>,
    /// The pre-play decisions with a clear gap, for the pre-play drills.
    pub pre_moments: Vec<crate::PreMoment>,
}

/// What the review part of the recording window shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ReviewStatus {
    /// The review cannot be requested for this recording.
    Unavailable(ReviewUnavailable),
    /// Nothing requested (or reset by a budget change).
    Idle {
        /// Decisions the review would analyse.
        eligible: u32,
    },
    /// Running: `attempted` of `eligible` decisions done so far.
    Running {
        /// Decisions done (analysed or unavailable).
        attempted: u32,
        /// Decisions the review covers.
        eligible: u32,
    },
    /// Ended; moments and scope.
    Done(Box<ReviewSummary>),
}

/// The review's state inside a [`ReplayCoach`]: one per opened recording.
#[derive(Clone, Debug, Default)]
pub(crate) struct ReviewState {
    generation: u64,
    focus: Option<Concept>,
    requested: bool,
    end: Option<ReviewEnd>,
    outstanding: Option<ReviewKey>,
    /// The ended review's moments were already handed out for persistence.
    taken: bool,
    /// The coach's queue and reviews, with the current budget.
    coach: Option<Box<CoachState>>,
    /// Per decision, the historical comment of its analysis.
    comments: Vec<Option<ReplayComment>>,
    /// Per decision, its analysis reached a limit or failed.
    failed: Vec<bool>,
}

impl ReviewState {
    /// Drops the review and its cache (budget change).
    pub(crate) fn reset(&mut self) {
        *self = ReviewState {
            generation: self.generation + 1,
            focus: self.focus,
            ..ReviewState::default()
        };
    }

    /// The cached historical comment on decision `index`, if analysed.
    pub(crate) fn cached(&self, index: usize) -> Option<&ReplayComment> {
        self.comments.get(index).and_then(Option::as_ref)
    }

    fn running(&self) -> bool {
        self.requested && self.end.is_none()
    }

    fn stop(&mut self, end: ReviewEnd) {
        self.generation += 1;
        self.outstanding = None;
        self.end = Some(end);
    }
}

impl ReplayCoach {
    /// Why the review cannot be requested, if so.
    pub fn review_unavailable(&self) -> Option<ReviewUnavailable> {
        // An entered game may stop at "Rest unbekannt": its entered part is
        // reviewed.
        if self.recording.end == RecordingEnd::InProgress && self.recording.entered.is_none() {
            Some(ReviewUnavailable::Incomplete)
        } else if self.decisions.is_empty() {
            Some(ReviewUnavailable::NoDecisions)
        } else {
            None
        }
    }

    /// Starts (or retries) the recording review. Decisions analysed before
    /// with the same budget are kept; unavailable ones are tried again.
    /// `false` if the review is unavailable or a single comment is being
    /// computed (one replay analysis at a time).
    pub fn request_review(&mut self) -> bool {
        if self.review_unavailable().is_some() || self.computing() {
            return false;
        }
        if self.review.coach.is_none() {
            self.review.coach = Some(Box::new(self.queued_coach()));
        }
        let decisions = self.decisions.len();
        let r = &mut self.review;
        r.comments.resize(decisions, None);
        r.failed = vec![false; decisions];
        r.generation += 1;
        r.outstanding = None;
        r.requested = true;
        r.end = None;
        r.taken = false;
        if self.next_review_decision().is_none() {
            self.review.end = Some(ReviewEnd::Finished);
        }
        true
    }

    /// The coach after every recorded decision with a choice: what it queues
    /// for review while the game is played.
    fn queued_coach(&self) -> CoachState {
        // The seed only drives the bidding advice on request, never a job.
        let mut coach = CoachState::new(0, false);
        coach.settings.level = CoachLevel::OnRequest;
        coach.budget = self.budget;
        for (index, d) in self.decisions.iter().enumerate() {
            if d.options <= 1 {
                continue;
            }
            let key = DecisionKey {
                lineage: 0,
                number: self.recording.context.number,
                actions: d.prefix,
            };
            coach.record(
                key,
                &self.human_view(d.prefix),
                None,
                self.context_of(index),
                self.standing(),
            );
        }
        coach
    }

    /// The next review analysis, in game order. `None` unless the review
    /// runs with no analysis outstanding.
    pub fn review_job(&mut self) -> Option<ReplayReviewJob> {
        if !self.review.running() || self.review.outstanding.is_some() {
            return None;
        }
        let Some(index) = self.next_review_decision() else {
            self.review.end = Some(ReviewEnd::Finished);
            return None;
        };
        let d = self.decisions[index];
        let jobs = self.review.coach.as_ref()?.jobs_at(d.prefix);
        let key = ReviewKey {
            source: self.source,
            generation: self.review.generation,
            decision: index,
            prefix: d.prefix,
            budget: self.budget,
            seed: jobs.first()?.seed(),
        };
        self.review.outstanding = Some(key);
        Some(ReplayReviewJob { key, jobs })
    }

    /// Accepts the result of the outstanding review analysis only. The
    /// review ends once every eligible decision has been attempted.
    pub fn finish_review(&mut self, result: ReplayReviewResult) -> Result<(), ReplayStale> {
        if self.review.outstanding != Some(result.key) {
            return Err(ReplayStale::Stale);
        }
        self.review.outstanding = None;
        let index = result.key.decision;
        let chosen = self.decisions[index].action;
        for result in &result.results {
            // A comparison of a bid that cannot be evaluated is dropped, as
            // after playing; it is no failure of the decision.
            let failure = result.failure();
            if failure.is_some()
                && !(result.is_pre_play() && failure != Some(Unavailable::Cancelled))
            {
                self.review.failed[index] = true;
                continue;
            }
            if let Some(explanation) = result.explanation()
                && let Some(review) = review(explanation, chosen)
            {
                self.review.comments[index] = Some(ReplayComment {
                    perspective: ReplayPerspective::Historical,
                    alternative: review
                        .chosen
                        .compared_with
                        .and_then(|a| explanation.option(a))
                        .cloned(),
                    review,
                });
            }
            if let Some(coach) = &mut self.review.coach {
                coach.accept_review(result);
            }
        }
        if self.next_review_decision().is_none() {
            self.review.end = Some(ReviewEnd::Finished);
        }
        Ok(())
    }

    /// Cancels a running review; analysed decisions are kept.
    pub fn cancel_review(&mut self) {
        if self.review.running() {
            self.review.stop(ReviewEnd::Cancelled);
        }
    }

    /// Ends a running review at [`REPLAY_REVIEW_TIME_LIMIT`]; analysed
    /// decisions are kept.
    pub fn review_time_limit(&mut self) {
        if self.review.running() {
            self.review.stop(ReviewEnd::TimeLimit);
        }
    }

    /// The classified moments of an ended review, once per review run, for
    /// the learning history (#13). `None` while running, before a request
    /// or after it was taken.
    pub fn take_review_record(&mut self) -> Option<crate::StrategicReview> {
        if self.review.taken {
            return None;
        }
        let ReviewStatus::Done(summary) = self.review_status() else {
            return None;
        };
        self.review.taken = true;
        Some(crate::StrategicReview {
            recording: crate::strategic::recording_fingerprint(&self.recording),
            exhaustive: summary.exhaustive(),
            entered: self.recording.entered.is_some(),
            moments: summary.moments.iter().map(Into::into).collect(),
        })
    }

    /// What a finished review of an entered game leaves for the learning
    /// history: the listed decisions and their drill positions; `None` for an
    /// app recording or an unfinished review.
    pub fn club_record(&self) -> Option<ClubRecord> {
        self.recording.entered?;
        let ReviewStatus::Done(summary) = self.review_status() else {
            return None;
        };
        let coach = self.review.coach.as_ref()?;
        Some(ClubRecord {
            post_game: crate::PostGameRecord::of(
                crate::strategic::recording_fingerprint(&self.recording),
                &summary.review,
                Vec::new(),
            ),
            mistakes: coach.mistakes(),
            pre_moments: coach.reviewed_pre_moments(),
        })
    }

    /// Sets the learning focus moments are selected with (D-58). The focus
    /// is no analysis input, so analysed decisions stay valid and only the
    /// selection changes.
    pub fn set_review_focus(&mut self, focus: Option<Concept>) {
        self.review.focus = focus;
    }

    /// `true` while the review runs.
    pub fn review_running(&self) -> bool {
        self.review.running()
    }

    /// The review status.
    pub fn review_status(&self) -> ReviewStatus {
        if let Some(reason) = self.review_unavailable() {
            return ReviewStatus::Unavailable(reason);
        }
        let eligible = self.decisions.iter().filter(|d| d.options > 1).count() as u32;
        let r = &self.review;
        if !r.requested {
            return ReviewStatus::Idle { eligible };
        }
        let Some(coach) = &r.coach else {
            return ReviewStatus::Idle { eligible };
        };
        let choices = || {
            self.decisions
                .iter()
                .enumerate()
                .filter(|(_, d)| d.options > 1)
        };
        let failed = |i: usize| r.failed.get(i) == Some(&true);
        let done = |i: usize, prefix: usize| !failed(i) && coach.jobs_at(prefix).is_empty();
        let Some(end) = r.end else {
            return ReviewStatus::Running {
                attempted: choices()
                    .filter(|&(i, d)| failed(i) || done(i, d.prefix))
                    .count() as u32,
                eligible,
            };
        };
        let mut analysed: Vec<(usize, &ReplayComment)> = Vec::new();
        for (i, d) in choices() {
            if done(i, d.prefix)
                && let Some(c) = r.cached(i)
            {
                analysed.push((i, c));
            }
        }
        let reviews: Vec<MoveReview> = analysed.iter().map(|(_, c)| c.review.clone()).collect();
        let moments = moments(&reviews, r.focus)
            .into_iter()
            .map(|moment| {
                let (decision, c) = analysed[moment.index];
                ReviewMoment {
                    decision,
                    alternative: c.alternative.clone(),
                    context: self.context_of(decision),
                    moment,
                }
            })
            .collect();
        ReviewStatus::Done(Box::new(ReviewSummary {
            end,
            decisions: self.decisions.len() as u32,
            forced: self.decisions.len() as u32 - eligible,
            eligible,
            analysed: analysed.len() as u32,
            provisional: analysed
                .iter()
                .filter(|(_, c)| c.review.status != skat_coach::Status::Complete)
                .count() as u32,
            unavailable: choices().filter(|&(i, _)| failed(i)).count() as u32,
            focus: r.focus,
            review: coach.post_game_of(
                match &self.recording.end {
                    RecordingEnd::Finished(result) => Some(result),
                    _ => None,
                },
                PlayerId::HUMAN.seat(self.recording.context.dealer),
            ),
            single_game: self.standing_unknown(),
            kontra_reviews: coach.kontra_reviews(),
            moments,
        }))
    }

    /// The first eligible decision with an analysis still due.
    fn next_review_decision(&self) -> Option<usize> {
        let coach = self.review.coach.as_ref()?;
        (0..self.decisions.len()).find(|&i| {
            self.decisions[i].options > 1
                && self.review.failed.get(i) != Some(&true)
                && !coach.jobs_at(self.decisions[i].prefix).is_empty()
        })
    }
}
