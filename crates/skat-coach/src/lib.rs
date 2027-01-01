// SPDX-License-Identifier: EUPL-1.2

//! Live coach (M5): turns one [`Analysis`] of `skat-analysis` into a
//! structured [`Explanation`] (D-13): what to think about, which options
//! there are and how they compare, with the reasons the estimates give.
//!
//! The coach does not compute strategy of its own ("coach and AI do not
//! compute separately"): every fact is an analysis observation, every
//! inferred distribution an analysis inference, every comparison an
//! analysis estimate. The coach only ranks, groups and labels them by the
//! documented thresholds below (`docs/coach.md`, D-48). It returns no
//! texts; frontends translate the structure.
//!
//! Before the move a frontend shows [`Hints`] stage by stage (D-49).
//! An explicit request at Drücken can reveal sampled discard advice;
//! automatic hints conceal it.
//! Only the explicitly entered [`guided`] dialogue may reveal its shared
//! Easy rule card after an attempt or deliberate reveal (D-49);
//! after the move [`review`] judges the chosen action, and at the end of
//! the game [`moments`] picks zero to three teachable moments, one per
//! [`Concept`]. The player may choose one concept as focus; the coach
//! never diagnoses one.
//!
//! Information boundary: [`explain`] takes the deciding seat's
//! [`PlayerView`] and the analysis of exactly that view (D-23).
//!
//! Lessons (D-53): the analysis gathers the permitted [`Evidence`] and
//! checks lesson predicates ([`Lesson::check`]); the coach only selects a
//! lesson with [`teach`] and falls back to the model comparison when none
//! applies. [`lesson_content`] hands the cited facts of a taught lesson,
//! or the exact mechanisms of the chosen card, to the frontend as plain
//! data. Before card play these are the own hand structure and the legal
//! game values ([`LessonContent::HandStructure`],
//! [`LessonContent::GameValue`]). Requested discard advice separately
//! carries sampled outcomes and exact card facts.

pub mod bidding;
pub mod declaration;
pub mod game_plan;
pub mod guided;
pub mod kontra;
pub mod play;
pub mod reading;
pub mod series;

use skat_analysis::declaration_plan::{Shortfall, shortfall};
use skat_analysis::discard_advice::{DiscardCandidate, rank as rank_discards};
use skat_analysis::hand_plan::{self, PlanError, PlanStatus, REAL_CHANCE, WEAK_WIN_CHANCE};
use skat_analysis::lesson::{catalogue, compare as compare_options, gather};
use skat_analysis::sampling::World;
use skat_analysis::{Budget, Cancel, analyze, analyze_known, utility};
pub use skat_core::Spitzen;
use skat_core::{
    Action, Announcement, Card, Contract, GameType, KontraLevel, OmniscientView, Phase, PlayerView,
    Seat, spitzen,
};

pub use skat_analysis::lesson::{
    Check, Claim, Comparison, Evidence, EvidenceClass, GAME_VALUE, HAND_STRUCTURE, Item, Lesson,
    LessonId, LessonKind, PARTNER_OVERTAKE, PROVEN_VOID, REMAINING_TRUMPF, Reliability, Role,
    Snapshot, Source, TRUMPF_VULNERABILITY,
};
pub use skat_analysis::mechanism::{Abstich, Certainty, Mechanism, MechanismKind, Overtake};
pub use skat_analysis::preplay::{ContractValue, GameValues, Range, Reach, SkatState, Structure};

pub use skat_analysis::reading::{CardReading, Cause, Likelihood};
pub use skat_analysis::sampling::Place;
pub use skat_analysis::{
    Analysis, Assumption, CardClass, Estimate, Inference, Observation, Status, TrumpfSets,
};
pub use skat_core::Follow;

/// Differences up to this many Seeger-Fabian points count as equal
/// (double-dummy values resolve scoring classes, so options often tie).
pub const TIE_POINTS: f64 = 1.0;

/// At most this many equally good choices are named beside the advice.
pub const DISCARD_EQUALS: usize = 3;

/// Requested discard recommendation and the choices as good as it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiscardAdvice {
    /// The named pair and game.
    pub best: DiscardCandidate,
    /// Other pairs or games as good as `best`, at most [`DISCARD_EQUALS`].
    #[cfg_attr(feature = "serde", serde(default))]
    pub equal: Vec<DiscardCandidate>,
    /// Highest game outcome for each pair, used after the choice.
    pub pairs: Vec<(skat_core::CardSet, f64)>,
    /// Paired uncertainty against `best` of the best game of each pair, in
    /// the same order.
    #[cfg_attr(feature = "serde", serde(default))]
    pub pair_margins: Vec<(skat_core::CardSet, Option<f64>)>,
    /// Set when the pickup did not help: the named game is probably lost
    /// (#860).
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub lost: Option<Lost>,
    /// Set when the named game's value does not reach the bid on its own
    /// (#889); said before anything else.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub shortfall: Option<Shortfall>,
}

/// What is left when the named game is probably lost (#860).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Lost {
    /// Every compared choice is probably lost, not only the named one.
    pub every: bool,
    /// The named game still wins at least as often as [`REAL_CHANCE`].
    pub real_chance: bool,
    /// Another choice with a better chance that costs more on average.
    pub hope: Option<Hope>,
}

/// A choice that wins more often than the named one.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Hope {
    /// Its pair and game.
    pub candidate: DiscardCandidate,
    /// Its win chance in percent.
    pub win_percent: u8,
}

impl DiscardAdvice {
    /// Whether the chosen pair is a mistake worth naming: it costs at least
    /// [`MOMENT_POINTS`] and more than its noise margin.
    pub fn is_mistake(&self, chosen: skat_core::CardSet) -> bool {
        let score = self.pairs.iter().find(|(pair, _)| *pair == chosen);
        let margin = self.pair_margins.iter().find(|(pair, _)| *pair == chosen);
        match (score, margin) {
            (Some((_, score)), Some((_, Some(margin)))) => {
                let cost = self.best.mean - score;
                cost >= MOMENT_POINTS && cost > *margin
            }
            _ => false,
        }
    }
}

fn discard_advice(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<DiscardAdvice> {
    let ranked = rank_discards(view, budget.samples, seed, cancel)?;
    let best = ranked.first()?.clone();
    let equal = ranked
        .iter()
        .filter(|c| c.equal)
        .take(DISCARD_EQUALS)
        .cloned()
        .collect();
    let mut pairs = Vec::new();
    let mut pair_margins = Vec::new();
    for candidate in &ranked {
        if !pairs.iter().any(|(cards, _)| *cards == candidate.cards) {
            pairs.push((candidate.cards, candidate.mean));
            pair_margins.push((candidate.cards, candidate.paired_margin));
        }
    }
    let lost = lost(&best, &ranked);
    let shortfall = shortfall(
        best.game,
        view.bid,
        // The named game's other announcements for the same two cards.
        ranked
            .iter()
            .filter(|c| c.cards == best.cards)
            .map(|c| Announcement {
                ouvert: c.ouvert,
                ..Announcement::plain(c.game)
            }),
        |game| spitzen(game, view.hand),
    );
    Some(DiscardAdvice {
        lost,
        best,
        equal,
        pairs,
        pair_margins,
        shortfall,
    })
}

/// `None` unless the named choice is probably lost. A hope is only named if
/// the named game has no real chance and the other one has, on enough deals
/// to say so.
fn lost(best: &DiscardCandidate, ranked: &[DiscardCandidate]) -> Option<Lost> {
    if best.win_chance >= WEAK_WIN_CHANCE {
        return None;
    }
    let real_chance = best.win_chance >= REAL_CHANCE;
    let hope = ranked
        .iter()
        .filter(|c| {
            !real_chance && c.win_chance >= REAL_CHANCE && c.effective_samples >= HOPE_SAMPLES
        })
        .max_by(|a, b| {
            a.win_chance
                .total_cmp(&b.win_chance)
                .then(a.mean.total_cmp(&b.mean))
        })
        .map(|c| Hope {
            candidate: c.clone(),
            win_percent: (c.win_chance * 100.0).round().clamp(0.0, 100.0) as u8,
        });
    Some(Lost {
        every: ranked.iter().all(|c| c.win_chance < WEAK_WIN_CHANCE),
        real_chance,
        hope,
    })
}

/// Fewest effective deals behind a named hope.
const HOPE_SAMPLES: f64 = 16.0;

/// An option is weak, worth a warning, when it is expected to cost at
/// least this many Seeger-Fabian points against the best option, and more
/// than its noise margin.
pub const WEAK_POINTS: f64 = 10.0;

/// The noise margin of a comparison is this many combined standard errors.
pub const MARGIN_SE: f64 = 2.0;

/// Win chances or throw-in probabilities that differ by less than this are
/// not mentioned as a reason.
pub const CHANCE_STEP: f64 = 0.05;

/// A worse choice counts as a bad moment of the debriefing only if it is
/// expected to cost at least this many Seeger-Fabian points; smaller
/// losses are a neutral moment at most and get the note after the move.
pub const MOMENT_POINTS: f64 = 5.0;

/// At most this many primary moments in the end-of-game debriefing, at
/// most one per [`Concept`] (see [`moments`]). A product default to test
/// with learners, not a research-established optimum.
pub const PRIMARY_MOMENTS: usize = 3;

/// A teaching concept: one per supported lesson of the catalogue. The
/// player may choose one as the optional focus of a learning game; the
/// coach never chooses or diagnoses one by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Concept {
    /// [`HAND_STRUCTURE`]: own Buben, Trumpf and Spitzen.
    HandStructure,
    /// [`GAME_VALUE`]: legal game values against the bid.
    GameValue,
    /// [`PROVEN_VOID`]: a seat that did not follow holds no such card.
    ProvenVoid,
    /// [`REMAINING_TRUMPF`]: where the Trumpf are, as far as known.
    RemainingTrumpf,
    /// [`TRUMPF_VULNERABILITY`]: a later seat can trump a full side card.
    TrumpfVulnerability,
    /// [`PARTNER_OVERTAKE`]: the partner, playing last, can beat the
    /// declarer's card.
    PartnerOvertake,
}

impl Concept {
    /// Every concept, in the order of a game: before card play first.
    pub const ALL: [Concept; 6] = [
        Concept::HandStructure,
        Concept::GameValue,
        Concept::ProvenVoid,
        Concept::RemainingTrumpf,
        Concept::TrumpfVulnerability,
        Concept::PartnerOvertake,
    ];

    /// The key of its lesson ([`LessonId::key`]).
    pub fn key(self) -> &'static str {
        match self {
            Concept::HandStructure => HAND_STRUCTURE,
            Concept::GameValue => GAME_VALUE,
            Concept::ProvenVoid => PROVEN_VOID,
            Concept::RemainingTrumpf => REMAINING_TRUMPF,
            Concept::TrumpfVulnerability => TRUMPF_VULNERABILITY,
            Concept::PartnerOvertake => PARTNER_OVERTAKE,
        }
    }

    /// The concept of a lesson; `None` for a lesson outside the catalogue.
    pub fn of(id: &LessonId) -> Option<Concept> {
        Concept::ALL.into_iter().find(|c| c.key() == id.key)
    }

    /// A mechanism lesson (after the move, with a reliable comparison).
    pub fn mechanism(self) -> bool {
        matches!(
            self,
            Concept::TrumpfVulnerability | Concept::PartnerOvertake
        )
    }
}

/// A lesson that applies at a decision, with what it says (D-53).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Taught {
    /// Its concept.
    pub concept: Concept,
    /// The lesson and the evidence it cites.
    pub teaching: Teaching,
    /// What it says.
    pub content: LessonContent,
}

/// Every lesson of `lessons` that applies to `evidence` (with the chosen
/// option's `comparison` after the move, `None` before it), has a
/// [`Concept`] and content, in the order of `lessons`.
pub fn taught(
    lessons: &[Lesson],
    evidence: &Evidence,
    comparison: Option<&Comparison>,
) -> Vec<Taught> {
    lessons
        .iter()
        .filter_map(|lesson| {
            let Check::Applies { items } = lesson.check(evidence, comparison) else {
                return None;
            };
            let concept = Concept::of(&lesson.id)?;
            let teaching = Teaching::Lesson {
                id: lesson.id.clone(),
                items,
            };
            let content = lesson_content(&teaching, evidence, comparison)?;
            Some(Taught {
                concept,
                teaching,
                content,
            })
        })
        .collect()
}

/// The lesson to show of `taught`: the one of `focus` if it applies,
/// otherwise the first.
pub fn pick(taught: &[Taught], focus: Option<Concept>) -> Option<&Taught> {
    taught
        .iter()
        .find(|t| Some(t.concept) == focus)
        .or_else(|| taught.first())
}

/// The kind of decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Decision {
    /// Say a bid value or pass (asking seat).
    Bid,
    /// Hold or pass (answering seat).
    Answer,
    /// Play Hand or pick up the Skat.
    Pickup,
    /// Put two cards into the Skat (Drücken).
    Discard,
    /// Announce the game.
    Announce,
    /// Play a card; Kontra may be one of the options.
    Card,
    /// Kontra or not, in the Ouvert decision round.
    Kontra,
    /// Answer Kontra with Re or not.
    Re,
}

/// What the declarer has to achieve in this game (rule facts of the
/// contract); the defenders try to prevent it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Objective {
    /// No game announced yet: the analysis values each option by how the
    /// game that follows is likely to end.
    Undecided,
    /// At least this many Augen (61, or 90 with Schneider announced).
    Augen {
        /// Augen the declarer needs.
        target: u8,
    },
    /// Every trick (Schwarz announced).
    AllTricks,
    /// No trick at all (Null).
    NoTrick,
}

/// Something worth thinking about, with its kind of evidence.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Consideration {
    /// A fact the seat knows exactly (card counting).
    Known(Observation),
    /// Where a decisive hidden card probably sits, from the opponent model
    /// ([`reading`]).
    Reading(CardReading),
}

/// How an option compares with the best one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Judgement {
    /// The highest value.
    Best,
    /// Equal within [`TIE_POINTS`] or within the noise margin.
    Equivalent,
    /// Worse beyond the noise margin, by less than [`WEAK_POINTS`].
    Worse,
    /// Worse beyond the noise margin and by at least [`WEAK_POINTS`].
    Weak,
    /// Evaluated on fewer distributions than the best options (Drücken
    /// screening); not compared.
    Screened,
    /// No distribution finished for it.
    NotEvaluated,
}

/// Why one option differs from another, read off the two estimates.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Reason {
    /// The deciding seat's party wins with this probability (this option)
    /// against `other` (the compared option).
    WinChance {
        /// This option.
        this: f64,
        /// The compared option.
        other: f64,
    },
    /// Expected value for the seat in Seeger-Fabian points (for a defender
    /// including half of the declarer's lost game points, see
    /// `skat_analysis::utility`).
    Points {
        /// This option.
        this: f64,
        /// The compared option.
        other: f64,
    },
    /// Expected game points of the declarer's list entry (with Kontra/Re);
    /// the defenders want them low.
    DeclarerPoints {
        /// This option.
        this: f64,
        /// The compared option.
        other: f64,
    },
    /// Probability that all pass and the deal is thrown in.
    ThrownIn {
        /// This option.
        this: f64,
        /// The compared option.
        other: f64,
    },
    /// Both options lead to the same value (within [`TIE_POINTS`]).
    SameValue,
    /// The difference is within the noise margin of the estimates.
    WithinUncertainty,
}

/// One legal option, compared.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ComparedOption {
    /// The action.
    pub action: Action,
    /// Whether a player would ordinarily weigh it ([`natural`]).
    pub natural: bool,
    /// Its standing.
    pub judgement: Judgement,
    /// The analysis estimate, unchanged.
    pub estimate: Option<Estimate>,
    /// Value used for ranking (`skat_analysis::utility`).
    pub value: Option<f64>,
    /// How much lower its value is than the best option's (0 for the best).
    pub gap: f64,
    /// Noise margin of that gap: [`MARGIN_SE`] combined standard errors.
    pub margin: f64,
    /// The option the reasons compare with: the best option, or for the
    /// best option the runner-up.
    pub compared_with: Option<Action>,
    /// Differences to `compared_with`.
    pub reasons: Vec<Reason>,
}

/// Overall reading of the comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Verdict {
    /// Only one legal option.
    Forced,
    /// The best option is better than every other beyond the noise margin.
    Clear,
    /// Several options are equivalent to the best.
    Close {
        /// Number of options equivalent to the best (without it).
        equivalent: u8,
    },
    /// No option has an estimate.
    Unknown,
}

/// What the estimates rest on.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Basis {
    /// Distributions evaluated completely.
    pub finished: u32,
    /// Distributions planned.
    pub planned: u32,
    /// `true` if every consistent distribution was enumerated.
    pub enumerated: bool,
    /// Effective sample size of the bidding-evidence weights.
    pub effective_samples: f64,
    /// `true` if the options were evaluated in the real deal (God Mode,
    /// D-62).
    pub known: bool,
}

/// The coach's structured explanation of one decision.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Explanation {
    /// Exact contrast between legal cards, from shared analysis.
    pub card_contrast: Option<skat_analysis::prompt::CardContrast>,
    /// Sampled discard and game advice, only for the pickup decision.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub discard_advice: Option<DiscardAdvice>,
    /// The deciding seat.
    pub seat: Seat,
    /// The kind of decision.
    pub decision: Decision,
    /// The seat's role.
    pub role: Role,
    /// What the declarer has to achieve.
    pub objective: Objective,
    /// Status of the analysis. Only [`Status::Complete`] backs a
    /// recommendation, an important-decision mark or a warning.
    pub status: Status,
    /// The legal actions in the order of the view: the neutral order in
    /// which [`Hints`] list them, independent of their values.
    pub actions: Vec<Action>,
    /// The bid value reached when deciding (to name "hold" later).
    pub bid: u16,
    /// Hand game, once decided (to name announcements later).
    pub hand_game: Option<bool>,
    /// The trick being played, from 1, during card play.
    pub trick: Option<u8>,
    /// Facts and inferences worth thinking about, facts first.
    pub considerations: Vec<Consideration>,
    /// Every legal option, best first.
    pub options: Vec<ComparedOption>,
    /// Expected final Augen of the own party after each of the equally rated
    /// cards of a Farbspiel or Grand ([`skat_analysis::equal_order`]).
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub finer: Vec<(Card, f64)>,
    /// Overall reading.
    pub verdict: Verdict,
    /// Whether this is an important decision (D-48): complete, and a
    /// natural option is weak.
    pub important: bool,
    /// What the estimates rest on.
    pub basis: Basis,
    /// Model assumptions behind the estimates.
    pub assumptions: Vec<Assumption>,
    /// The permitted evidence of the decision, with provenance.
    pub evidence: Evidence,
    /// The comparison of each legal action with the best, in the order of
    /// `actions`.
    pub comparisons: Vec<Comparison>,
}

/// The lesson the coach teaches at a decision, if any (D-53).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Teaching {
    /// A supported lesson applies.
    Lesson {
        /// The lesson.
        id: LessonId,
        /// The evidence it cites (indices into [`Evidence::items`]).
        items: Vec<usize>,
    },
    /// No supported lesson applies: only the model comparison is
    /// available, no strategic reason.
    Fallback,
}

/// The first lesson of `lessons` that applies to `evidence` (with the
/// chosen option's `comparison` after the move, `None` before it), or the
/// fallback.
pub fn teach(lessons: &[Lesson], evidence: &Evidence, comparison: Option<&Comparison>) -> Teaching {
    lessons
        .iter()
        .find_map(|lesson| match lesson.check(evidence, comparison) {
            Check::Applies { items } => Some(Teaching::Lesson {
                id: lesson.id.clone(),
                items,
            }),
            Check::Fails(_) => None,
        })
        .unwrap_or(Teaching::Fallback)
}

/// What a taught lesson says, as plain data for the frontend's copy
/// (`docs/coach.md`): the attention question before the move, the
/// evidence, exception and transfer question after it. Taken from the
/// cited exact evidence or the comparison's exact mechanisms only; nothing
/// is computed here.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LessonContent {
    /// [`REMAINING_TRUMPF`]: where the Trumpf are as far as the seat knows.
    RemainingTrumpf {
        /// The game (Farbspiel or Grand).
        game: GameType,
        /// The Trumpf by what the seat knows; unseen ones are not assigned
        /// to a seat.
        sets: TrumpfSets,
    },
    /// [`PROVEN_VOID`]: seats that did not follow the led class.
    ProvenVoid {
        /// The game.
        game: GameType,
        /// The new voids, each with the card that proved it.
        voids: Vec<ProvenVoid>,
    },
    /// [`TRUMPF_VULNERABILITY`]: after the move only. Opponents playing
    /// later in the trick who can trump the chosen side card, each possibly
    /// or certainly; never that they will.
    TrumpfVulnerability {
        /// The game (Farbspiel or Grand).
        game: GameType,
        /// One entry per opponent, in play order.
        threats: Vec<Abstich>,
    },
    /// [`PARTNER_OVERTAKE`]: after the move only. The partner, playing
    /// last, can beat the declarer's card, possibly or certainly.
    PartnerOvertake {
        /// The game (Farbspiel or Grand).
        game: GameType,
        /// The mechanism.
        overtake: Overtake,
    },
    /// [`HAND_STRUCTURE`]: own Buben, Trumpf and Spitzen per Farbspiel and
    /// Grand, in the order Kreuz, Pik, Herz, Karo, Grand. Names no game as
    /// better.
    HandStructure {
        /// One entry per candidate game.
        games: Vec<Structure>,
    },
    /// [`GAME_VALUE`]: the value the game must reach and every contract
    /// still possible with its value range, in the order Kreuz, Pik, Herz,
    /// Karo, Grand, Null. Reaching the value only avoids Überreizen; it
    /// says nothing about winning and names no contract as better.
    GameValue {
        /// The value the game must reach.
        value: u16,
        /// During bidding: `value` is what a Bid or Hold commits to, not
        /// the bid reached.
        bidding: bool,
        /// Kontra/Re is configured; it does not change the game value.
        kontra_re: bool,
        /// What the seat knows about the Skat.
        skat: SkatState,
        /// Per game type, its contracts measured against `value`.
        games: Vec<(GameType, Vec<ContractValue>)>,
    },
}

/// A void proven by not following suit, with its evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProvenVoid {
    /// The seat that did not follow.
    pub seat: Seat,
    /// The class it holds no card of.
    pub follow: Follow,
    /// The trick, from 1.
    pub trick: u8,
    /// The card led.
    pub led: Card,
    /// The card the seat played instead.
    pub card: Card,
}

/// The content of `teaching` from the items of `evidence` it cites, or for
/// a mechanism from the mechanisms of the chosen option's `comparison`
/// (only if it is reliable); `None` for the fallback, an unknown lesson or
/// missing evidence (then the frontend shows no lesson).
pub fn lesson_content(
    teaching: &Teaching,
    evidence: &Evidence,
    comparison: Option<&Comparison>,
) -> Option<LessonContent> {
    let Teaching::Lesson { id, items } = teaching else {
        return None;
    };
    let cited = || items.iter().filter_map(|&i| evidence.items.get(i));
    match id.key.as_ref() {
        HAND_STRUCTURE => {
            let games: Vec<Structure> = cited()
                .filter_map(|item| match item.claim {
                    Claim::Fact(Observation::Structure(s)) => Some(s),
                    _ => None,
                })
                .collect();
            return (!games.is_empty()).then_some(LessonContent::HandStructure { games });
        }
        GAME_VALUE => {
            let (value, kontra_re) = cited().find_map(|item| match item.claim {
                Claim::Fact(Observation::Commitment { value, kontra_re }) => {
                    Some((value, kontra_re))
                }
                _ => None,
            })?;
            let values: Vec<GameValues> = cited()
                .filter_map(|item| match item.claim {
                    Claim::Fact(Observation::GameValues(v)) => Some(v),
                    _ => None,
                })
                .collect();
            let skat = values.first()?.skat;
            return Some(LessonContent::GameValue {
                value,
                bidding: evidence.snapshot.phase == Phase::Reizen,
                kontra_re,
                skat,
                games: values.iter().map(|v| (v.game, v.against(value))).collect(),
            });
        }
        _ => {}
    }
    let game = evidence.snapshot.game?;
    let mechanisms = || {
        comparison
            .filter(|c| c.reliability == Reliability::Reliable)
            .map_or(&[][..], |c| c.mechanisms.as_slice())
            .iter()
    };
    match id.key.as_ref() {
        TRUMPF_VULNERABILITY => {
            let threats: Vec<Abstich> = mechanisms()
                .filter_map(|m| match m {
                    Mechanism::Abstich(a) => Some(*a),
                    Mechanism::Overtake(_) => None,
                })
                .collect();
            (!threats.is_empty()).then_some(LessonContent::TrumpfVulnerability { game, threats })
        }
        PARTNER_OVERTAKE => mechanisms().find_map(|m| match m {
            Mechanism::Overtake(o) => Some(LessonContent::PartnerOvertake { game, overtake: *o }),
            Mechanism::Abstich(_) => None,
        }),
        REMAINING_TRUMPF => cited().find_map(|item| match item.claim {
            Claim::Fact(Observation::TrumpfSets(sets)) => {
                Some(LessonContent::RemainingTrumpf { game, sets })
            }
            _ => None,
        }),
        PROVEN_VOID => {
            let voids: Vec<ProvenVoid> = cited()
                .filter_map(|item| {
                    let Claim::Fact(Observation::Void { seat, follow }) = item.claim else {
                        return None;
                    };
                    item.sources.iter().find_map(|s| match *s {
                        Source::Trick {
                            index,
                            seat: s,
                            led,
                            card,
                        } if s == seat => Some(ProvenVoid {
                            seat,
                            follow,
                            trick: index + 1,
                            led,
                            card,
                        }),
                        _ => None,
                    })
                })
                .collect();
            (!voids.is_empty()).then_some(LessonContent::ProvenVoid { game, voids })
        }
        _ => None,
    }
}

/// Why the coach warns before an action. It names no alternative (D-49):
/// the better option is shown only after the game.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Warning {
    /// The chosen, weak option; `gap` is the expected loss.
    pub chosen: ComparedOption,
}

/// How much of the analysis the coach reveals before the move (D-49), one
/// stage per request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Stage {
    /// Objective, sure facts and likely inferences.
    Considerations,
    /// Plus the options in neutral order and a qualitative hint.
    Situation,
    /// Plus every option's figures, still in neutral order.
    Figures,
}

impl Stage {
    /// The stage revealed after this one.
    pub fn next(self) -> Option<Stage> {
        match self {
            Stage::Considerations => Some(Stage::Situation),
            Stage::Situation => Some(Stage::Figures),
            Stage::Figures => None,
        }
    }
}

/// Qualitative reading of a decision that names no option.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Situation {
    /// Only one legal option.
    Forced,
    /// One option is better than all others beyond the noise margin.
    OneStandsOut,
    /// This many options (two or more) are about equally good, the best
    /// among them.
    SeveralEqual {
        /// Number of options about as good as the best, the best included.
        count: u8,
    },
    /// No reliable reading (analysis incomplete or nothing evaluated).
    Unclear,
}

/// Stage [`Stage::Situation`]: the options and a hint, no judgement.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SituationHint {
    /// The qualitative reading.
    pub situation: Situation,
    /// Important decision: a natural option costs clearly (D-48).
    pub important: bool,
    /// The legal options in neutral order.
    pub options: Vec<Action>,
}

/// Stage [`Stage::Figures`]: one option's estimate, without judgement.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OptionFigures {
    /// The option.
    pub action: Action,
    /// The analysis estimate, if any distribution finished for it.
    pub estimate: Option<Estimate>,
}

/// What the coach shows before the move. Automatic stages do not rank
/// options; explicitly requested Null or discard advice can name a choice.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Hints {
    /// An exact contrast shown with the situation, if no lesson applies.
    pub card_contrast: Option<skat_analysis::prompt::CardContrast>,
    /// Explicitly requested Null card advice, if available.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub null_advice: Option<NullAdvice>,
    /// The requested Null comparison could not identify a reliable card.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "std::ops::Not::not")
    )]
    pub null_unclear: bool,
    /// Recommendation for an explicitly requested discard decision.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub discard_advice: Option<DiscardAdvice>,
    /// The revealed stage.
    pub stage: Stage,
    /// The kind of decision.
    pub decision: Decision,
    /// The seat's role.
    pub role: Role,
    /// What the declarer has to achieve.
    pub objective: Objective,
    /// Status of the analysis.
    pub status: Status,
    /// Facts and inferences worth thinking about, facts first.
    pub considerations: Vec<Consideration>,
    /// From [`Stage::Situation`] on.
    pub situation: Option<SituationHint>,
    /// From [`Stage::Figures`] on, in the order of `situation.options`.
    pub figures: Option<Vec<OptionFigures>>,
    /// What the estimates rest on.
    pub basis: Basis,
    /// Model assumptions behind the estimates.
    pub assumptions: Vec<Assumption>,
    /// The permitted evidence; it names no action.
    pub evidence: Evidence,
    /// A fact lesson at most: mechanisms need the move first. With a
    /// focus, the focused lesson if it applies.
    pub teaching: Teaching,
    /// What that lesson says; before the move a frontend shows only its
    /// attention question.
    pub lesson: Option<LessonContent>,
    /// The concept of that lesson.
    pub concept: Option<Concept>,
    /// From [`Stage::Situation`] on, ask the generic comparison question
    /// only when no supported lesson supplies a specific question. It is
    /// independent of the ranking (D-49).
    pub compare_question: bool,
}

impl Hints {
    /// Whether a supported lesson backs these hints (pedagogical
    /// eligibility, separate from [`SituationHint::important`]).
    pub fn teachable(&self) -> bool {
        self.lesson.is_some()
    }
}

/// The coach's hints for `e` up to `stage`, without a focus.
pub fn hints(e: &Explanation, stage: Stage) -> Hints {
    hints_for(e, stage, None)
}

/// The coach's hints for `e` up to `stage`. With a `focus`, its lesson is
/// shown when it applies; otherwise the first lesson that applies. Only
/// fact lessons can apply before the move, and they depend on the evidence
/// alone, never on the ranking (D-49).
pub fn hints_for(e: &Explanation, stage: Stage, focus: Option<Concept>) -> Hints {
    let all = taught(&catalogue(), &e.evidence, None);
    let shown = pick(&all, focus);
    let situation = (stage >= Stage::Situation).then(|| SituationHint {
        situation: match e.verdict {
            Verdict::Forced => Situation::Forced,
            _ if !e.complete() => Situation::Unclear,
            Verdict::Clear => Situation::OneStandsOut,
            Verdict::Close { equivalent } => Situation::SeveralEqual {
                count: equivalent.saturating_add(1),
            },
            Verdict::Unknown => Situation::Unclear,
        },
        important: e.important,
        options: e.actions.clone(),
    });
    let figures = (stage >= Stage::Figures).then(|| {
        e.actions
            .iter()
            .map(|&action| OptionFigures {
                action,
                estimate: e.option(action).and_then(|o| o.estimate),
            })
            .collect()
    });
    Hints {
        card_contrast: (stage >= Stage::Situation && shown.is_none())
            .then_some(e.card_contrast)
            .flatten(),
        null_advice: None,
        null_unclear: false,
        discard_advice: e.discard_advice.clone(),
        stage,
        decision: e.decision,
        role: e.role,
        objective: e.objective,
        status: e.status,
        considerations: e.considerations.clone(),
        situation,
        figures,
        basis: e.basis,
        assumptions: e.assumptions.clone(),
        evidence: e.evidence.clone(),
        teaching: shown.map_or(Teaching::Fallback, |t| t.teaching.clone()),
        lesson: shown.map(|t| t.content.clone()),
        concept: shown.map(|t| t.concept),
        compare_question: stage >= Stage::Situation && shown.is_none() && e.card_contrast.is_none(),
    }
}

/// The requested card of a Null or Null Ouvert with its reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NullAdvice {
    /// Recommended legal card.
    pub card: Card,
    /// A defender's card with its reason ([`skat_analysis::null_defence`]).
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub defence: Option<skat_analysis::null_defence::Defence>,
    /// The declarer's card with its reason ([`skat_analysis::null_declarer`]).
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub declarer: Option<skat_analysis::null_declarer::Declarer>,
}

/// The requested advice of a Null defender: every decision gets a card.
/// With `all` (God Mode) it rests on the real deal.
pub fn null_defence(
    view: &PlayerView,
    all: Option<&OmniscientView>,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<NullAdvice> {
    use skat_analysis::null_defence::{advise, advise_known};
    let defence = match all {
        Some(all) => advise_known(view, World::from_omniscient(all), cancel),
        None => advise(view, budget, seed, cancel),
    }?;
    Some(NullAdvice {
        card: defence.card,
        defence: Some(defence),
        declarer: None,
    })
}

/// [`null_defence`] of the decision `explanation` explains, whose card
/// becomes the best option (#881): advice and review name the same card.
pub fn lead_with_null_defence(
    view: &PlayerView,
    explanation: &mut Explanation,
    all: Option<&OmniscientView>,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<NullAdvice> {
    let advice = null_defence(view, all, budget, seed, cancel)?;
    explanation.lead_with(view, advice.card);
    Some(advice)
}

/// The ranking of a Null declarer's legal cards: the advice and how every
/// other card compares with it. With `all` (God Mode) it rests on the real
/// deal. The live advice, the note after the move and the review all use it.
pub fn null_declarer(
    view: &PlayerView,
    all: Option<&OmniscientView>,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<skat_analysis::null_declarer::Ranking> {
    use skat_analysis::null_declarer::{advise, advise_known};
    match all {
        Some(all) => advise_known(view, World::from_omniscient(all), seed, cancel),
        None => advise(view, seed, cancel),
    }
}

/// Makes the card of `ranking` the best option of `explanation`, as
/// [`lead_with_null_defence`] does for a defender (#881).
pub fn lead_with_null_declarer(
    view: &PlayerView,
    explanation: &mut Explanation,
    ranking: &skat_analysis::null_declarer::Ranking,
) {
    explanation.lead_with(view, ranking.advice.card);
}

/// The debrief of the card a Null declarer played; `None` if it was as good
/// as the advised one.
pub fn null_declarer_debrief(
    ranking: &skat_analysis::null_declarer::Ranking,
    action: Action,
) -> Option<CardDebrief> {
    use skat_analysis::null_declarer::Judged;
    let Action::Play(card) = action else {
        return None;
    };
    if ranking.scores.len() < 2 {
        return None;
    }
    match ranking.judge(card)? {
        Judged::Fine => None,
        Judged::Unclear => Some(CardDebrief::Unclear),
        Judged::Worse(_) => Some(CardDebrief::Better {
            card: ranking.advice.card,
            reason: None,
            reading: None,
            null: Some(ranking.advice),
        }),
    }
}

/// The short note on an own move right after it (D-49).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Note {
    /// The best option was chosen.
    Good,
    /// An option about as good as the best.
    AboutEqual,
    /// Somewhat weaker than the best ([`Judgement::Worse`]).
    SomewhatWeaker,
    /// Clearly weaker than the best ([`Judgement::Weak`]).
    ClearlyWeaker,
    /// There was no choice.
    Forced,
    /// No reliable judgement (analysis incomplete, option not compared).
    Uncertain,
}

/// Result of comparing a played card after the decision. A model pattern
/// is conditional evidence from sampled lines, never a known hidden card.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CardDebrief {
    /// There is not enough evidence to call a card better.
    Unclear,
    /// A clear model gap identifies a legal alternative.
    Better {
        /// The alternative card from the player's own hand.
        card: Card,
        /// Supported model pattern, or none when its cause is unclear.
        reason: Option<skat_analysis::debrief::Reason>,
        /// The clearly located card that made the difference: a reading
        /// mistake ([`skat_analysis::reading::mistake_reading`]).
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        reading: Option<CardReading>,
        /// A Null declarer's advised card with its reason.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        null: Option<skat_analysis::null_declarer::Declarer>,
    },
}

/// Forms a post-play judgement from the existing analysis and optional paired
/// continuations of the same view. Only a gap of at least `WEAK_POINTS`,
/// exceeding the existing uncertainty margin, is called a mistake. Sampled
/// analyses need at least 20 effective worlds. Unavailable continuations do
/// not invent a tactical explanation.
pub fn card_debrief(
    e: &Explanation,
    action: Action,
    paired: Option<&skat_analysis::debrief::SampledDivergences>,
) -> Option<CardDebrief> {
    let Action::Play(chosen_card) = action else {
        return None;
    };
    let chosen = e.option(action)?;
    let Some(Action::Play(best)) = e.best().map(|o| o.action) else {
        return Some(CardDebrief::Unclear);
    };
    let reliable = e.status == Status::Complete
        && !e.basis.known
        && e.basis.finished == e.basis.planned
        && (e.basis.enumerated || e.basis.effective_samples >= 20.0);
    if reliable && matches!(chosen.judgement, Judgement::Best | Judgement::Equivalent) {
        return None;
    }
    if !reliable
        || chosen.judgement != Judgement::Weak
        || chosen.gap < WEAK_POINTS
        || chosen.gap <= chosen.margin
        || chosen_card == best
        // The advised card can rest on more than the search's ranking.
        || e.best().is_some_and(|o| o.gap >= chosen.gap)
    {
        return Some(CardDebrief::Unclear);
    }
    Some(CardDebrief::Better {
        card: best,
        reason: paired.and_then(|p| p.supported_pattern()),
        reading: None,
        null: None,
    })
}

/// One own decision judged after the move.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MoveReview {
    /// The sampled recommendation when the chosen discard was weaker.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub discard_advice: Option<DiscardAdvice>,
    /// The kind of decision.
    pub decision: Decision,
    /// The seat's role.
    pub role: Role,
    /// Status of the analysis.
    pub status: Status,
    /// The bid value reached when deciding.
    pub bid: u16,
    /// Hand game, once decided.
    pub hand_game: Option<bool>,
    /// The trick, from 1, during card play.
    pub trick: Option<u8>,
    /// Whether the decision was important (D-48).
    pub important: bool,
    /// Whether there was only one legal option.
    pub forced: bool,
    /// What the seat knew and could infer then.
    pub considerations: Vec<Consideration>,
    /// The chosen option.
    pub chosen: ComparedOption,
    /// The best option, if one was evaluated.
    pub best: Option<ComparedOption>,
    /// The costliest natural weak option, which a good decision avoided.
    pub trap: Option<ComparedOption>,
    /// What the estimates rest on.
    pub basis: Basis,
    /// Model assumptions behind the estimates.
    pub assumptions: Vec<Assumption>,
    /// The permitted evidence of the decision.
    pub evidence: Evidence,
    /// The chosen option compared with the best.
    pub comparison: Comparison,
    /// The first lesson that applies, or the fallback to the model
    /// comparison.
    pub teaching: Teaching,
    /// What that lesson says.
    pub lesson: Option<LessonContent>,
    /// Every lesson that applies, in catalogue order (the first is
    /// `teaching`); a focus picks among them ([`MoveReview::lesson_for`]).
    pub taught: Vec<Taught>,
}

impl MoveReview {
    /// The lesson to show with `focus` ([`pick`]); `None` without a
    /// supported lesson.
    pub fn lesson_for(&self, focus: Option<Concept>) -> Option<&Taught> {
        pick(&self.taught, focus)
    }

    /// The short note on the move.
    pub fn note(&self) -> Note {
        if self.forced {
            return Note::Forced;
        }
        if self.status != Status::Complete {
            return Note::Uncertain;
        }
        match self.chosen.judgement {
            Judgement::Best => Note::Good,
            Judgement::Equivalent => Note::AboutEqual,
            Judgement::Worse => Note::SomewhatWeaker,
            Judgement::Weak => Note::ClearlyWeaker,
            Judgement::Screened | Judgement::NotEvaluated => Note::Uncertain,
        }
    }
}

/// Judges `chosen` in the decision `e` explains. `None` if `chosen` is not
/// one of its options.
pub fn review(e: &Explanation, chosen: Action) -> Option<MoveReview> {
    let comparison = e.comparisons.iter().find(|c| c.chosen == chosen)?.clone();
    let taught = taught(&catalogue(), &e.evidence, Some(&comparison));
    let teaching = taught
        .first()
        .map_or(Teaching::Fallback, |t| t.teaching.clone());
    let chosen = e.option(chosen)?.clone();
    let trap = e
        .options
        .iter()
        .filter(|o| o.natural && o.judgement == Judgement::Weak)
        .max_by(|a, b| a.gap.total_cmp(&b.gap))
        .cloned();
    Some(MoveReview {
        discard_advice: e
            .discard_advice
            .as_ref()
            .filter(|advice| match chosen.action {
                Action::Discard(cards) => advice.is_mistake(cards),
                _ => false,
            })
            .cloned(),
        decision: e.decision,
        role: e.role,
        status: e.status,
        bid: e.bid,
        hand_game: e.hand_game,
        trick: e.trick,
        important: e.important,
        forced: e.verdict == Verdict::Forced,
        considerations: e.considerations.clone(),
        chosen,
        best: e.best().cloned(),
        trap,
        basis: e.basis,
        assumptions: e.assumptions.clone(),
        evidence: e.evidence.clone(),
        lesson: taught.first().map(|t| t.content.clone()),
        comparison,
        teaching,
        taught,
    })
}

/// How the model rated the choice at a moment of the debriefing. It
/// orders moments with the same lesson weight; it is never a quota.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MomentKind {
    /// An important decision decided well: a costly natural option avoided
    /// (complete analysis).
    Good,
    /// A clearly or somewhat weaker option chosen, losing at least
    /// [`MOMENT_POINTS`] (complete analysis).
    Bad,
    /// Neither: about equal, a small difference, or a provisional analysis.
    /// The lesson is the point of the moment.
    Neutral,
}

/// One primary moment of the end-of-game debriefing.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Moment {
    /// The model's reading of the choice.
    pub kind: MomentKind,
    /// The concept the moment teaches; no other moment has it.
    pub concept: Concept,
    /// `concept` is the player's focus.
    pub focused: bool,
    /// What the lesson says.
    pub lesson: LessonContent,
    /// The decision.
    pub review: MoveReview,
    /// Position of the decision in the `reviews` passed to [`moments`], so
    /// a caller can attach what it kept about that decision (issue #47).
    pub index: usize,
}

/// The primary moments of a game's own decisions (`reviews` in game
/// order), zero to [`PRIMARY_MOMENTS`], shown in game order.
///
/// Eligible is a decision with a choice and a supported lesson
/// ([`MoveReview::lesson_for`] with `focus`); a score gap or an avoided
/// trap alone never is. Fact lessons are exact, so a provisional analysis
/// stays eligible, as a [`MomentKind::Neutral`] moment. Eligible moments
/// are taken in this order, at most one per concept:
///
/// 1. the lesson of `focus`;
/// 2. a complete analysis rating the choice clearly ([`MomentKind::Good`]
///    or [`MomentKind::Bad`]);
/// 3. a mechanism lesson (exact, after the move) before a fact lesson;
/// 4. the larger loss or avoided trap;
/// 5. game order.
///
/// No minimum of good or bad moments; a game without an eligible decision
/// has none.
pub fn moments(reviews: &[MoveReview], focus: Option<Concept>) -> Vec<Moment> {
    let mut eligible: Vec<(usize, MomentKind, f64, &Taught)> = reviews
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.forced)
        .filter_map(|(i, r)| {
            let taught = r.lesson_for(focus)?;
            let (kind, signal) = signal(r);
            Some((i, kind, signal, taught))
        })
        .collect();
    eligible.sort_by(|a, b| {
        let focused = |t: &Taught| Some(t.concept) == focus;
        focused(b.3)
            .cmp(&focused(a.3))
            .then((b.1 != MomentKind::Neutral).cmp(&(a.1 != MomentKind::Neutral)))
            .then(b.3.concept.mechanism().cmp(&a.3.concept.mechanism()))
            .then(b.2.total_cmp(&a.2))
            .then(a.0.cmp(&b.0))
    });
    let mut chosen: Vec<(usize, MomentKind, &Taught)> = Vec::new();
    for (i, kind, _, taught) in eligible {
        if chosen.len() == PRIMARY_MOMENTS {
            break;
        }
        if chosen.iter().all(|c| c.2.concept != taught.concept) {
            chosen.push((i, kind, taught));
        }
    }
    chosen.sort_by_key(|c| c.0);
    chosen
        .into_iter()
        .map(|(i, kind, taught)| Moment {
            kind,
            concept: taught.concept,
            focused: Some(taught.concept) == focus,
            lesson: taught.content.clone(),
            review: reviews[i].clone(),
            index: i,
        })
        .collect()
}

/// The model's reading of a review and its weight: the loss of a weaker
/// choice or the loss of the trap avoided; only complete analyses count.
fn signal(r: &MoveReview) -> (MomentKind, f64) {
    if r.status != Status::Complete {
        return (MomentKind::Neutral, 0.0);
    }
    let gap = r.chosen.gap;
    match r.chosen.judgement {
        Judgement::Worse | Judgement::Weak if gap >= MOMENT_POINTS => (MomentKind::Bad, gap),
        Judgement::Best | Judgement::Equivalent if r.important => match &r.trap {
            Some(t) => (MomentKind::Good, t.gap),
            None => (MomentKind::Neutral, 0.0),
        },
        _ => (MomentKind::Neutral, 0.0),
    }
}

impl Explanation {
    /// `true` if the analysis finished; otherwise the explanation is
    /// provisional at best.
    pub fn complete(&self) -> bool {
        self.status == Status::Complete
    }

    /// The best option, if any was evaluated.
    pub fn best(&self) -> Option<&ComparedOption> {
        self.options
            .first()
            .filter(|o| o.judgement == Judgement::Best)
    }

    /// Makes the advised `card` the best option, so that the after-move hint,
    /// the review and the drills name the card the advice names (#881). The
    /// former best keeps its judgement and stays a good move; `gap` and
    /// `margin` stay as measured. What was compared with the former best is
    /// compared with `card`.
    pub(crate) fn lead_with(&mut self, view: &PlayerView, card: Card) {
        let action = Action::Play(card);
        let Some((former, former_estimate)) = self.best().map(|o| (o.action, o.estimate)) else {
            return;
        };
        let Some(at) = self.options.iter().position(|o| o.action == action) else {
            return;
        };
        let (Some(advised), Some(former_estimate)) = (self.options[at].estimate, former_estimate)
        else {
            return;
        };
        // At a Kontra turn the best option may be the Kontra choice itself,
        // which no card replaces.
        if former == action || !matches!(former, Action::Play(_)) {
            return;
        }
        self.options[at].judgement = Judgement::Best;
        self.options[..=at].rotate_right(1);
        let role = self.role;
        for o in &mut self.options {
            let other = if o.action == action {
                (former, former_estimate)
            } else if o.compared_with == Some(former) {
                (action, advised)
            } else {
                continue;
            };
            if let Some(estimate) = o.estimate {
                o.compared_with = Some(other.0);
                o.reasons = reasons(view, role, &estimate, &other.1);
            }
        }
    }

    /// The comparison of `action`.
    pub fn option(&self, action: Action) -> Option<&ComparedOption> {
        self.options.iter().find(|o| o.action == action)
    }

    /// Pedagogical eligibility before the move: a supported (fact) lesson
    /// applies, with a `focus` that lesson. Separate from
    /// [`Explanation::important`] and from warnings, which stay engine
    /// judgements; automatic teaching needs this.
    pub fn teachable(&self, focus: Option<Concept>) -> bool {
        let all = taught(&catalogue(), &self.evidence, None);
        match focus {
            Some(c) => all.iter().any(|t| t.concept == c),
            None => !all.is_empty(),
        }
    }

    /// The warning before `action`: only for a complete analysis in which
    /// `action` is [`Judgement::Weak`].
    pub fn warning(&self, action: Action) -> Option<Warning> {
        if !self.complete() {
            return None;
        }
        let chosen = self.option(action)?;
        (chosen.judgement == Judgement::Weak).then(|| Warning {
            chosen: chosen.clone(),
        })
    }
}

/// Explains the decision of `view.seat` from `analysis`, which must be the
/// analysis of `view`. `None` if it is not this seat's turn or the analysis
/// belongs to another decision.
pub fn explain(view: &PlayerView, analysis: &Analysis) -> Option<Explanation> {
    if view.legal_actions.is_empty()
        || analysis.status == Status::NoDecision
        || analysis.seat != view.seat
        || analysis.phase != view.phase
        || analysis
            .options
            .iter()
            .map(|o| o.action)
            .ne(view.legal_actions.iter().copied())
    {
        return None;
    }
    let decision = decision(view);
    let role = Role::of(view);
    let options = compare(view, analysis, role);
    let verdict = verdict(&options);
    let important = analysis.status == Status::Complete
        && options
            .iter()
            .filter(|o| {
                matches!(
                    o.judgement,
                    Judgement::Best | Judgement::Equivalent | Judgement::Worse | Judgement::Weak
                )
            })
            .count()
            >= 2
        && options
            .iter()
            .any(|o| o.judgement == Judgement::Weak && natural(view, o.action));
    Some(Explanation {
        card_contrast: skat_analysis::prompt::card_contrast(view),
        discard_advice: None,
        seat: view.seat,
        decision,
        role,
        objective: view.contract.map_or(Objective::Undecided, objective),
        status: analysis.status,
        actions: view.legal_actions.clone(),
        bid: view.bid,
        hand_game: view.hand_game,
        trick: (view.phase == Phase::Spiel).then(|| view.tricks.len() as u8 + 1),
        considerations: considerations(view, analysis, decision, role),
        options,
        finer: Vec::new(),
        verdict,
        important,
        basis: Basis {
            finished: analysis.effort.finished,
            planned: analysis.effort.planned,
            enumerated: analysis.effort.enumerated,
            effective_samples: analysis.effort.effective_samples,
            known: analysis.effort.known,
        },
        assumptions: analysis.assumptions.clone(),
        evidence: gather(view, analysis),
        comparisons: view
            .legal_actions
            .iter()
            .filter_map(|&a| compare_options(view, analysis, a))
            .collect(),
    })
}

/// Analyses `view` with `skat-analysis` and explains it: the one call a
/// live coach needs. `None` if it is not this seat's turn or the view is
/// inconsistent.
pub fn advise(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
) -> Option<Explanation> {
    advise_in_series(view, budget, seed, None, cancel)
}

/// [`advise`] in a fixed-length series: where the standing calls for another
/// bidding action than the single game, the bidding options are not rated, so
/// neither answer is called a mistake by the single game's points (D-80).
pub fn advise_in_series(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    standing: Option<&series::Standing>,
    cancel: Option<&Cancel>,
) -> Option<Explanation> {
    let mut analysis = analyze(view, fact_budget(view, budget), seed, cancel).ok()?;
    value_bidding(view, &mut analysis, standing, cancel)?;
    let mut explanation = explain(view, &analysis)?;
    if view.phase == Phase::Druecken {
        explanation.discard_advice = discard_advice(view, budget, seed, cancel);
    }
    Some(explanation)
}

/// Fair experimental search, with an optional provisional explanation.
pub fn advise_experimental(
    view: &PlayerView,
    budget: Budget,
    seed: u64,
    cancel: Option<&Cancel>,
    preview: Option<&mut dyn FnMut(Explanation)>,
) -> Option<Explanation> {
    let analysis_budget = fact_budget(view, budget);
    let analysis = match preview {
        Some(send) => skat_analysis::analyze_experimental(
            view,
            analysis_budget,
            seed,
            cancel,
            Some(&mut |a| {
                if let Some(e) = explain(view, a) {
                    send(e);
                }
            }),
        ),
        None => skat_analysis::analyze_experimental(view, analysis_budget, seed, cancel, None),
    }
    .ok()?;
    let mut explanation = explain(view, &analysis)?;
    if view.phase == Phase::Druecken {
        explanation.discard_advice = discard_advice(view, budget, seed, cancel);
    }
    Some(explanation)
}

/// Like [`advise`], but every option is evaluated in the real deal
/// `all`, as Mephisto does: the all-seeing coach of God Mode (D-62).
/// Discard recommendations still use only the permitted view and sampled
/// worlds. `None` if it is not this seat's turn, or `all`
/// does not belong to the position of `view`.
pub fn advise_known(
    view: &PlayerView,
    all: &OmniscientView,
    budget: Budget,
    cancel: Option<&Cancel>,
) -> Option<Explanation> {
    let analysis = analyze_known(
        view,
        World::from_omniscient(all),
        fact_budget(view, budget),
        cancel,
    )
    .ok()?;
    let mut explanation = explain(view, &analysis)?;
    if view.phase == Phase::Druecken {
        explanation.discard_advice = discard_advice(view, budget, decision_seed(0, view), cancel);
    }
    Some(explanation)
}

/// Bidding is valued by the estimate of the bidding advice, not by the option
/// evaluation, so advice, move rating and review agree (D-80): a bid or hold
/// is worth playing the best game at that value, a pass is worth 0. The coach
/// that sees all cards (God Mode, hindsight) keeps judging the real deal.
/// Where the series standing decides, no bidding option gets a value.
fn value_bidding(
    view: &PlayerView,
    analysis: &mut Analysis,
    standing: Option<&series::Standing>,
    cancel: Option<&Cancel>,
) -> Option<()> {
    if view.phase != Phase::Reizen || view.declarer.is_some() {
        return Some(());
    }
    let plan = match hand_plan::evaluate_bidding(view, cancel) {
        Ok(plan) => plan,
        Err(PlanError::Cancelled) => {
            analysis.status = Status::Cancelled;
            return Some(());
        }
        Err(_) => return None,
    };
    let by_standing = standing
        .is_some_and(|s| bidding::standing_decides(&plan, s, view.bid, &view.legal_actions));
    for option in &mut analysis.options {
        if by_standing {
            option.estimate = None;
            continue;
        }
        let bid = match option.action {
            Action::Bid(value) => Some(value),
            Action::Hold => Some(view.bid),
            _ => None,
        };
        let at = bid.and_then(|v| plan.at_bid(v));
        option.estimate = Some(Estimate {
            win_chance: at.map_or(0.0, |b| b.win_chance),
            expected_score: at.map_or(0.0, |b| b.expected_score),
            expected_game_points: 0.0,
            thrown_in: 0.0,
            score_std_error: at.map_or(0.0, |b| b.std_error),
            samples: plan.finished,
            exact: false,
        });
    }
    if analysis.status != Status::Cancelled {
        analysis.status = match plan.status {
            PlanStatus::Complete => Status::Complete,
            PlanStatus::Partial => Status::BudgetExhausted,
        };
    }
    analysis.effort.planned = plan.planned;
    analysis.effort.finished = plan.finished;
    analysis.effort.effective_samples = f64::from(plan.finished);
    analysis.effort.enumerated = false;
    analysis.effort.known = false;
    analysis.assumptions = vec![
        Assumption::UniformHiddenCards,
        Assumption::BiddingEvidence,
        Assumption::DoubleDummyPlay,
    ];
    Some(())
}

// The pair/game rollout supplies discard comparisons. The legacy search
// evaluates the pair only and then chooses a declaration by a rule; it must
// not delay the requested joint comparison or be mistaken for that result.
// Still gather its exact pre-play facts, leaving its estimates provisional.
fn fact_budget(view: &PlayerView, budget: Budget) -> Budget {
    if view.phase == Phase::Druecken {
        Budget {
            samples: 1,
            nodes_per_task: 1,
        }
    } else {
        budget
    }
}

fn decision(view: &PlayerView) -> Decision {
    let has = |a: Action| view.legal_actions.contains(&a);
    match view.phase {
        Phase::Reizen if has(Action::Hold) => Decision::Answer,
        Phase::Reizen => Decision::Bid,
        Phase::SkatAufnahme => Decision::Pickup,
        Phase::Druecken => Decision::Discard,
        Phase::Ansage => Decision::Announce,
        _ if has(Action::Re) => Decision::Re,
        _ if has(Action::KeinKontra) => Decision::Kontra,
        _ => Decision::Card,
    }
}

fn objective(contract: Contract) -> Objective {
    match contract.game {
        GameType::Null => Objective::NoTrick,
        _ if contract.schwarz => Objective::AllTricks,
        _ if contract.schneider => Objective::Augen { target: 90 },
        _ => Objective::Augen { target: 61 },
    }
}

/// Options a player would ordinarily weigh: every option except jump bids
/// above the next bid value and Schneider or Schwarz announcements. Only
/// these make a decision important (D-48); warnings cover every option.
pub fn natural(view: &PlayerView, action: Action) -> bool {
    match action {
        Action::Bid(value) => {
            view.legal_actions
                .iter()
                .filter_map(|a| match a {
                    Action::Bid(v) => Some(*v),
                    _ => None,
                })
                .min()
                == Some(value)
        }
        Action::Announce(a) => !a.schneider && !a.schwarz,
        _ => true,
    }
}

fn considerations(
    view: &PlayerView,
    analysis: &Analysis,
    decision: Decision,
    role: Role,
) -> Vec<Consideration> {
    let playing = view.phase == Phase::Spiel;
    let mut out: Vec<Consideration> = analysis
        .observations
        .iter()
        .filter(|o| match o {
            Observation::Void { .. } | Observation::TrumpsOut { .. } => playing,
            // Shown by the remaining-Trumpf lesson only.
            Observation::TrumpfSets(_) => false,
            Observation::AugenWon {
                declarer,
                defenders,
            } => playing && declarer + defenders > 0,
            Observation::AugenOut { .. } => playing,
            Observation::SkatKnown { .. } => true,
            Observation::BidShown { seat, .. } => *seat != view.seat,
            Observation::KontraEligible { .. } => {
                role == Role::Declarer
                    || decision == Decision::Kontra
                    || view.legal_actions.contains(&Action::Kontra)
            }
            // Shown by the hand-structure and game-value lessons only.
            Observation::Structure(_)
            | Observation::GameValues(_)
            | Observation::Commitment { .. } => false,
        })
        .copied()
        .map(Consideration::Known)
        .collect();
    out.extend(
        reading::decisive(analysis, view)
            .into_iter()
            .map(Consideration::Reading),
    );
    out
}

/// Ranks the options: fully evaluated ones by value, then screened ones,
/// then unevaluated ones; ties keep the order of the legal actions.
fn compare(view: &PlayerView, analysis: &Analysis, role: Role) -> Vec<ComparedOption> {
    let most = analysis
        .options
        .iter()
        .filter_map(|o| o.estimate.map(|e| e.samples))
        .max()
        .unwrap_or(0);
    let tier = |e: &Option<Estimate>| match e {
        Some(e) if e.samples == most => 0,
        Some(_) => 1,
        None => 2,
    };
    let mut ranked: Vec<(usize, u8, f64)> = analysis
        .options
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let value = o.estimate.map_or(f64::NEG_INFINITY, |e| utility(view, &e));
            (i, tier(&o.estimate), value)
        })
        .collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.total_cmp(&a.2)).then(a.0.cmp(&b.0)));
    let best = ranked
        .first()
        .filter(|r| r.1 == 0)
        .map(|r| analysis.options[r.0]);
    let runner_up = ranked
        .get(1)
        .filter(|r| r.1 == 0)
        .map(|r| analysis.options[r.0]);
    ranked
        .iter()
        .enumerate()
        .map(|(rank, &(i, tier, value))| {
            let option = analysis.options[i];
            let Some(estimate) = option.estimate else {
                return ComparedOption {
                    action: option.action,
                    natural: natural(view, option.action),
                    judgement: Judgement::NotEvaluated,
                    estimate: None,
                    value: None,
                    gap: 0.0,
                    margin: 0.0,
                    compared_with: None,
                    reasons: Vec::new(),
                };
            };
            let reference = if rank == 0 { runner_up } else { best };
            let reference = reference.and_then(|r| r.estimate.map(|e| (r.action, e)));
            let best_value = best
                .and_then(|b| b.estimate)
                .map_or(value, |e| utility(view, &e));
            let gap = (best_value - value).max(0.0);
            let margin = best.and_then(|b| b.estimate).map_or(0.0, |b| {
                MARGIN_SE * (b.score_std_error.powi(2) + estimate.score_std_error.powi(2)).sqrt()
            });
            let judgement = if tier == 1 {
                Judgement::Screened
            } else if rank == 0 {
                Judgement::Best
            } else if gap <= TIE_POINTS || gap <= margin {
                Judgement::Equivalent
            } else if gap >= WEAK_POINTS {
                Judgement::Weak
            } else {
                Judgement::Worse
            };
            let reasons = match reference {
                Some((_, other)) if tier == 0 => reasons(view, role, &estimate, &other),
                _ => Vec::new(),
            };
            ComparedOption {
                action: option.action,
                natural: natural(view, option.action),
                judgement,
                estimate: Some(estimate),
                value: Some(value),
                gap,
                margin,
                compared_with: reference.filter(|_| tier == 0).map(|(a, _)| a),
                reasons,
            }
        })
        .collect()
}

/// Differences between two estimates worth naming.
fn reasons(view: &PlayerView, role: Role, this: &Estimate, other: &Estimate) -> Vec<Reason> {
    let mut out = Vec::new();
    // A pass has no game to win: only the points compare in the bidding.
    let bidding = view.phase == Phase::Reizen;
    if !bidding && (this.win_chance - other.win_chance).abs() >= CHANCE_STEP {
        out.push(Reason::WinChance {
            this: this.win_chance,
            other: other.win_chance,
        });
    }
    if !bidding && (this.thrown_in - other.thrown_in).abs() >= CHANCE_STEP {
        out.push(Reason::ThrownIn {
            this: this.thrown_in,
            other: other.thrown_in,
        });
    }
    if role == Role::Defender
        && (this.expected_game_points - other.expected_game_points).abs() > TIE_POINTS
    {
        out.push(Reason::DeclarerPoints {
            this: this.expected_game_points,
            other: other.expected_game_points,
        });
    }
    let (a, b) = (utility(view, this), utility(view, other));
    let margin = MARGIN_SE * (this.score_std_error.powi(2) + other.score_std_error.powi(2)).sqrt();
    if (a - b).abs() <= TIE_POINTS {
        out.push(Reason::SameValue);
    } else {
        out.push(Reason::Points { this: a, other: b });
        if (a - b).abs() <= margin {
            out.push(Reason::WithinUncertainty);
        }
    }
    out
}

fn verdict(options: &[ComparedOption]) -> Verdict {
    let compared: Vec<&ComparedOption> = options
        .iter()
        .filter(|o| !matches!(o.judgement, Judgement::Screened | Judgement::NotEvaluated))
        .collect();
    if options.len() == 1 {
        return Verdict::Forced;
    }
    if compared.is_empty() {
        return Verdict::Unknown;
    }
    let equivalent = compared
        .iter()
        .filter(|o| o.judgement == Judgement::Equivalent)
        .count();
    if equivalent == 0 {
        Verdict::Clear
    } else {
        Verdict::Close {
            equivalent: equivalent.min(usize::from(u8::MAX)) as u8,
        }
    }
}

/// Sampling seed of the coach's analysis of `view`: `base` (the coach's own
/// seed, never a deal seed) mixed with public facts of the view, so the
/// same view and base give the same advice.
pub fn decision_seed(base: u64, view: &PlayerView) -> u64 {
    let kontra = match view.kontra {
        KontraLevel::None => 0,
        KontraLevel::Kontra => 1,
        KontraLevel::Re => 2,
    };
    let facts = [
        view.seat.index() as u64,
        view.phase as u64,
        u64::from(view.hand.bits()),
        view.bidding.len() as u64,
        view.tricks.len() as u64,
        view.current_trick.len() as u64,
        kontra,
        view.legal_actions.len() as u64,
    ];
    facts.iter().fold(base, |h, &f| mix(h, f))
}

/// SplitMix64 finaliser.
fn mix(hash: u64, value: u64) -> u64 {
    let mut z = hash ^ value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
