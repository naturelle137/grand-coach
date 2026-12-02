// SPDX-License-Identifier: EUPL-1.2

//! Versioned legal positions for #50's future focus sessions.
//! See `docs/practice-catalogue.md` for the independent reference contract.
//! No session or learning-history format is changed by this catalogue.

mod augen_target;
mod follow_suit;
mod null_defender;
mod null_exposure;
mod partner_lead;
mod public_reading;
mod reserved;
pub(crate) mod trick_news;
mod trick_safety;
mod trumpf_range;
mod trumpf_standing;
pub use follow_suit::FollowEvidence;
pub use public_reading::PublicEvidence;
pub use reserved::{RESERVED_CASES, ValidationSet};
pub use trick_safety::{Facet, SafetyAspect, SafetyFacts};
pub use trumpf_range::{RangeBound, RangeSeat, TrumpfEvidence};

use serde::{Deserialize, Serialize};
use skat_analysis::Knowledge;
use skat_analysis::counting::{Derivation, QuestionKind, derive};
pub use skat_analysis::mechanism::{AugenBalance, NullStayUnder, Staying, TrumpfLeft};
pub use skat_analysis::mechanism::{
    Certainty, Mechanism, MechanismKind, NextLead, NullOvertake, Overtaking,
};
use skat_analysis::mechanism::{
    absence, augen_balance, mechanisms, next_lead, null_overtake, trumpf_left,
};
pub use skat_analysis::partner_takes::PartnerTakes;
pub use skat_analysis::preplay::DiscardEffect;
use skat_analysis::preplay::{self, ContractValue, Structure};
pub use skat_coach::Concept;
use skat_core::{
    Action, Announcement, Card, CardSet, Deal, Follow, Game, GameType, Phase, PlayerView, Rank,
    RuleConfig, Seat, Suit,
};

/// The bounded practice families. Independent of persisted training topics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PracticeFamily {
    /// Exact Trumpf outside own hand, public play and known own Skat.
    RemainingTrumpf,
    /// Other seats publicly proven unable to serve a follow class.
    ProvenVoid,
    /// Conditional possibility of trumping a full side card.
    SideCardVulnerability,
    /// Conditional possibility of a later partner beating the declarer's lead.
    PartnerOvertaking,
    /// Own Trumpf and Spitzen before card play (pre-play view).
    HandStructure,
    /// Lowest game value that reaches a bid before card play (pre-play view).
    GameValue,
    /// Who leads the next trick after the last card of this one, and where
    /// the declarer then plays (seat order).
    NextLead,
    /// Whether a later defender can still take the trick from the Null
    /// declarer's winning card (possible, certain or absent).
    NullOvertaking,
    /// What a named two-card discard fixes: the Augen put into the Skat and
    /// the side suits left without a card (no discard is recommended).
    Druecken,
    /// The Augen a side still lacks to 61, 60 or 31 after a named last-seat
    /// card completes the trick (no card is recommended).
    AugenBalance,
    /// The fewest and most opposing Trumpf that can remain after the
    /// declarer's named Trumpf lead (no lead is recommended).
    OpposingTrumpf,
    /// Whether the Null declarer can still stay under after a defender's named
    /// card (no card is recommended).
    NullDefender,
    /// How many higher Trumpf can still be out above a named own Trumpf of
    /// the leading declarer (no card is recommended).
    TrumpfStanding,
    /// Whether a low lead of a held suit can be undercut by an unseen lower
    /// card of the defenders, for the Null declarer before the lead (no card
    /// is recommended).
    NullExposure,
    /// What public cards prove about a named seat following a named side suit,
    /// and what the own cards sharpen (no card is recommended).
    PublicReading,
    /// What the last completed trick newly proved about the other two seats,
    /// asked of the leading seat (no card is recommended).
    TrickNews,
    /// Whether a named seat can still follow a named side suit before the
    /// viewer leads, from the whole permitted view (no card is recommended).
    FollowSuit,
    /// Whether the partner can take a named lead of the leading defender
    /// (possible, certain or absent; no card is recommended).
    PartnerLead,
    /// The smallest or largest number of Trumpf the declarer or the partner
    /// can hold, for a leading defender (no card is recommended).
    TrumpfRange,
    /// Whether a later defender can still beat a named own card of the
    /// declarer, by a higher card of the led class or by Stechen (no card is
    /// recommended).
    TrickSafety,
    /// Whether 31, 61 or 90 Augen are still open, certain or out of reach for
    /// a side before the viewer leads (no card is recommended).
    AugenTarget,
}

impl PracticeFamily {
    /// The one family that practises the theme of a review or debriefing
    /// moment's lesson, or `None` when the catalogue has no matching family
    /// (then no practice is offered). A pure lookup: nothing is evaluated.
    pub const fn for_concept(concept: Concept) -> Option<PracticeFamily> {
        match concept {
            Concept::RemainingTrumpf => Some(PracticeFamily::RemainingTrumpf),
            Concept::ProvenVoid => Some(PracticeFamily::ProvenVoid),
            Concept::TrumpfVulnerability => Some(PracticeFamily::SideCardVulnerability),
            Concept::PartnerOvertake => Some(PracticeFamily::PartnerOvertaking),
            Concept::HandStructure => Some(PracticeFamily::HandStructure),
            Concept::GameValue => Some(PracticeFamily::GameValue),
        }
    }
}

/// Intended position within a future family sequence, not exposure evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaseRole {
    /// Candidate for a worked example.
    Introduction,
    /// Changed seat/surface candidate; held out only if not previously shown.
    Changed,
    /// Boundary or counterexample to prevent overgeneralisation.
    Boundary,
}

/// Stable catalogue identity. A changed position or meaning raises `version`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PracticeCase {
    index: u8,
}

/// Internal index of the certain-Abstich case; 12..=19 are reserved validation cases.
const SIDE_CERTAIN: u8 = 20;

/// All public revision-1 cases, in family then introduction/changed/boundary
/// order. Later cases follow their family's original three; indices 23..=25
/// are the Pik-Farbspiel transfer cases of three families; 26..=28 and
/// 29..=31 are the pre-play hand-structure and game-value families; 32 and 33
/// are the Pik-Farbspiel pair of the side-card family; 34..=37 are the
/// next-lead family; 38..=41 are the Null overtaking family; 42..=45 are the
/// Drücken family; 46 and 47 are the Pik-Farbspiel transfer cases of the
/// hand-structure and game-value families; 48..=51 are the Augen balance
/// family; 52..=55 are the higher-Trumpf family; 56..=59 are the
/// opposing-Trumpf family; 60..=63 are the Null defender family; 64..=67 are
/// the public-reading family; 68..=71 are the Null suit-exposure family;
/// 72..=75 are the trick-news family; 76..=79 are the follow-suit family;
/// 80..=83 are the partner-lead family; 84..=87 are the Trumpf-range family;
/// 88..=91 are the declarer trick-safety family; 92..=95 are the Augen-target
/// family.
pub const PRACTICE_CASES: [PracticeCase; 88] = [
    PracticeCase { index: 0 },
    PracticeCase { index: 1 },
    PracticeCase { index: 2 },
    PracticeCase { index: 3 },
    PracticeCase { index: 4 },
    PracticeCase { index: 5 },
    PracticeCase { index: 6 },
    PracticeCase { index: 7 },
    PracticeCase { index: 8 },
    PracticeCase { index: 9 },
    PracticeCase { index: 10 },
    PracticeCase { index: 11 },
    PracticeCase {
        index: SIDE_CERTAIN,
    },
    PracticeCase { index: 21 },
    PracticeCase { index: 22 },
    PracticeCase { index: 23 },
    PracticeCase { index: 24 },
    PracticeCase { index: 25 },
    PracticeCase { index: 26 },
    PracticeCase { index: 27 },
    PracticeCase { index: 28 },
    PracticeCase { index: 29 },
    PracticeCase { index: 30 },
    PracticeCase { index: 31 },
    PracticeCase { index: 32 },
    PracticeCase { index: 33 },
    PracticeCase { index: 34 },
    PracticeCase { index: 35 },
    PracticeCase { index: 36 },
    PracticeCase { index: 37 },
    PracticeCase { index: 38 },
    PracticeCase { index: 39 },
    PracticeCase { index: 40 },
    PracticeCase { index: 41 },
    PracticeCase { index: 42 },
    PracticeCase { index: 43 },
    PracticeCase { index: 44 },
    PracticeCase { index: 45 },
    PracticeCase { index: 46 },
    PracticeCase { index: 47 },
    PracticeCase { index: 48 },
    PracticeCase { index: 49 },
    PracticeCase { index: 50 },
    PracticeCase { index: 51 },
    PracticeCase { index: 52 },
    PracticeCase { index: 53 },
    PracticeCase { index: 54 },
    PracticeCase { index: 55 },
    PracticeCase { index: 56 },
    PracticeCase { index: 57 },
    PracticeCase { index: 58 },
    PracticeCase { index: 59 },
    PracticeCase { index: 60 },
    PracticeCase { index: 61 },
    PracticeCase { index: 62 },
    PracticeCase { index: 63 },
    PracticeCase { index: 64 },
    PracticeCase { index: 65 },
    PracticeCase { index: 66 },
    PracticeCase { index: 67 },
    PracticeCase { index: 68 },
    PracticeCase { index: 69 },
    PracticeCase { index: 70 },
    PracticeCase { index: 71 },
    PracticeCase { index: 72 },
    PracticeCase { index: 73 },
    PracticeCase { index: 74 },
    PracticeCase { index: 75 },
    PracticeCase { index: 76 },
    PracticeCase { index: 77 },
    PracticeCase { index: 78 },
    PracticeCase { index: 79 },
    PracticeCase { index: 80 },
    PracticeCase { index: 81 },
    PracticeCase { index: 82 },
    PracticeCase { index: 83 },
    PracticeCase { index: 84 },
    PracticeCase { index: 85 },
    PracticeCase { index: 86 },
    PracticeCase { index: 87 },
    PracticeCase { index: 88 },
    PracticeCase { index: 89 },
    PracticeCase { index: 90 },
    PracticeCase { index: 91 },
    PracticeCase { index: 92 },
    PracticeCase { index: 93 },
    PracticeCase { index: 94 },
    PracticeCase { index: 95 },
];

/// A factual question, without its answer or an option-quality judgement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PracticeQuestion {
    /// An exact count derived by shared analysis.
    Count(QuestionKind),
    /// Check a narrow consequence of this hypothetical legal card.
    Consequence {
        /// The hypothetical card; no preference over other legal cards.
        action: Action,
        /// The consequence being checked.
        kind: MechanismKind,
    },
    /// Own Trumpf or Spitzen of a candidate game, from the pre-play view.
    Structure {
        /// The candidate game (Farbspiel or Grand).
        game: GameType,
        /// What is counted.
        fact: HandFact,
    },
    /// The lowest value of a Hand contract of `game` that reaches the bid
    /// whatever the Skat is. No bid or game recommendation.
    LowestValue {
        /// The game type, Null included.
        game: GameType,
    },
    /// Which seat leads the next trick if this hypothetical legal card is
    /// played last in the trick, and at which position the declarer then
    /// plays. No preference over other legal cards.
    NextLead {
        /// The hypothetical card.
        action: Action,
    },
    /// Null declarer: can a defender playing later in this trick still take
    /// it from this hypothetical winning card? Answered by ability only
    /// (possible, certain or absent), never by a best card.
    NullOvertake {
        /// The hypothetical card.
        action: Action,
    },
    /// Null defender playing before the declarer: can the declarer still stay
    /// under after this hypothetical legal card? Answered by ability only
    /// (possible, certain or absent), never by a best card.
    NullStay {
        /// The hypothetical card.
        action: Action,
    },
    /// Declarer's twelve cards: what the named legal discard puts into the
    /// Skat or leaves open for the named game. No discard or game advice.
    Discard {
        /// The hypothetical `Action::Discard`.
        action: Action,
        /// The named game (Farbspiel or Grand).
        game: GameType,
        /// What is counted.
        fact: DiscardFact,
    },
    /// Leading defender: can the partner take the trick from this
    /// hypothetical legal lead? Answered by ability only (possible, certain
    /// or absent), never by a best card.
    PartnerLead {
        /// The hypothetical lead.
        action: Action,
    },
    /// Last seat: the Augen a side still lacks after the named legal card
    /// completes the trick. No card is recommended.
    Balance {
        /// The hypothetical `Action::Play` of the last seat.
        action: Action,
        /// Which side and threshold is counted.
        target: BalanceTarget,
    },
    /// Leading declarer: the most higher Trumpf that can still be in the other
    /// two hands above the named own Trumpf. No card is recommended.
    TrumpfStanding {
        /// The own Trumpf as `Action::Play`.
        action: Action,
    },
    /// Null declarer before the lead: can a defender hold an unseen card
    /// lower than every own card of this held suit? Answered by ability only
    /// (possible, certain or absent); no card is recommended.
    NullExposure {
        /// The held suit.
        suit: Suit,
    },
    /// Declarer leading or playing second in Farbspiel or Grand: can a later
    /// defender still beat the named legal card in the asked way? Answered by
    /// ability only (possible, certain or absent), never by a best card.
    TrickSafety {
        /// The own card as `Action::Play`.
        action: Action,
        /// Which way of beating the card is asked.
        aspect: SafetyAspect,
    },
    /// The viewer is to lead a fresh trick: is the named threshold (31, 61 or
    /// 90) of the named side already reached, still open or out of reach? No
    /// card is recommended.
    AugenTarget {
        /// Whose final Augen are asked about.
        side: TargetSide,
        /// One of `skat_analysis::augen_target::THRESHOLDS`.
        threshold: u8,
    },
    /// The declarer leads: the fewest or most opposing Trumpf that can remain
    /// in the defenders' hands after the named Trumpf lead. No lead is
    /// recommended.
    Opposing {
        /// The hypothetical `Action::Play` of a legal Trumpf lead.
        action: Action,
        /// Which bound is counted.
        bound: TrumpfBound,
    },
    /// Before a lead: can the named seat still follow the named side suit,
    /// from public cards alone? Answered by ability only (possible, certain or
    /// absent). No card is recommended.
    PublicReading {
        /// The side suit.
        suit: Suit,
        /// The seat asked about.
        seat: Seat,
    },
    /// The leading seat: for how many of the other two seats the completed
    /// trick newly proved a void or moved the Trumpf range beyond that seat's
    /// own Trumpf play. No card is recommended.
    TrickNews {
        /// Number of completed tricks; the trick asked about is the last.
        completed: u8,
    },
    /// Before a lead: can the named seat still follow the named side suit,
    /// from the whole view of the leader (own cards, earlier tricks, voids and
    /// the unknown Skat)? Answered by ability only (possible, certain or
    /// absent). No card is recommended.
    FollowSuit {
        /// The side suit.
        suit: Suit,
        /// The seat asked about.
        seat: Seat,
    },
    /// Leading defender: the smallest or largest number of Trumpf one named
    /// seat can hold. No card is recommended.
    TrumpfRange {
        /// The declarer or the partner.
        whose: RangeSeat,
        /// The seat asked about, named in the prompt.
        seat: Seat,
        /// Which end of the range is asked.
        bound: RangeBound,
    },
}

/// What a [`PracticeQuestion::Opposing`] counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrumpfBound {
    /// The fewest opposing Trumpf that can remain.
    Fewest,
    /// The most opposing Trumpf that can remain.
    Most,
}

impl TrumpfBound {
    /// The count this bound asks for.
    pub fn count(self, t: &TrumpfLeft) -> u8 {
        match self {
            Self::Fewest => t.min,
            Self::Most => t.max,
        }
    }
}

/// Which side a [`PracticeQuestion::AugenTarget`] asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetSide {
    /// The declarer's side.
    Declarer,
    /// The two defenders together.
    Defenders,
}

/// What a [`PracticeQuestion::Balance`] counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BalanceTarget {
    /// Augen the declarer still lacks to 61.
    DeclarerTo61,
    /// Augen the defenders still lack to 60.
    DefendersTo60,
    /// Augen the defenders still lack to 31.
    DefendersTo31,
}

impl BalanceTarget {
    /// The count this target asks for, or None when it is not exact: the
    /// declarer's total without a known own Skat is only a lower bound.
    pub fn count(self, b: &AugenBalance) -> Option<u8> {
        match self {
            Self::DeclarerTo61 => (!b.declarer_lower_bound).then_some(b.declarer_to_61),
            Self::DefendersTo60 => Some(b.defenders_to_60),
            Self::DefendersTo31 => Some(b.defenders_to_31),
        }
    }
}

/// What a [`PracticeQuestion::Discard`] counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscardFact {
    /// Augen of the two discarded cards.
    Augen,
    /// Side suits of the game in which no card is left in the hand.
    OpenSuits,
}

/// The own-hand fact a [`PracticeQuestion::Structure`] counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandFact {
    /// Trumpf of the game in the own ten cards (Buben included).
    Trumpf,
    /// Spitzen ("mit"/"ohne" count) of the own ten cards.
    Spitzen,
}

/// Only the historical permitted view and the question; no answer or seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PracticePosition {
    view: PlayerView,
    question: PracticeQuestion,
}

/// Explicit feedback, computed only from the frozen permitted view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PracticeFeedback {
    /// Exact count with its shared derivation; None means unsupported.
    Count(Option<Derivation>),
    /// Exact feasibility deductions, not a recommendation or model comparison.
    Consequences(Vec<Mechanism>),
    /// Own structure of the asked game with the counted fact; None means
    /// the view is no pre-play decision.
    Structure {
        /// What was counted.
        fact: HandFact,
        /// The full shared structure (Skat ranges included).
        structure: Option<Structure>,
    },
    /// Each contract of the asked game against the bid, with its value range.
    Value(Vec<ContractValue>),
    /// The next leader and the declarer's position; None means the card is
    /// not a legal third card of a Farbspiel or Grand trick.
    NextLead(Option<NextLead>),
    /// The later defenders' ability to take the trick; None means the card
    /// is not a legal, so-far winning declarer card in Null with a later seat.
    NullOvertake(Option<NullOvertake>),
    /// Whether the Null declarer can still stay under; None means the card is
    /// not a legal defender card before the declarer in a non-Ouvert Null.
    NullStay(Option<NullStayUnder>),
    /// The discard's effect; None means the action is no discard of the
    /// declarer's twelve cards for a suit game or Grand.
    Discard {
        /// What was counted.
        fact: DiscardFact,
        /// The shared effect of the named discard.
        effect: Option<DiscardEffect>,
    },
    /// The partner's ability to take the lead; None means the card is not a
    /// legal lead of a defender in a non-Ouvert Farbspiel or Grand.
    PartnerLead(Option<PartnerTakes>),
    /// The proven Augen balance; None means the card is not a legal last-seat
    /// card of a non-Ouvert Farbspiel or Grand trick.
    Balance {
        /// What was counted.
        target: BalanceTarget,
        /// The shared balance after the named card.
        balance: Option<AugenBalance>,
    },
    /// The proven Augen range of the asked side; None means the position or the
    /// threshold is not supported.
    AugenTarget {
        /// The side asked about.
        side: TargetSide,
        /// The threshold asked about.
        threshold: u8,
        /// The counting bound for that side from the permitted view.
        range: Option<skat_analysis::augen_target::AugenRange>,
    },
    /// The proven bounds on the opposing Trumpf left; None means the card is
    /// not a legal Trumpf lead of a declarer in a non-Ouvert Farbspiel or Grand.
    Opposing {
        /// What was counted.
        bound: TrumpfBound,
        /// The shared bounds after the named lead.
        left: Option<TrumpfLeft>,
    },
    /// The proven bounds; None means the card is not an own Trumpf of a
    /// leading non-Ouvert Farbspiel or Grand declarer.
    TrumpfStanding(Option<skat_analysis::standing::Standing>),
    /// The proven Trumpf range of the asked seat; None means the view is not
    /// a defender's lead of an empty trick in a Farbspiel or Grand, or the
    /// named seat is not that role.
    TrumpfRange {
        /// Which seat and end were asked.
        whose: RangeSeat,
        /// Which end of the range was asked.
        bound: RangeBound,
        /// The public evidence and the exact range.
        evidence: Option<TrumpfEvidence>,
    },
    /// The exposure of the named suit; None means the suit is not held or the
    /// position is not a non-Ouvert Null declarer's lead.
    NullExposure(Option<skat_analysis::null_exposure::SuitExposure>),
    /// The public and own-card answers for all seats; None means the position
    /// is not a lead of a non-Ouvert Farbspiel or Grand, or the suit is Trumpf.
    PublicReading(Option<PublicEvidence>),
    /// What the last completed trick newly proved; None means the position is
    /// no lead after a completed trick of a non-Ouvert, non-Null game.
    TrickNews(Option<skat_analysis::trick_news::TrickNews>),
    /// The exact follow status of both other seats; None means the position
    /// is not a lead of a non-Ouvert game, the suit is Trumpf, or the named
    /// seat is the viewer.
    FollowSuit(Option<follow_suit::FollowEvidence>),
    /// The exact answers and unseen beating cards; None means the position or
    /// card is not supported.
    TrickSafety {
        /// The way of beating the card that was asked.
        aspect: SafetyAspect,
        /// The exact answers; None when unsupported.
        facts: Option<SafetyFacts>,
    },
}

/// One observation the learner can name as what mattered. Plain typed choices,
/// never texts; none reveals an answer or a hidden card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Observation {
    /// A card of an earlier or the current trick (public).
    Card(Card),
    /// The own hand as a whole.
    OwnHand,
    /// The count of Trumpf not yet seen.
    TrumpfCount,
    /// Who plays after whom in the trick.
    SeatOrder,
}

/// A defective or unsupported catalogue identity/position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CatalogueError {
    /// Unknown internal catalogue index.
    UnknownCase,
    /// An anchored deal or recorded action is invalid.
    InvalidPosition,
}

impl PracticePosition {
    /// The position of a live Abstich or partner-overtaking question (#546):
    /// the same view and consequence question, so the accepted observations
    /// come from the one derivation below.
    pub(crate) fn live(view: PlayerView, card: Card, kind: MechanismKind) -> Self {
        Self {
            view,
            question: PracticeQuestion::Consequence {
                action: Action::Play(card),
                kind,
            },
        }
    }

    /// The position of a live next-lead question (#556).
    pub(crate) fn live_next_lead(view: PlayerView, card: Card) -> Self {
        Self {
            view,
            question: PracticeQuestion::NextLead {
                action: Action::Play(card),
            },
        }
    }

    /// The position of a live Null declarer overtaking question (#557).
    pub(crate) fn live_null_overtake(view: PlayerView, card: Card) -> Self {
        Self {
            view,
            question: PracticeQuestion::NullOvertake {
                action: Action::Play(card),
            },
        }
    }

    /// The position of a fresh Augen balance question (#615).
    pub(crate) fn live_balance(view: PlayerView, card: Card, target: BalanceTarget) -> Self {
        Self {
            view,
            question: PracticeQuestion::Balance {
                action: Action::Play(card),
                target,
            },
        }
    }

    /// The position of a live Augen balance question (#569); the target is
    /// the own side's, and no observation names it.
    pub(crate) fn live_augen_balance(view: PlayerView, card: Card) -> Self {
        let target = if view.declarer == Some(view.seat) {
            BalanceTarget::DeclarerTo61
        } else {
            BalanceTarget::DefendersTo60
        };
        Self::live_balance(view, card, target)
    }

    /// The position of a fresh Drücken question (#615).
    pub(crate) fn live_discard(
        view: PlayerView,
        cards: CardSet,
        game: GameType,
        fact: DiscardFact,
    ) -> Self {
        Self {
            view,
            question: PracticeQuestion::Discard {
                action: Action::Discard(cards),
                game,
                fact,
            },
        }
    }

    /// The position of a fresh opposing-Trumpf question (#635).
    pub(crate) fn live_opposing(view: PlayerView, card: Card, bound: TrumpfBound) -> Self {
        Self {
            view,
            question: PracticeQuestion::Opposing {
                action: Action::Play(card),
                bound,
            },
        }
    }

    /// The position of a fresh higher-Trumpf question (#635).
    pub(crate) fn live_trumpf_standing(view: PlayerView, card: Card) -> Self {
        Self {
            view,
            question: PracticeQuestion::TrumpfStanding {
                action: Action::Play(card),
            },
        }
    }

    /// The position of a fresh Augen-target question (#640).
    pub(crate) fn live_augen_target(view: PlayerView, side: TargetSide, threshold: u8) -> Self {
        Self {
            view,
            question: PracticeQuestion::AugenTarget { side, threshold },
        }
    }

    /// The position of a fresh defender Trumpf-range question (#640).
    pub(crate) fn live_trumpf_range(
        view: PlayerView,
        whose: RangeSeat,
        seat: Seat,
        bound: RangeBound,
    ) -> Self {
        Self {
            view,
            question: PracticeQuestion::TrumpfRange { whose, seat, bound },
        }
    }

    /// The position of a live Null defender stay-under question (#568).
    pub(crate) fn live_null_stay(view: PlayerView, card: Card) -> Self {
        Self {
            view,
            question: PracticeQuestion::NullStay {
                action: Action::Play(card),
            },
        }
    }

    /// The position of a fresh public-reading question (#637).
    pub(crate) fn live_public_reading(view: PlayerView, suit: Suit, seat: Seat) -> Self {
        Self {
            view,
            question: PracticeQuestion::PublicReading { suit, seat },
        }
    }

    /// The position of a fresh trick-news question (#638).
    pub(crate) fn live_trick_news(view: PlayerView, completed: u8) -> Self {
        Self {
            view,
            question: PracticeQuestion::TrickNews { completed },
        }
    }

    /// The position of a fresh follow-suit question (#638).
    pub(crate) fn live_follow_suit(view: PlayerView, suit: Suit, seat: Seat) -> Self {
        Self {
            view,
            question: PracticeQuestion::FollowSuit { suit, seat },
        }
    }

    /// The position of a fresh Null suit-exposure question (#636).
    pub(crate) fn live_null_exposure(view: PlayerView, suit: Suit) -> Self {
        Self {
            view,
            question: PracticeQuestion::NullExposure { suit },
        }
    }

    /// The position of a fresh trick-safety question (#639).
    pub(crate) fn live_trick_safety(view: PlayerView, card: Card, aspect: SafetyAspect) -> Self {
        Self {
            view,
            question: PracticeQuestion::TrickSafety {
                action: Action::Play(card),
                aspect,
            },
        }
    }

    /// The position of a fresh partner-lead question (#639).
    pub(crate) fn live_partner_lead(view: PlayerView, card: Card) -> Self {
        Self {
            view,
            question: PracticeQuestion::PartnerLead {
                action: Action::Play(card),
            },
        }
    }

    /// Historical acting seat's view. Unknown Skat remains unknown.
    pub fn view(&self) -> &PlayerView {
        &self.view
    }

    /// Question only. Feedback requires a separate call.
    pub fn question(&self) -> PracticeQuestion {
        self.question
    }

    /// Exact answer from existing analysis; no search or option ranking.
    pub fn feedback(&self) -> PracticeFeedback {
        match self.question {
            PracticeQuestion::Count(q) => {
                PracticeFeedback::Count(derive(&Knowledge::from_view(&self.view), q))
            }
            PracticeQuestion::Consequence { action, kind } => PracticeFeedback::Consequences(
                mechanisms(&self.view, action)
                    .into_iter()
                    .filter(|m| m.kind() == kind)
                    .collect(),
            ),
            PracticeQuestion::Structure { game, fact } => PracticeFeedback::Structure {
                fact,
                structure: preplay::structures(&self.view)
                    .into_iter()
                    .find(|s| s.game == game),
            },
            PracticeQuestion::NextLead { action } => {
                PracticeFeedback::NextLead(next_lead(&self.view, action))
            }
            PracticeQuestion::NullOvertake {
                action: Action::Play(card),
            } => PracticeFeedback::NullOvertake(null_overtake(&self.view, card)),
            PracticeQuestion::NullOvertake { .. } => PracticeFeedback::NullOvertake(None),
            PracticeQuestion::NullStay { action } => {
                PracticeFeedback::NullStay(null_defender::stay(&self.view, action))
            }
            PracticeQuestion::Discard { action, game, fact } => PracticeFeedback::Discard {
                fact,
                effect: match action {
                    Action::Discard(cards) => preplay::discard_effect(&self.view, game, cards),
                    _ => None,
                },
            },
            PracticeQuestion::PartnerLead { action } => {
                PracticeFeedback::PartnerLead(partner_lead::feedback(&self.view, action))
            }
            PracticeQuestion::Balance { action, target } => PracticeFeedback::Balance {
                target,
                balance: match action {
                    Action::Play(card) => augen_balance(&self.view, card),
                    _ => None,
                },
            },
            PracticeQuestion::AugenTarget { side, threshold } => PracticeFeedback::AugenTarget {
                side,
                threshold,
                range: augen_target::range(&self.view, side, threshold),
            },
            PracticeQuestion::Opposing { action, bound } => PracticeFeedback::Opposing {
                bound,
                left: match action {
                    Action::Play(card) => trumpf_left(&self.view, card),
                    _ => None,
                },
            },
            PracticeQuestion::TrickNews { .. } => {
                PracticeFeedback::TrickNews(skat_analysis::trick_news::trick_news(&self.view))
            }
            PracticeQuestion::TrumpfStanding { action } => {
                PracticeFeedback::TrumpfStanding(trumpf_standing::standing(&self.view, action))
            }
            PracticeQuestion::TrumpfRange { whose, seat, bound } => PracticeFeedback::TrumpfRange {
                whose,
                bound,
                evidence: TrumpfEvidence::of(&self.view, whose, seat),
            },
            PracticeQuestion::NullExposure { suit } => {
                PracticeFeedback::NullExposure(null_exposure::exposure(&self.view, suit))
            }
            PracticeQuestion::FollowSuit { suit, seat } => {
                PracticeFeedback::FollowSuit(follow_suit::evidence(&self.view, suit, seat))
            }
            PracticeQuestion::PublicReading { suit, seat } => {
                PracticeFeedback::PublicReading(public_reading::evidence(&self.view, suit, seat))
            }
            PracticeQuestion::TrickSafety { action, aspect } => PracticeFeedback::TrickSafety {
                aspect,
                facts: trick_safety::facts(&self.view, action),
            },
            PracticeQuestion::LowestValue { game } => PracticeFeedback::Value(
                preplay::commitment(&self.view)
                    .and_then(|bid| {
                        preplay::game_values(&self.view)
                            .into_iter()
                            .find(|v| v.game == game)
                            .map(|v| v.against(bid))
                    })
                    .unwrap_or_default(),
            ),
        }
    }
}

impl PracticePosition {
    /// Every card of an earlier or the current trick, in play order.
    fn table_cards(&self) -> Vec<Card> {
        let v = &self.view;
        v.tricks
            .iter()
            .flat_map(|t| t.cards)
            .chain(v.current_trick.cards.iter().flatten().copied())
            .collect()
    }

    /// The led card and the card that failed to follow it, in every trick led
    /// in `class`, for the seats flagged in `seats` (public voids only).
    fn void_evidence(&self, class: Follow, seats: [bool; 3]) -> Vec<Observation> {
        let v = &self.view;
        let Some(game) = v.contract.map(|c| c.game) else {
            return Vec::new();
        };
        let current: Vec<Card> = v.current_trick.cards.iter().flatten().copied().collect();
        let tricks = v
            .tricks
            .iter()
            .map(|t| (t.leader, t.cards.to_vec()))
            .chain(v.current_trick.leader.map(|l| (l, current)));
        let mut out = Vec::new();
        for (leader, cards) in tricks {
            if cards.first().is_none_or(|led| game.follow(*led) != class) {
                continue;
            }
            for (i, card) in cards.iter().enumerate().skip(1) {
                if seats[Seat::from_index(leader.index() + i).index()]
                    && game.follow(*card) != class
                {
                    out.push(Observation::Card(cards[0]));
                    out.push(Observation::Card(*card));
                }
            }
        }
        out
    }

    /// The typed options of the observation step: all public table cards, the
    /// own hand, the Trumpf count (no Trumpf in Null) and the seat order. They
    /// depend only on the permitted view, never on the answer.
    pub fn observation_options(&self) -> Vec<Observation> {
        let mut options: Vec<Observation> = self
            .table_cards()
            .into_iter()
            .map(Observation::Card)
            .collect();
        options.push(Observation::OwnHand);
        if self.view.contract.is_some_and(|c| c.game != GameType::Null) {
            options.push(Observation::TrumpfCount);
        }
        options.push(Observation::SeatOrder);
        options
    }

    /// Observations that support the answer, read from the structured
    /// provenance of `counting::derive` / `mechanism::mechanisms` (and
    /// `mechanism::absence` for a proven absence). Several may be valid.
    /// Empty where provenance names none: the step is then omitted, never scored.
    pub fn accepted_observations(&self) -> Vec<Observation> {
        let v = &self.view;
        let Some(game) = v.contract.map(|c| c.game) else {
            return Vec::new();
        };
        let table = self.table_cards();
        let mut found: Vec<Observation> = Vec::new();
        let cards_of = |class: Follow| {
            table
                .iter()
                .copied()
                .filter(move |c| game.follow(*c) == class)
                .map(Observation::Card)
                .collect::<Vec<_>>()
        };
        match self.question {
            PracticeQuestion::Count(QuestionKind::ProvenVoids { class }) => {
                let Some(Derivation::ProvenVoids { seats, .. }) = derive(
                    &Knowledge::from_view(v),
                    QuestionKind::ProvenVoids { class },
                ) else {
                    return Vec::new();
                };
                found.extend(self.void_evidence(class, seats));
            }
            PracticeQuestion::Count(_) => {}
            PracticeQuestion::Consequence {
                action: Action::Play(card),
                kind,
            } => {
                let list: Vec<Mechanism> = mechanisms(v, Action::Play(card))
                    .into_iter()
                    .filter(|m| m.kind() == kind)
                    .collect();
                let proven =
                    kind == MechanismKind::Abstich && list.is_empty() && absence(v, card).is_some();
                if proven || list.iter().any(|m| matches!(m, Mechanism::Abstich(_))) {
                    // The deciding seat's card, the Trumpf not seen and who
                    // plays later bound the possible trumping.
                    found.extend([Observation::OwnHand, Observation::TrumpfCount]);
                    found.push(Observation::SeatOrder);
                    found.extend(cards_of(game.follow(card)));
                    found.extend(cards_of(Follow::Trumpf));
                    found.extend(self.void_evidence(game.follow(card), [true; 3]));
                }
                for m in &list {
                    if let Mechanism::Overtake(o) = m {
                        found.push(Observation::SeatOrder);
                        if !(v.hand & game.cards_of(o.led)).is_empty() {
                            found.push(Observation::OwnHand);
                        }
                        found.extend(cards_of(o.led));
                        found.extend(self.void_evidence(o.led, [true; 3]));
                        if o.trumping || o.led == Follow::Trumpf {
                            found.push(Observation::TrumpfCount);
                            found.extend(cards_of(Follow::Trumpf));
                        }
                    }
                }
            }
            PracticeQuestion::NextLead { action } => {
                // The winner follows from the two cards already on the table
                // and the seat order; the named card is part of the question.
                if next_lead(v, action).is_some() {
                    found.push(Observation::SeatOrder);
                    found.extend(
                        v.current_trick
                            .cards
                            .iter()
                            .flatten()
                            .map(|c| Observation::Card(*c)),
                    );
                }
            }
            PracticeQuestion::NullOvertake {
                action: Action::Play(card),
            } => {
                // Exact from the led suit's cards on the table, the own hand
                // (what is held is not unseen), voids shown by earlier play and
                // who plays later. The named card is part of the question.
                if null_overtake(v, card).is_some() {
                    let class = game.follow(card);
                    found.push(Observation::SeatOrder);
                    if !(v.hand & game.cards_of(class)).is_empty() {
                        found.push(Observation::OwnHand);
                    }
                    found.extend(cards_of(class));
                    found.extend(self.void_evidence(class, [true; 3]));
                }
            }
            PracticeQuestion::NullStay {
                action: Action::Play(card),
            } => found.extend(null_defender::observations(self, card)),
            PracticeQuestion::NullStay { .. }
            | PracticeQuestion::NullOvertake { .. }
            | PracticeQuestion::Discard { .. }
            | PracticeQuestion::Balance { .. }
            | PracticeQuestion::PartnerLead { .. }
            | PracticeQuestion::Opposing { .. }
            | PracticeQuestion::TrickNews { .. }
            | PracticeQuestion::AugenTarget { .. }
            | PracticeQuestion::TrumpfStanding { .. }
            | PracticeQuestion::TrumpfRange { .. }
            | PracticeQuestion::NullExposure { .. }
            | PracticeQuestion::PublicReading { .. }
            | PracticeQuestion::FollowSuit { .. }
            | PracticeQuestion::TrickSafety { .. }
            | PracticeQuestion::Consequence { .. }
            | PracticeQuestion::Structure { .. }
            | PracticeQuestion::LowestValue { .. } => {}
        }
        let options = self.observation_options();
        let mut out: Vec<Observation> = Vec::new();
        for o in options {
            if found.contains(&o) && !out.contains(&o) {
                out.push(o);
            }
        }
        out
    }
}

impl PracticeCase {
    /// Resolve a stable ID and revision. Unknown revisions are never upgraded.
    pub fn find(id: &str, version: u16) -> Option<Self> {
        PRACTICE_CASES
            .into_iter()
            .chain(RESERVED_CASES)
            .find(|c| c.id() == id && c.version() == version)
    }

    /// Stable reference key; not learner-facing prompt copy.
    pub fn id(self) -> &'static str {
        const IDS: [&str; 12] = [
            "remaining-trumpf.intro",
            "remaining-trumpf.changed",
            "remaining-trumpf.boundary",
            "proven-void.intro",
            "proven-void.changed",
            "proven-void.boundary",
            "side-card.intro",
            "side-card.changed",
            "side-card.boundary",
            "partner-overtaking.intro",
            "partner-overtaking.changed",
            "partner-overtaking.boundary",
        ];
        if self.index == SIDE_CERTAIN {
            return "side-card.certain";
        }
        if self.index >= 21 {
            return [
                "side-card.trumpf-risk",
                "side-card.trumpf-accounted",
                "remaining-trumpf.transfer",
                "proven-void.transfer",
                "partner-overtaking.transfer",
                "hand-structure.intro",
                "hand-structure.changed",
                "hand-structure.boundary",
                "game-value.intro",
                "game-value.changed",
                "game-value.boundary",
                "side-card.transfer-risk",
                "side-card.transfer-accounted",
                "next-lead.intro",
                "next-lead.changed",
                "next-lead.boundary",
                "next-lead.transfer",
                "null-overtaking.intro",
                "null-overtaking.changed",
                "null-overtaking.boundary",
                "null-overtaking.transfer",
                "druecken.intro",
                "druecken.changed",
                "druecken.boundary",
                "druecken.transfer",
                "hand-structure.transfer",
                "game-value.transfer",
                "augen-balance.intro",
                "augen-balance.changed",
                "augen-balance.boundary",
                "augen-balance.transfer",
                "trumpf-standing.intro",
                "trumpf-standing.changed",
                "trumpf-standing.boundary",
                "trumpf-standing.transfer",
                "opposing-trumpf.intro",
                "opposing-trumpf.changed",
                "opposing-trumpf.boundary",
                "opposing-trumpf.transfer",
                "null-defender.intro",
                "null-defender.changed",
                "null-defender.boundary",
                "null-defender.transfer",
                "public-reading.intro",
                "public-reading.changed",
                "public-reading.boundary",
                "public-reading.transfer",
                "null-exposure.intro",
                "null-exposure.changed",
                "null-exposure.boundary",
                "null-exposure.transfer",
                "trick-news.intro",
                "trick-news.changed",
                "trick-news.boundary",
                "trick-news.transfer",
                "follow-suit.intro",
                "follow-suit.changed",
                "follow-suit.boundary",
                "follow-suit.transfer",
                "partner-lead.intro",
                "partner-lead.changed",
                "partner-lead.boundary",
                "partner-lead.transfer",
                "trumpf-range.intro",
                "trumpf-range.changed",
                "trumpf-range.boundary",
                "trumpf-range.transfer",
                "trick-safety.intro",
                "trick-safety.changed",
                "trick-safety.boundary",
                "trick-safety.transfer",
                "augen-target.intro",
                "augen-target.changed",
                "augen-target.boundary",
                "augen-target.transfer",
            ]
            .get(usize::from(self.index - 21))
            .copied()
            .unwrap_or("unknown");
        }
        if self.index >= 12 {
            return reserved::id(self.index);
        }
        IDS.get(usize::from(self.index))
            .copied()
            .unwrap_or("unknown")
    }

    /// Revision of the deal, prefix and question semantics.
    pub fn version(self) -> u16 {
        1
    }

    /// Deterministic completion seed for the anchored deal (not an answer source).
    pub fn seed(self) -> u64 {
        501 + u64::from(self.index) - u64::from(self.index >= 21)
    }

    /// Family, or None for an invalid catalogue index.
    pub fn family(self) -> Option<PracticeFamily> {
        use PracticeFamily::*;
        if (20..=22).contains(&self.index) {
            return Some(SideCardVulnerability);
        }
        match self.index {
            23 => return Some(RemainingTrumpf),
            24 => return Some(ProvenVoid),
            25 => return Some(PartnerOvertaking),
            26..=28 => return Some(HandStructure),
            29..=31 => return Some(GameValue),
            32 | 33 => return Some(SideCardVulnerability),
            34..=37 => return Some(NextLead),
            38..=41 => return Some(NullOvertaking),
            42..=45 => return Some(Druecken),
            46 => return Some(HandStructure),
            47 => return Some(GameValue),
            48..=51 => return Some(AugenBalance),
            52..=55 => return Some(TrumpfStanding),
            56..=59 => return Some(OpposingTrumpf),
            60..=63 => return Some(NullDefender),
            64..=67 => return Some(PublicReading),
            68..=71 => return Some(NullExposure),
            72..=75 => return Some(TrickNews),
            76..=79 => return Some(FollowSuit),
            80..=83 => return Some(PartnerLead),
            84..=87 => return Some(TrumpfRange),
            88..=91 => return Some(TrickSafety),
            92..=95 => return Some(AugenTarget),
            _ => {}
        }
        if self.index >= 12 {
            return [
                RemainingTrumpf,
                ProvenVoid,
                SideCardVulnerability,
                PartnerOvertaking,
            ]
            .get(usize::from((self.index - 12) % 4))
            .copied();
        }
        [
            RemainingTrumpf,
            ProvenVoid,
            SideCardVulnerability,
            PartnerOvertaking,
        ]
        .get(usize::from(self.index / 3))
        .copied()
    }

    /// Intended role, never proof that a learner has not seen the position.
    pub fn role(self) -> CaseRole {
        if self.index >= 48 {
            return [
                CaseRole::Introduction,
                CaseRole::Changed,
                CaseRole::Boundary,
                CaseRole::Changed,
            ][usize::from((self.index - 48) % 4)];
        }
        if self.index >= 46 {
            return CaseRole::Changed;
        }
        if self.index >= 34 {
            return [
                CaseRole::Introduction,
                CaseRole::Changed,
                CaseRole::Boundary,
                CaseRole::Changed,
            ][usize::from((self.index - 34) % 4)];
        }
        if self.index >= 32 {
            return CaseRole::Changed;
        }
        if self.index >= 26 {
            return [
                CaseRole::Introduction,
                CaseRole::Changed,
                CaseRole::Boundary,
            ][usize::from((self.index - 26) % 3)];
        }
        if self.index >= 23 {
            return CaseRole::Changed;
        }
        if self.index >= 21 {
            return CaseRole::Boundary;
        }
        if self.index >= 12 {
            return CaseRole::Changed;
        }
        [
            CaseRole::Introduction,
            CaseRole::Changed,
            CaseRole::Boundary,
        ][usize::from(self.index % 3)]
    }

    /// Reconstruct through core, then drop the privileged fixture setup.
    pub fn position(self) -> Result<PracticePosition, CatalogueError> {
        let definition = self.definition()?;
        let game = definition.replay(self.seed())?;
        let view = game.view(game.current_seat().ok_or(CatalogueError::InvalidPosition)?);
        // Pre-play positions (hand structure, game value) are the bidder's or
        // declarer's decision before card play; all others are card play.
        let phase_ok = if matches!(
            definition.question,
            PracticeQuestion::Balance { .. }
                | PracticeQuestion::Opposing { .. }
                | PracticeQuestion::TrickNews { .. }
                | PracticeQuestion::AugenTarget { .. }
                | PracticeQuestion::TrumpfStanding { .. }
                | PracticeQuestion::NullExposure { .. }
                | PracticeQuestion::PublicReading { .. }
                | PracticeQuestion::FollowSuit { .. }
                | PracticeQuestion::TrickSafety { .. }
        ) {
            view.phase == Phase::Spiel
        } else if definition.preplay.is_some() {
            !preplay::structures(&view).is_empty()
                && (!matches!(definition.question, PracticeQuestion::Discard { .. })
                    || view.phase == Phase::Druecken)
        } else {
            view.phase == Phase::Spiel
        };
        if !phase_ok || view.legal_actions.is_empty() {
            return Err(CatalogueError::InvalidPosition);
        }
        if let PracticeQuestion::Consequence { action, .. }
        | PracticeQuestion::NextLead { action }
        | PracticeQuestion::NullOvertake { action }
        | PracticeQuestion::NullStay { action }
        | PracticeQuestion::Discard { action, .. }
        | PracticeQuestion::Balance { action, .. }
        | PracticeQuestion::TrumpfStanding { action }
        | PracticeQuestion::Opposing { action, .. }
        | PracticeQuestion::PartnerLead { action }
        | PracticeQuestion::TrickSafety { action, .. } = definition.question
            && !view.legal_actions.contains(&action)
        {
            return Err(CatalogueError::InvalidPosition);
        }
        if let PracticeQuestion::TrumpfRange { whose, seat, .. } = definition.question
            && TrumpfEvidence::of(&view, whose, seat).is_none()
        {
            return Err(CatalogueError::InvalidPosition);
        }
        Ok(PracticePosition {
            view,
            question: definition.question,
        })
    }

    /// Hand-structure and game-value positions: only the acting seat's ten
    /// cards are anchored; Skat and other hands come from the seed and are
    /// never part of the view. Facts are derived by hand in
    /// `docs/practice-catalogue.md`.
    fn preplay_definition(self, mut d: Definition) -> Result<Definition, CatalogueError> {
        use Action::{Bid, Hand, Pass};
        use GameType::{Farbe, Grand, Null};
        use Rank::*;
        use Seat::*;
        use Suit::*;
        let set = |cards: &[(Suit, Rank)]| cards.iter().map(|&(s, r)| Card::new(s, r)).collect();
        let structure = |game, fact| PracticeQuestion::Structure { game, fact };
        let value = |game| PracticeQuestion::LowestValue { game };
        let (seat, actions, hand, question) = match self.index {
            // Mittelhand asks first: 6 Herz-Trumpf (2 Buben, A/10/K/7).
            26 => (
                Mittelhand,
                vec![],
                set(&[
                    (Kreuz, Bube),
                    (Herz, Bube),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Herz, Sieben),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Neun),
                    (Karo, Acht),
                ]),
                structure(Farbe(Herz), HandFact::Trumpf),
            ),
            // Vorhand answers M's 18: Kreuz and Pik Bube, no Herz Bube: mit 2.
            27 => (
                Vorhand,
                vec![Bid(18)],
                set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Karo, Sieben),
                    (Kreuz, Ass),
                    (Kreuz, Koenig),
                    (Pik, Ass),
                    (Herz, Neun),
                    (Herz, Acht),
                ]),
                structure(Farbe(Karo), HandFact::Spitzen),
            ),
            // Hinterhand, M passed: Pik/Herz/Karo Bube without Kreuz Bube: ohne 1.
            28 => (
                Hinterhand,
                vec![Pass],
                set(&[
                    (Pik, Bube),
                    (Herz, Bube),
                    (Karo, Bube),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Ass),
                    (Pik, Koenig),
                    (Herz, Ass),
                    (Karo, Ass),
                    (Karo, Neun),
                ]),
                structure(Grand, HandFact::Spitzen),
            ),
            // Hinterhand answers M's 20 after V passed: Herz Bube only, so
            // ohne 2 in Pik (a Farbspiel no other case of the family uses).
            46 => (
                Hinterhand,
                vec![Bid(20), Pass],
                set(&[
                    (Herz, Bube),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Neun),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Karo, Ass),
                    (Karo, Sieben),
                    (Herz, Acht),
                ]),
                structure(Farbe(Pik), HandFact::Spitzen),
            ),
            // Hinterhand plays Pik Hand at 30, ohne 1 (base value 11).
            47 => (
                Hinterhand,
                vec![Pass, Bid(30), Pass, Hand],
                set(&[
                    (Pik, Bube),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Pik, Sieben),
                    (Kreuz, Ass),
                    (Karo, Ass),
                    (Herz, Ass),
                    (Herz, Zehn),
                ]),
                value(Farbe(Pik)),
            ),
            // Vorhand plays Karo Hand at 18, mit 2.
            29 => (
                Vorhand,
                vec![Pass, Pass, Bid(18), Hand],
                set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Karo, Acht),
                    (Kreuz, Ass),
                    (Pik, Ass),
                    (Herz, Ass),
                    (Herz, Sieben),
                ]),
                value(Farbe(Karo)),
            ),
            // Mittelhand plays Karo Hand at 30, mit 1.
            30 => (
                Mittelhand,
                vec![Bid(30), Pass, Pass, Hand],
                set(&[
                    (Kreuz, Bube),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Karo, Neun),
                    (Karo, Sieben),
                    (Kreuz, Ass),
                    (Pik, Ass),
                    (Herz, Ass),
                    (Herz, Zehn),
                ]),
                value(Farbe(Karo)),
            ),
            // Hinterhand plays Null Hand at 36.
            _ => (
                Hinterhand,
                vec![Pass, Bid(36), Pass, Hand],
                set(&[
                    (Kreuz, Sieben),
                    (Kreuz, Neun),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Pik, Zehn),
                    (Herz, Sieben),
                    (Herz, Neun),
                    (Karo, Sieben),
                    (Karo, Acht),
                    (Karo, Dame),
                ]),
                value(Null),
            ),
        };
        d.anchors[seat.index()] = hand;
        d.preplay = Some(actions);
        d.question = question;
        Ok(d)
    }

    /// Next-lead positions: trick 1, Hinterhand plays last. Every played card
    /// follows the led class, so it is legal whatever the unanchored hands
    /// hold; the own hand is anchored. Reference answers are written by hand
    /// in `docs/practice-catalogue.md`.
    fn next_lead_definition(self, mut d: Definition) -> Definition {
        use Rank::*;
        use Seat::*;
        use Suit::*;
        let c = Card::new;
        let set =
            |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
        let (led, middle, card) = match self.index {
            // Herz, declarer M. V (partner) leads Karo A, M Karo 7: V wins.
            34 => {
                d.declarer = Mittelhand;
                d.anchors[2] = set(&[
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Dame),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Koenig),
                    (Pik, Neun),
                    (Herz, Sieben),
                    (Herz, Dame),
                    (Kreuz, Bube),
                ]);
                (c(Karo, Ass), c(Karo, Sieben), c(Karo, Neun))
            }
            // Grand, declarer V. V leads Pik 10, partner M Pik A: M wins.
            35 => {
                d.game = GameType::Grand;
                d.declarer = Vorhand;
                d.anchors[2] = set(&[
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Kreuz, Ass),
                    (Kreuz, Koenig),
                    (Herz, Ass),
                    (Herz, Neun),
                    (Karo, Zehn),
                    (Karo, Acht),
                    (Herz, Bube),
                    (Karo, Dame),
                ]);
                (c(Pik, Zehn), c(Pik, Ass), c(Pik, Acht))
            }
            // Grand, declarer M. V (partner) leads Herz 9, M Herz 7; Herz 10
            // beats both, so this card cannot give up the lead.
            36 => {
                d.game = GameType::Grand;
                d.declarer = Mittelhand;
                d.anchors[2] = set(&[
                    (Herz, Zehn),
                    (Herz, Acht),
                    (Kreuz, Ass),
                    (Kreuz, Dame),
                    (Pik, Ass),
                    (Pik, Neun),
                    (Karo, Zehn),
                    (Karo, Sieben),
                    (Karo, Bube),
                    (Kreuz, Sieben),
                ]);
                (c(Herz, Neun), c(Herz, Sieben), c(Herz, Zehn))
            }
            // Pik, declarer M, void in Karo (all ten anchored). V (partner)
            // leads Karo 10, M trumps with Pik 7: M wins.
            _ => {
                d.game = GameType::Farbe(Pik);
                d.declarer = Mittelhand;
                d.anchors[1] = set(&[
                    (Pik, Sieben),
                    (Pik, Neun),
                    (Pik, Ass),
                    (Kreuz, Bube),
                    (Herz, Bube),
                    (Kreuz, Ass),
                    (Kreuz, Neun),
                    (Herz, Ass),
                    (Herz, Sieben),
                    (Herz, Acht),
                ]);
                d.anchors[2] = set(&[
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Dame),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Kreuz, Sieben),
                    (Herz, Dame),
                    (Herz, Neun),
                    (Pik, Acht),
                    (Pik, Dame),
                ]);
                (c(Karo, Zehn), c(Pik, Sieben), c(Karo, Acht))
            }
        };
        d.anchors[0].insert(led);
        d.anchors[1].insert(middle);
        d.played = vec![led, middle];
        d.question = PracticeQuestion::NextLead {
            action: Action::Play(card),
        };
        d
    }

    /// Null declarer positions: the declarer's card wins the trick so far and
    /// the question is whether a later defender can still take it. Hands are
    /// anchored for the acting declarer; the others come from the seed and
    /// never enter the view. Reference answers are written by hand in
    /// `docs/practice-catalogue.md`.
    fn null_overtaking_definition(self, mut d: Definition) -> Definition {
        use Rank::*;
        use Seat::*;
        use Suit::*;
        let c = Card::new;
        let set =
            |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
        d.game = GameType::Null;
        let card = match self.index {
            // Declarer M plays second: V leads Karo 7, M plays Karo 9.
            38 => {
                d.declarer = Mittelhand;
                d.anchors[1] = set(&[
                    (Karo, Neun),
                    (Karo, Dame),
                    (Kreuz, Acht),
                    (Kreuz, Zehn),
                    (Pik, Sieben),
                    (Pik, Neun),
                    (Pik, Koenig),
                    (Herz, Acht),
                    (Herz, Neun),
                    (Herz, Ass),
                ]);
                d.anchors[0].insert(c(Karo, Sieben));
                d.played = vec![c(Karo, Sieben)];
                c(Karo, Neun)
            }
            // Declarer V leads first: Pik 8 with six higher Pik unseen.
            39 => {
                d.declarer = Vorhand;
                d.anchors[0] = set(&[
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Kreuz, Acht),
                    (Kreuz, Neun),
                    (Herz, Sieben),
                    (Herz, Zehn),
                    (Herz, Dame),
                    (Karo, Acht),
                    (Karo, Koenig),
                    (Karo, Ass),
                ]);
                c(Pik, Acht)
            }
            // Declarer M plays second: V leads Herz 8, M plays the low Zehn
            // holding Dame, König and Ass; only the Bube is higher.
            40 => {
                d.declarer = Mittelhand;
                d.anchors[1] = set(&[
                    (Herz, Zehn),
                    (Herz, Dame),
                    (Herz, Koenig),
                    (Herz, Ass),
                    (Kreuz, Sieben),
                    (Kreuz, Neun),
                    (Pik, Acht),
                    (Pik, Zehn),
                    (Karo, Sieben),
                    (Karo, Koenig),
                ]);
                d.anchors[0].insert(c(Herz, Acht));
                d.played = vec![c(Herz, Acht)];
                c(Herz, Zehn)
            }
            // Declarer V leads Kreuz 7 and M discards Pik 9 (void in Kreuz);
            // H wins with Kreuz 8 and leads Kreuz 9. V plays second.
            _ => {
                d.declarer = Vorhand;
                d.anchors[0] = set(&[
                    (Kreuz, Sieben),
                    (Kreuz, Zehn),
                    (Kreuz, Bube),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Herz, Sieben),
                    (Herz, Acht),
                    (Karo, Sieben),
                    (Karo, Acht),
                    (Karo, Neun),
                ]);
                d.anchors[1] = set(&[
                    (Pik, Neun),
                    (Pik, Zehn),
                    (Pik, Dame),
                    (Herz, Neun),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Karo, Zehn),
                    (Karo, Bube),
                    (Karo, Dame),
                    (Karo, Ass),
                ]);
                d.anchors[2] = set(&[(Kreuz, Acht), (Kreuz, Neun)]);
                d.played = vec![
                    c(Kreuz, Sieben),
                    c(Pik, Neun),
                    c(Kreuz, Acht),
                    c(Kreuz, Neun),
                ];
                c(Kreuz, Bube)
            }
        };
        d.question = PracticeQuestion::NullOvertake {
            action: Action::Play(card),
        };
        d
    }

    /// Drücken positions: the declarer's picked-up twelve cards (ten anchored,
    /// two as the anchored Skat) and a named legal discard; the other hands
    /// come from the seed and never enter the view. Reference answers are
    /// written by hand in `docs/practice-catalogue.md`.
    fn druecken_definition(self, mut d: Definition) -> Definition {
        use GameType::{Farbe, Grand};
        use Rank::*;
        use Seat::*;
        use Suit::*;
        use {DiscardFact::*, PracticeQuestion::Discard as Ask};
        let set = |cards: &[(Suit, Rank)]| -> CardSet {
            cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
        };
        let (seat, bidding, hand, skat, discard, game, fact) = match self.index {
            // Herz, V: Karo 10 and Pik König are worth 10 + 4 Augen.
            42 => (
                Vorhand,
                [Action::Pass, Action::Pass, Action::Bid(18)],
                set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Herz, Sieben),
                    (Herz, Acht),
                    (Kreuz, Ass),
                    (Pik, Ass),
                    (Karo, Neun),
                ]),
                set(&[(Karo, Zehn), (Pik, Koenig)]),
                set(&[(Karo, Zehn), (Pik, Koenig)]),
                Farbe(Herz),
                Augen,
            ),
            // Herz, M: both Karo cards go; Kreuz keeps Ass and Zehn, Pik Ass
            // and Neun stay; only Karo is left without a card.
            43 => (
                Mittelhand,
                [Action::Bid(18), Action::Pass, Action::Pass],
                set(&[
                    (Kreuz, Bube),
                    (Herz, Bube),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Dame),
                    (Herz, Sieben),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Ass),
                    (Pik, Neun),
                ]),
                set(&[(Karo, Acht), (Karo, Koenig)]),
                set(&[(Karo, Acht), (Karo, Koenig)]),
                Farbe(Herz),
                OpenSuits,
            ),
            // Herz, V: Kreuz 8 goes and only the Kreuz Bube (a Trumpf) is left
            // of Kreuz, so Kreuz holds no side card; the discarded Herz 7 is a
            // Trumpf and opens no side suit.
            44 => (
                Vorhand,
                [Action::Pass, Action::Pass, Action::Bid(18)],
                set(&[
                    (Kreuz, Bube),
                    (Kreuz, Acht),
                    (Pik, Bube),
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Herz, Sieben),
                    (Herz, Neun),
                    (Pik, Ass),
                    (Pik, Zehn),
                ]),
                set(&[(Karo, Ass), (Karo, Acht)]),
                set(&[(Kreuz, Acht), (Herz, Sieben)]),
                Farbe(Herz),
                OpenSuits,
            ),
            // Grand, H: Karo 10 and Dame are worth 10 + 3 Augen.
            _ => (
                Hinterhand,
                [Action::Pass, Action::Bid(18), Action::Pass],
                set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Herz, Bube),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Herz, Ass),
                    (Herz, Koenig),
                    (Karo, Ass),
                ]),
                set(&[(Karo, Zehn), (Karo, Dame)]),
                set(&[(Karo, Zehn), (Karo, Dame)]),
                Grand,
                Augen,
            ),
        };
        d.anchors[seat.index()] = hand;
        d.skat = skat;
        let mut actions = bidding.to_vec();
        actions.push(Action::TakeSkat);
        d.preplay = Some(actions);
        d.question = Ask {
            action: Action::Discard(discard),
            game,
            fact,
        };
        d
    }

    /// Augen balance positions: the last seat of a trick with the named legal
    /// card. Only the acting seat's hand is fully anchored (plus the cards the
    /// reference tricks need); the rest comes from the seed and never enters
    /// the view. Reference answers are written by hand in
    /// `docs/practice-catalogue.md`.
    fn augen_balance_definition(self, mut d: Definition) -> Definition {
        use BalanceTarget::*;
        use GameType::{Farbe, Grand};
        use Rank::*;
        use Seat::*;
        use Suit::*;
        let c = Card::new;
        let set =
            |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
        let (card, target) = match self.index {
            // Herz, Hand game of V. V leads Kreuz 10, M takes it with the Ass,
            // H (void in Kreuz) trumps with Herz 7: 10 + 11 + 0 = 21 for H.
            48 => {
                d.declarer = Vorhand;
                d.game = Farbe(Herz);
                d.anchors[0] = set(&[(Kreuz, Zehn)]);
                d.anchors[1] = set(&[(Kreuz, Ass)]);
                d.anchors[2] = set(&[
                    (Herz, Sieben),
                    (Herz, Neun),
                    (Herz, Dame),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Dame),
                    (Kreuz, Bube),
                ]);
                d.played = vec![c(Kreuz, Zehn), c(Kreuz, Ass)];
                (c(Herz, Sieben), DefendersTo31)
            }
            // Grand, declarer H with the discard Karo 10 + Dame (13 Augen).
            // V leads Pik 7, M plays Pik 9, H takes it with the Pik Ass (11).
            49 => {
                d.declarer = Hinterhand;
                d.game = Grand;
                d.anchors[0] = set(&[(Pik, Sieben)]);
                d.anchors[1] = set(&[(Pik, Neun)]);
                d.anchors[2] = set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Herz, Ass),
                    (Herz, Sieben),
                    (Karo, Ass),
                ]);
                d.skat = set(&[(Karo, Zehn), (Karo, Dame)]);
                d.preplay = Some(vec![
                    Action::Pass,
                    Action::Bid(18),
                    Action::Pass,
                    Action::TakeSkat,
                    Action::Discard(d.skat),
                    Action::Announce(Announcement::plain(Grand)),
                    Action::Play(c(Pik, Sieben)),
                    Action::Play(c(Pik, Neun)),
                ]);
                (c(Pik, Ass), DeclarerTo61)
            }
            // Herz, Hand game of V. H wins three tricks (Karo 21, Kreuz 21,
            // Pik 11 + 4 + 3 = 18) and M plays the Pik Dame last: exactly 60.
            50 => {
                d.declarer = Vorhand;
                d.game = Farbe(Herz);
                d.anchors[0] = set(&[(Karo, Sieben), (Kreuz, Sieben), (Pik, Koenig)]);
                d.anchors[1] = set(&[
                    (Karo, Zehn),
                    (Kreuz, Zehn),
                    (Pik, Dame),
                    (Herz, Sieben),
                    (Herz, Acht),
                    (Herz, Neun),
                    (Herz, Koenig),
                    (Karo, Acht),
                    (Kreuz, Acht),
                    (Pik, Neun),
                ]);
                d.anchors[2] = set(&[(Karo, Ass), (Kreuz, Ass), (Pik, Ass)]);
                d.played = vec![
                    c(Karo, Sieben),
                    c(Karo, Zehn),
                    c(Karo, Ass),
                    c(Kreuz, Ass),
                    c(Kreuz, Sieben),
                    c(Kreuz, Zehn),
                    c(Pik, Ass),
                    c(Pik, Koenig),
                ];
                (c(Pik, Dame), DefendersTo60)
            }
            // Pik, declarer H with the discard Herz 10 + Kreuz König (14).
            // V leads Kreuz Ass, M plays Kreuz 10, H (void in Kreuz) throws
            // Karo 8: the defenders take the 21 Augen.
            _ => {
                d.declarer = Hinterhand;
                d.game = Farbe(Pik);
                d.anchors[0] = set(&[(Kreuz, Ass)]);
                d.anchors[1] = set(&[(Kreuz, Zehn)]);
                d.anchors[2] = set(&[
                    (Kreuz, Bube),
                    (Karo, Bube),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Dame),
                    (Pik, Sieben),
                    (Herz, Ass),
                    (Herz, Koenig),
                    (Karo, Neun),
                    (Karo, Acht),
                ]);
                d.skat = set(&[(Herz, Zehn), (Kreuz, Koenig)]);
                d.preplay = Some(vec![
                    Action::Pass,
                    Action::Bid(18),
                    Action::Pass,
                    Action::TakeSkat,
                    Action::Discard(d.skat),
                    Action::Announce(Announcement::plain(Farbe(Pik))),
                    Action::Play(c(Kreuz, Ass)),
                    Action::Play(c(Kreuz, Zehn)),
                ]);
                (c(Karo, Acht), DeclarerTo61)
            }
        };
        d.question = PracticeQuestion::Balance {
            action: Action::Play(card),
            target,
        };
        d
    }

    /// Opposing-Trumpf positions: the declarer, a Hand game, leads the fifth
    /// trick with six cards after winning the first four. Every card the four
    /// tricks and the proven voids need is anchored; the rest comes from the
    /// seed and never enters the view. Reference answers are written by hand
    /// in `docs/practice-catalogue.md`.
    fn opposing_trumpf_definition(self, mut d: Definition) -> Definition {
        use GameType::{Farbe, Grand};
        use Rank::*;
        use Seat::*;
        use Suit::*;
        use TrumpfBound::*;
        let c = Card::new;
        let set =
            |cards: &[(Suit, Rank)]| -> CardSet { cards.iter().map(|&(s, r)| c(s, r)).collect() };
        // (game, anchors V/M/H, four tricks V/M/H, lead, bound)
        type Layout = (
            GameType,
            [&'static [(Suit, Rank)]; 3],
            [[(Suit, Rank); 3]; 4],
            Card,
            TrumpfBound,
        );
        let (game, hands, tricks, lead, bound): Layout = match self.index {
            // Herz, no proof: six of the 14 unseen cards are Trumpf.
            56 => (
                Farbe(Herz),
                [
                    &[
                        (Kreuz, Ass),
                        (Pik, Ass),
                        (Karo, Ass),
                        (Kreuz, Zehn),
                        (Kreuz, Bube),
                        (Pik, Bube),
                        (Herz, Ass),
                        (Herz, Zehn),
                        (Herz, Koenig),
                        (Pik, Zehn),
                    ],
                    &[
                        (Kreuz, Sieben),
                        (Pik, Sieben),
                        (Karo, Sieben),
                        (Kreuz, Neun),
                    ],
                    &[(Kreuz, Acht), (Pik, Acht), (Karo, Acht), (Kreuz, Dame)],
                ],
                [
                    [(Kreuz, Ass), (Kreuz, Sieben), (Kreuz, Acht)],
                    [(Pik, Ass), (Pik, Sieben), (Pik, Acht)],
                    [(Karo, Ass), (Karo, Sieben), (Karo, Acht)],
                    [(Kreuz, Zehn), (Kreuz, Neun), (Kreuz, Dame)],
                ],
                c(Kreuz, Bube),
                Fewest,
            ),
            // Grand: M showed void of Bube in trick 1, so the one unseen
            // Bube sits with H or in the Skat.
            57 => (
                Grand,
                [
                    &[
                        (Kreuz, Bube),
                        (Pik, Ass),
                        (Kreuz, Ass),
                        (Herz, Ass),
                        (Pik, Bube),
                        (Herz, Zehn),
                        (Pik, Zehn),
                        (Kreuz, Zehn),
                        (Karo, Ass),
                        (Karo, Zehn),
                    ],
                    &[
                        (Karo, Sieben),
                        (Pik, Sieben),
                        (Kreuz, Sieben),
                        (Herz, Sieben),
                    ],
                    &[
                        (Karo, Bube),
                        (Pik, Acht),
                        (Kreuz, Acht),
                        (Herz, Acht),
                        (Herz, Bube),
                    ],
                ],
                [
                    [(Kreuz, Bube), (Karo, Sieben), (Karo, Bube)],
                    [(Pik, Ass), (Pik, Sieben), (Pik, Acht)],
                    [(Kreuz, Ass), (Kreuz, Sieben), (Kreuz, Acht)],
                    [(Herz, Ass), (Herz, Sieben), (Herz, Acht)],
                ],
                c(Pik, Bube),
                Most,
            ),
            // Pik: M is void of Trumpf; the two unseen Trumpf are the two
            // Buben, so only the Skat decides whether one remains.
            58 => (
                Farbe(Pik),
                [
                    &[
                        (Pik, Ass),
                        (Pik, Zehn),
                        (Karo, Ass),
                        (Herz, Ass),
                        (Kreuz, Bube),
                        (Pik, Bube),
                        (Pik, Koenig),
                        (Pik, Dame),
                        (Pik, Neun),
                        (Kreuz, Ass),
                    ],
                    &[(Karo, Sieben), (Karo, Acht), (Karo, Neun), (Herz, Sieben)],
                    &[
                        (Pik, Acht),
                        (Pik, Sieben),
                        (Karo, Dame),
                        (Herz, Acht),
                        (Herz, Bube),
                        (Karo, Bube),
                    ],
                ],
                [
                    [(Pik, Ass), (Karo, Sieben), (Pik, Acht)],
                    [(Pik, Zehn), (Karo, Acht), (Pik, Sieben)],
                    [(Karo, Ass), (Karo, Neun), (Karo, Dame)],
                    [(Herz, Ass), (Herz, Sieben), (Herz, Acht)],
                ],
                c(Pik, Neun),
                Most,
            ),
            // Karo, not used elsewhere in the family: H is void of Trumpf
            // and M, with the Skat, holds the five unseen Trumpf.
            _ => (
                Farbe(Karo),
                [
                    &[
                        (Karo, Ass),
                        (Pik, Ass),
                        (Kreuz, Ass),
                        (Herz, Ass),
                        (Kreuz, Bube),
                        (Pik, Bube),
                        (Karo, Zehn),
                        (Karo, Koenig),
                        (Herz, Zehn),
                        (Kreuz, Zehn),
                    ],
                    &[
                        (Karo, Sieben),
                        (Pik, Sieben),
                        (Kreuz, Sieben),
                        (Herz, Sieben),
                        (Herz, Bube),
                        (Karo, Bube),
                        (Karo, Dame),
                        (Karo, Neun),
                        (Karo, Acht),
                    ],
                    &[(Pik, Neun), (Pik, Acht), (Kreuz, Acht), (Herz, Acht)],
                ],
                [
                    [(Karo, Ass), (Karo, Sieben), (Pik, Neun)],
                    [(Pik, Ass), (Pik, Sieben), (Pik, Acht)],
                    [(Kreuz, Ass), (Kreuz, Sieben), (Kreuz, Acht)],
                    [(Herz, Ass), (Herz, Sieben), (Herz, Acht)],
                ],
                c(Karo, Koenig),
                Fewest,
            ),
        };
        d.declarer = Vorhand;
        d.game = game;
        d.anchors = hands.map(set);
        d.played = tricks.iter().flatten().map(|&(s, r)| c(s, r)).collect();
        d.question = PracticeQuestion::Opposing {
            action: Action::Play(lead),
            bound,
        };
        d
    }

    fn definition(self) -> Result<Definition, CatalogueError> {
        if (12..20).contains(&self.index) {
            return reserved::definition(self.index);
        }
        use Rank::*;
        use Seat::*;
        use Suit::*;
        let c = Card::new;
        let set = |cards: &[(Suit, Rank)]| cards.iter().map(|&(s, r)| c(s, r)).collect();
        let count = |q| PracticeQuestion::Count(q);
        let consequence = |s, r, kind| PracticeQuestion::Consequence {
            action: Action::Play(c(s, r)),
            kind,
        };
        let mut d = Definition {
            anchors: [CardSet::EMPTY; 3],
            declarer: Vorhand,
            game: GameType::Farbe(Herz),
            played: Vec::new(),
            preplay: None,
            skat: CardSet::EMPTY,
            question: count(QuestionKind::TrumpfOutside),
        };
        match self.index {
            0 => {
                d.game = GameType::Farbe(Karo);
                d.anchors[0] = set(&[
                    (Karo, Sieben),
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Zehn),
                    (Karo, Ass),
                    (Kreuz, Bube),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Pik, Neun),
                    (Pik, Zehn),
                ]);
            }
            1 => {
                d.game = GameType::Grand;
                d.anchors[0] = set(&[(Herz, Bube)]);
                d.anchors[1] = set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Kreuz, Sieben),
                    (Kreuz, Acht),
                    (Kreuz, Neun),
                    (Kreuz, Zehn),
                    (Kreuz, Ass),
                    (Kreuz, Koenig),
                    (Kreuz, Dame),
                    (Pik, Sieben),
                ]);
                d.played = vec![c(Herz, Bube)];
            }
            2 => {
                d.game = GameType::Grand;
                d.anchors[0] = set(&[(Kreuz, Sieben)]);
                d.anchors[1] = set(&[(Kreuz, Acht)]);
                d.anchors[2] = set(&[
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Herz, Bube),
                    (Karo, Bube),
                    (Herz, Sieben),
                    (Herz, Acht),
                    (Herz, Neun),
                    (Herz, Koenig),
                    (Herz, Dame),
                    (Herz, Ass),
                ]);
                d.played = vec![c(Kreuz, Sieben), c(Kreuz, Acht)];
            }
            3 => {
                d.anchors[0] = set(&[(Kreuz, Ass)]);
                d.anchors[1] = set(&[
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Pik, Neun),
                    (Pik, Acht),
                    (Pik, Sieben),
                    (Kreuz, Bube),
                    (Herz, Sieben),
                    (Herz, Acht),
                ]);
                d.played = vec![c(Kreuz, Ass), c(Kreuz, Bube)];
                d.question = count(QuestionKind::ProvenVoids {
                    class: Follow::Farbe(Kreuz),
                });
            }
            4 => {
                d.game = GameType::Grand;
                d.declarer = Hinterhand;
                d.anchors[0] = set(&[(Kreuz, Bube)]);
                d.anchors[1] = set(&[
                    (Herz, Ass),
                    (Herz, Zehn),
                    (Herz, Koenig),
                    (Herz, Dame),
                    (Herz, Neun),
                    (Herz, Acht),
                    (Herz, Sieben),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Pik, Neun),
                ]);
                d.played = vec![c(Kreuz, Bube), c(Herz, Ass)];
                d.question = count(QuestionKind::ProvenVoids {
                    class: Follow::Trumpf,
                });
            }
            5 => {
                d.game = GameType::Null;
                d.declarer = Mittelhand;
                d.anchors[0] = set(&[(Kreuz, Neun)]);
                d.anchors[1] = set(&[(Kreuz, Bube)]);
                d.played = vec![c(Kreuz, Neun), c(Kreuz, Bube)];
                d.question = count(QuestionKind::ProvenVoids {
                    class: Follow::Farbe(Kreuz),
                });
            }
            6 => {
                d.anchors[0] = set(&[
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Kreuz, Dame),
                    (Kreuz, Neun),
                    (Kreuz, Acht),
                    (Kreuz, Sieben),
                    (Herz, Ass),
                    (Kreuz, Bube),
                    (Pik, Bube),
                ]);
                d.anchors[1] = set(&[(Herz, Zehn)]);
                d.anchors[2] = set(&[(Herz, Sieben)]);
                d.question = consequence(Kreuz, Ass, MechanismKind::Abstich);
            }
            7 => {
                d.game = GameType::Grand;
                d.declarer = Hinterhand;
                d.anchors[0] = set(&[(Pik, Sieben)]);
                d.anchors[1] = set(&[
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Pik, Neun),
                    (Pik, Acht),
                    (Kreuz, Bube),
                    (Kreuz, Sieben),
                    (Kreuz, Acht),
                    (Kreuz, Neun),
                ]);
                d.anchors[2] = set(&[(Herz, Bube)]);
                d.played = vec![c(Pik, Sieben)];
                d.question = consequence(Pik, Ass, MechanismKind::Abstich);
            }
            8 => {
                d.game = GameType::Null;
                d.anchors[0] = set(&[(Kreuz, Ass)]);
                d.question = consequence(Kreuz, Ass, MechanismKind::Abstich);
            }
            9 => {
                d.anchors[0] = set(&[(Kreuz, Neun)]);
                d.anchors[1] = set(&[
                    (Kreuz, Sieben),
                    (Kreuz, Acht),
                    (Kreuz, Koenig),
                    (Kreuz, Dame),
                    (Kreuz, Zehn),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Herz, Sieben),
                    (Karo, Sieben),
                    (Karo, Acht),
                ]);
                d.anchors[2] = set(&[(Kreuz, Ass)]);
                d.played = vec![c(Kreuz, Neun)];
                d.question = consequence(Kreuz, Sieben, MechanismKind::Overtake);
            }
            10 => {
                d.game = GameType::Grand;
                d.declarer = Hinterhand;
                d.anchors[0] = set(&[
                    (Pik, Bube),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Pik, Neun),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Kreuz, Sieben),
                    (Kreuz, Acht),
                    (Kreuz, Neun),
                    (Kreuz, Zehn),
                ]);
                d.anchors[1] = set(&[(Herz, Bube), (Pik, Ass)]);
                d.anchors[2] = set(&[(Kreuz, Bube), (Pik, Zehn)]);
                d.played = vec![c(Pik, Bube), c(Herz, Bube), c(Kreuz, Bube), c(Pik, Zehn)];
                d.question = consequence(Pik, Sieben, MechanismKind::Overtake);
            }
            11 => {
                d.game = GameType::Farbe(Karo);
                d.anchors[0] = set(&[(Kreuz, Bube)]);
                d.anchors[1] = set(&[
                    (Pik, Bube),
                    (Herz, Bube),
                    (Karo, Bube),
                    (Karo, Sieben),
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Karo, Dame),
                    (Karo, Ass),
                ]);
                d.played = vec![c(Kreuz, Bube)];
                d.question = consequence(Pik, Bube, MechanismKind::Overtake);
            }
            SIDE_CERTAIN => {
                // Herz, Vorhand declarer, trick 3 lead. Two Kreuz tricks were
                // served by all; Kreuz is now fully seen and no Trumpf is.
                d.anchors[0] = set(&[
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Koenig),
                    (Pik, Ass),
                    (Pik, Zehn),
                    (Pik, Koenig),
                    (Pik, Dame),
                    (Pik, Neun),
                    (Pik, Acht),
                    (Pik, Sieben),
                ]);
                d.anchors[1] = set(&[(Kreuz, Acht), (Kreuz, Dame)]);
                d.anchors[2] = set(&[(Kreuz, Sieben), (Kreuz, Neun)]);
                d.played = vec![
                    c(Kreuz, Zehn),
                    c(Kreuz, Acht),
                    c(Kreuz, Sieben),
                    c(Kreuz, Koenig),
                    c(Kreuz, Dame),
                    c(Kreuz, Neun),
                ];
                d.question = consequence(Kreuz, Ass, MechanismKind::Abstich);
            }
            21 | 22 => {
                d.game = GameType::Grand;
                d.anchors[0] = set(&[
                    (Kreuz, Zehn),
                    (Kreuz, Ass),
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Herz, Bube),
                    (Karo, Sieben),
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Zehn),
                    if self.index == 21 {
                        (Pik, Acht)
                    } else {
                        (Karo, Bube)
                    },
                ]);
                d.anchors[1] = set(&[
                    (Pik, Sieben),
                    (Pik, Neun),
                    (Pik, Zehn),
                    (Pik, Dame),
                    (Pik, Koenig),
                    (Pik, Ass),
                    (Herz, Sieben),
                    (Herz, Acht),
                    (Herz, Neun),
                    if self.index == 21 {
                        (Karo, Bube)
                    } else {
                        (Pik, Acht)
                    },
                ]);
                d.anchors[2] = set(&[(Kreuz, Acht)]);
                d.played = vec![c(Kreuz, Zehn), c(Pik, Sieben), c(Kreuz, Acht)];
                d.question = consequence(Kreuz, Ass, MechanismKind::Abstich);
            }
            23 => {
                // Defender H in Pik: V leads Pik 10, M plays Kreuz J (Trumpf).
                d.game = GameType::Farbe(Pik);
                d.anchors[0] = set(&[(Pik, Zehn)]);
                d.anchors[1] = set(&[(Kreuz, Bube)]);
                d.anchors[2] = set(&[
                    (Herz, Bube),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Karo, Ass),
                    (Karo, Zehn),
                    (Karo, Koenig),
                    (Kreuz, Ass),
                    (Kreuz, Zehn),
                    (Kreuz, Sieben),
                    (Herz, Sieben),
                ]);
                d.played = vec![c(Pik, Zehn), c(Kreuz, Bube)];
            }
            24 => {
                // Defender H in Pik, declarer M: V leads Karo A, M (no Karo) trumps.
                d.game = GameType::Farbe(Pik);
                d.declarer = Mittelhand;
                d.anchors[0] = set(&[(Karo, Ass)]);
                d.anchors[1] = set(&[
                    (Pik, Acht),
                    (Pik, Neun),
                    (Pik, Zehn),
                    (Kreuz, Bube),
                    (Herz, Bube),
                    (Kreuz, Sieben),
                    (Kreuz, Acht),
                    (Herz, Sieben),
                    (Herz, Acht),
                    (Herz, Neun),
                ]);
                d.anchors[2] = set(&[(Karo, Sieben), (Karo, Acht)]);
                d.played = vec![c(Karo, Ass), c(Pik, Acht)];
                d.question = count(QuestionKind::ProvenVoids {
                    class: Follow::Farbe(Karo),
                });
            }
            25 => {
                // Defender M in Pik: declarer V leads Karo 10; own Karo 7 is
                // under it. H may hold Karo A or be void with a Trumpf.
                d.game = GameType::Farbe(Pik);
                d.anchors[0] = set(&[(Karo, Zehn)]);
                d.anchors[1] = set(&[
                    (Karo, Sieben),
                    (Karo, Acht),
                    (Karo, Neun),
                    (Karo, Koenig),
                    (Karo, Dame),
                    (Pik, Sieben),
                    (Pik, Acht),
                    (Pik, Neun),
                    (Pik, Koenig),
                    (Pik, Dame),
                ]);
                d.anchors[2] = set(&[(Karo, Ass)]);
                d.played = vec![c(Karo, Zehn)];
                d.question = consequence(Karo, Sieben, MechanismKind::Overtake);
            }
            32 | 33 => {
                // Pik Farbspiel, declarer V leads Karo A at trick 4. Public:
                // Karo 10 / Herz 7 (M void in Karo) / Karo 8, then two Trumpf
                // tricks that show seven of V's Trumpf and four defender
                // Trumpf. Only the Pik K decides: V's (case 33: all 11 Trumpf
                // seen) or unseen (case 32: M, H or the Skat). All hands are
                // anchored; the unseen Pik K / Kreuz K swap is the only change.
                let accounted = self.index == 33;
                d.game = GameType::Farbe(Pik);
                d.anchors[0] = set(&[
                    (Karo, Zehn),
                    (Karo, Ass),
                    (Kreuz, Ass),
                    (Kreuz, Bube),
                    (Pik, Bube),
                    (Herz, Bube),
                    (Karo, Bube),
                    (Pik, Ass),
                    (Pik, Zehn),
                    if accounted {
                        (Pik, Koenig)
                    } else {
                        (Kreuz, Koenig)
                    },
                ]);
                d.anchors[1] = set(&[
                    (Herz, Sieben),
                    (Pik, Sieben),
                    (Pik, Neun),
                    (Herz, Acht),
                    (Herz, Neun),
                    (Herz, Zehn),
                    (Kreuz, Sieben),
                    (Kreuz, Acht),
                    (Kreuz, Neun),
                    if accounted {
                        (Kreuz, Koenig)
                    } else {
                        (Pik, Koenig)
                    },
                ]);
                d.anchors[2] = set(&[
                    (Karo, Acht),
                    (Pik, Acht),
                    (Pik, Dame),
                    (Karo, Sieben),
                    (Karo, Neun),
                    (Karo, Dame),
                    (Karo, Koenig),
                    (Herz, Dame),
                    (Herz, Koenig),
                    (Herz, Ass),
                ]);
                d.played = vec![
                    c(Karo, Zehn),
                    c(Herz, Sieben),
                    c(Karo, Acht),
                    c(Kreuz, Bube),
                    c(Pik, Sieben),
                    c(Pik, Acht),
                    c(Pik, Bube),
                    c(Pik, Neun),
                    c(Pik, Dame),
                ];
                d.question = consequence(Karo, Ass, MechanismKind::Abstich);
            }
            34..=37 => return Ok(self.next_lead_definition(d)),
            38..=41 => return Ok(self.null_overtaking_definition(d)),
            42..=45 => return Ok(self.druecken_definition(d)),
            48..=51 => return Ok(self.augen_balance_definition(d)),
            52..=55 => return Ok(trumpf_standing::definition(self.index, d)),
            56..=59 => return Ok(self.opposing_trumpf_definition(d)),
            60..=63 => return Ok(null_defender::definition(self.index, d)),
            64..=67 => return Ok(public_reading::definition(self.index, d)),
            68..=71 => return Ok(null_exposure::definition(self.index, d)),
            72..=75 => return Ok(trick_news::definition(self.index, d)),
            76..=79 => return Ok(follow_suit::definition(self.index, d)),
            80..=83 => return Ok(partner_lead::definition(self.index, d)),
            84..=87 => return Ok(self.trumpf_range_definition(d)),
            88..=91 => return Ok(trick_safety::definition(self.index, d)),
            92..=95 => return Ok(augen_target::definition(self.index, d)),
            26..=31 | 46 | 47 => return self.preplay_definition(d),
            _ => return Err(CatalogueError::UnknownCase),
        }
        Ok(d)
    }
}

// Privileged authoring data never leaves this module. Completing anchors is
// deterministic fixture construction, not another replay or analysis engine.
struct Definition {
    anchors: [CardSet; 3],
    declarer: Seat,
    game: GameType,
    played: Vec<Card>,
    /// Pre-play position: exactly these actions replace the closed-Hand
    /// bidding, announcement and play prefix.
    preplay: Option<Vec<Action>>,
    /// Anchored Skat cards (Drücken positions: the declarer sees them).
    skat: CardSet,
    question: PracticeQuestion,
}

impl Definition {
    fn deal(&self, seed: u64) -> Result<Deal, CatalogueError> {
        let mut hands = self.anchors;
        let reserved = hands.into_iter().fold(self.skat, |all, hand| all | hand);
        if reserved.len() != hands.iter().map(|h| h.len()).sum::<usize>() + self.skat.len()
            || self.skat.len() > 2
            || hands.iter().any(|h| h.len() > 10)
        {
            return Err(CatalogueError::InvalidPosition);
        }
        let shuffled = Deal::from_seed(seed);
        let mut remaining = Seat::ALL
            .into_iter()
            .flat_map(|s| shuffled.hand(s))
            .chain(shuffled.skat())
            .filter(|c| !reserved.contains(*c));
        for hand in &mut hands {
            while hand.len() < 10 {
                hand.insert(remaining.next().ok_or(CatalogueError::InvalidPosition)?);
            }
        }
        Deal::new(hands, self.skat | remaining.collect::<CardSet>())
            .map_err(|_| CatalogueError::InvalidPosition)
    }

    fn actions(&self) -> Vec<Action> {
        if let Some(actions) = &self.preplay {
            return actions.clone();
        }
        let mut actions = match self.declarer {
            Seat::Vorhand => vec![Action::Pass, Action::Pass, Action::Bid(18)],
            Seat::Mittelhand => vec![Action::Bid(18), Action::Pass, Action::Pass],
            Seat::Hinterhand => vec![Action::Pass, Action::Bid(18), Action::Pass],
        };
        actions.extend([
            Action::Hand,
            Action::Announce(Announcement::plain(self.game)),
        ]);
        actions.extend(self.played.iter().copied().map(Action::Play));
        actions
    }

    fn replay(&self, seed: u64) -> Result<Game, CatalogueError> {
        self.replay_deal(self.deal(seed)?)
    }

    fn replay_deal(&self, deal: Deal) -> Result<Game, CatalogueError> {
        let mut game = Game::from_deal(deal, RuleConfig::default());
        for action in self.actions() {
            game.apply(action)
                .map_err(|_| CatalogueError::InvalidPosition)?;
        }
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_analysis::counting::Derivation;
    use skat_core::Rank::*;
    use skat_core::Seat::*;
    use skat_core::Suit::*;

    #[test]
    fn every_concept_maps_to_at_most_one_family() {
        let expected = [
            (Concept::HandStructure, Some(PracticeFamily::HandStructure)),
            (Concept::GameValue, Some(PracticeFamily::GameValue)),
            (Concept::ProvenVoid, Some(PracticeFamily::ProvenVoid)),
            (
                Concept::RemainingTrumpf,
                Some(PracticeFamily::RemainingTrumpf),
            ),
            (
                Concept::TrumpfVulnerability,
                Some(PracticeFamily::SideCardVulnerability),
            ),
            (
                Concept::PartnerOvertake,
                Some(PracticeFamily::PartnerOvertaking),
            ),
        ];
        assert_eq!(expected.len(), Concept::ALL.len());
        for (concept, family) in expected {
            assert!(Concept::ALL.contains(&concept));
            assert_eq!(PracticeFamily::for_concept(concept), family);
        }
    }

    // Independent references are specified in docs/practice-catalogue.md.
    // No expected count, certainty or candidate set is copied from analysis.
    #[test]
    fn twelve_legal_positions_match_independent_counting_references() {
        let expected = [5, 1, 0, 1, 1, 0];
        let seats = [
            Vorhand, Mittelhand, Hinterhand, Hinterhand, Hinterhand, Hinterhand,
        ];
        for (i, (&answer, &seat)) in expected.iter().zip(&seats).enumerate() {
            let p = PRACTICE_CASES[i].position().unwrap();
            assert_eq!(p.view().seat, seat);
            assert_eq!(p.view().own_skat, None, "Hand Skat stays unknown");
            let PracticeFeedback::Count(Some(derivation)) = p.feedback() else {
                panic!("count supported")
            };
            assert_eq!(derivation.expected(), answer, "{}", PRACTICE_CASES[i].id());
            if let Derivation::ProvenVoids { seats, .. } = derivation {
                // Only M has failed to follow in the two positive prefixes.
                assert_eq!(seats, [false, i != 5, false]);
            }
        }
        for case in PRACTICE_CASES {
            let p = case.position().unwrap();
            let d = case.definition().unwrap();
            let game = d.replay(case.seed()).unwrap();
            assert_eq!(game.view(p.view.seat), p.view);
            for &action in &p.view.legal_actions {
                let mut continued = game.clone();
                continued
                    .apply(action)
                    .expect("every offered action is core-legal");
            }
        }
    }

    #[test]
    fn mechanism_answers_match_independent_conditions_and_alternatives() {
        for (index, case) in PRACTICE_CASES.iter().enumerate().take(12).skip(6) {
            let p = case.position().unwrap();
            let PracticeFeedback::Consequences(found) = p.feedback() else {
                panic!("mechanism")
            };
            match index {
                6 | 7 => {
                    let expected = if index == 6 {
                        vec![Mittelhand, Hinterhand]
                    } else {
                        vec![Hinterhand]
                    };
                    assert_eq!(found.len(), expected.len());
                    for (m, seat) in found.iter().zip(expected) {
                        let Mechanism::Abstich(a) = m else {
                            panic!("Abstich")
                        };
                        assert_eq!(a.seat, seat);
                        assert_eq!(a.certainty, Certainty::Possible);
                        assert!(a.suit_unseen.is_empty(), "all side cards own or played");
                        assert!(!a.trumpf_unseen.is_empty());
                    }
                }
                9 | 10 => {
                    let [Mechanism::Overtake(o)] = found.as_slice() else {
                        panic!("one partner")
                    };
                    assert_eq!(o.partner, if index == 9 { Hinterhand } else { Mittelhand });
                    assert_eq!(o.declarer, if index == 9 { Vorhand } else { Hinterhand });
                    assert_eq!(o.certainty, Certainty::Possible);
                    assert_eq!(
                        o.higher,
                        CardSet::single(Card::new(if index == 9 { Kreuz } else { Pik }, Ass))
                    );
                    assert!(o.trumping);
                }
                8 | 11 => assert!(found.is_empty(), "Null / highest Trumpf counterexamples"),
                _ => unreachable!(),
            }
        }
        // Five equivalent legal undercards in the changed-seat Grand. They
        // preserve the conditional mechanism, not necessarily total utility.
        let p = PRACTICE_CASES[10].position().unwrap();
        assert_eq!(p.view.legal_actions.len(), 5);
        for rank in [Sieben, Acht, Neun, Dame, Koenig] {
            let action = Action::Play(Card::new(Pik, rank));
            assert!(p.view.legal_actions.contains(&action));
            let result = mechanisms(&p.view, action);
            let [Mechanism::Overtake(o)] = result.as_slice() else {
                panic!("equivalent undercard")
            };
            assert_eq!(o.higher, CardSet::single(Card::new(Pik, Ass)));
            assert!(o.trumping);
            assert_eq!(o.certainty, Certainty::Possible);
        }
        let p = PRACTICE_CASES[11].position().unwrap();
        assert_eq!(p.view.legal_actions.len(), 10);
        for &action in &p.view.legal_actions {
            assert!(
                mechanisms(&p.view, action).is_empty(),
                "no card beats Kreuz J"
            );
        }
    }

    #[test]
    fn paired_side_aces_contrast_outstanding_trumpf_after_public_void() {
        for (index, expected) in [(21, 1), (22, 0)] {
            let case = PracticeCase { index };
            let position = case.position().unwrap();
            let view = position.view();
            assert_eq!(view.seat, Vorhand);
            assert_eq!(view.own_skat, None);
            assert_eq!(PracticeCase::find(case.id(), 1), Some(case));
            assert_eq!(PracticeCase::find(case.id(), 2), None);
            assert_eq!(view.tricks.len(), 1);
            assert_eq!(view.tricks[0].leader, Vorhand);
            assert_eq!(view.tricks[0].winner, Vorhand);
            assert_eq!(
                view.tricks[0].cards,
                [
                    Card::new(Kreuz, Zehn),
                    Card::new(Pik, Sieben),
                    Card::new(Kreuz, Acht)
                ]
            );
            assert!(view.proven_voids()[Mittelhand.index()].contains(Card::new(Kreuz, Ass)));
            let count = derive(&Knowledge::from_view(view), QuestionKind::TrumpfOutside).unwrap();
            assert_eq!(count.expected(), expected);
            let PracticeFeedback::Consequences(found) = position.feedback() else {
                panic!("mechanism")
            };
            if expected == 0 {
                assert!(found.is_empty());
            } else {
                assert!(found.iter().any(|m| matches!(m, Mechanism::Abstich(a) if a.seat == Mittelhand && a.certainty == Certainty::Possible)));
                let PracticeQuestion::Consequence { action, .. } = position.question() else {
                    unreachable!()
                };
                assert!(can_complete(
                    case.definition().unwrap().replay(case.seed()).unwrap(),
                    action,
                    Mittelhand,
                    false
                ));
                let definition = case.definition().unwrap();
                let deal = definition.deal(case.seed()).unwrap();
                let negative = (deal.hand(Hinterhand) | deal.skat())
                    .iter()
                    .find_map(|card| {
                        let alternative = definition
                            .replay_deal(swapped(deal, Card::new(Karo, Bube), card))
                            .ok()?;
                        (alternative.view(Vorhand) == *view).then_some(alternative)
                    })
                    .expect("legal hidden distribution with Bube elsewhere");
                assert!(!can_complete(negative, action, Mittelhand, false));
            }
        }
    }

    // Independent reference (docs/practice-catalogue.md, side-card transfer
    // pair): Pik, V declares and leads Karo A at trick 4. V holds seven Trumpf
    // (Kreuz/Pik/Herz/Karo J, Pik A/10 and, in 33 only, Pik K); the defenders
    // showed four (Pik 7/8/9/Q): 11 seen in 33, 10 in 32. M is Karo-void.
    #[test]
    fn side_card_transfer_pair_matches_reference_in_every_compatible_distribution() {
        let action = Action::Play(Card::new(Karo, Ass));
        let mut wires = Vec::new();
        for (index, id, seen_trumpf, answer_possible) in [
            (32u8, "side-card.transfer-risk", 10, true),
            (33, "side-card.transfer-accounted", 11, false),
        ] {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::SideCardVulnerability));
            assert_eq!(case.role(), CaseRole::Changed);
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!(d.game, GameType::Farbe(Pik));
            let position = case.position().unwrap();
            let view = position.view();
            assert_eq!((view.seat, view.own_skat), (Vorhand, None));
            assert_eq!(view.tricks.len(), 3);
            assert!(view.current_trick.led().is_none(), "V leads trick 4");
            assert!(view.proven_voids()[Mittelhand.index()].contains(Card::new(Karo, Ass)));
            assert!(!view.proven_voids()[Hinterhand.index()].contains(Card::new(Karo, Ass)));
            let unseen = unseen_of(view);
            let trumps = d.game.trumps();
            assert_eq!(unseen.len(), 16);
            assert_eq!(11 - (unseen & trumps).len(), seen_trumpf);
            let karo: Vec<Card> = unseen
                .iter()
                .filter(|c| d.game.follow(*c) == Follow::Farbe(Karo))
                .collect();
            assert_eq!(karo.len(), 4, "Karo 7/9/Q/K");
            // The only difference between the pair: Pik K or Kreuz K is unseen.
            let other = PracticeCase { index: 65 - index };
            let theirs = other.definition().unwrap().anchors[0];
            let diff = (d.anchors[0] - theirs) | (theirs - d.anchors[0]);
            assert_eq!(
                diff,
                [Card::new(Pik, Koenig), Card::new(Kreuz, Koenig)]
                    .into_iter()
                    .collect::<CardSet>()
            );
            let PracticeFeedback::Consequences(found) = position.feedback() else {
                panic!("mechanism")
            };
            if answer_possible {
                let [Mechanism::Abstich(a)] = found.as_slice() else {
                    panic!("only M can trump: H cannot be Karo-void")
                };
                assert_eq!((a.seat, a.certainty), (Mittelhand, Certainty::Possible));
                assert_eq!(a.trumpf_unseen, CardSet::single(Card::new(Pik, Koenig)));
            } else {
                assert!(found.is_empty());
                let proof = absence(view, Card::new(Karo, Ass)).expect("proven");
                assert!(proof.trumpf_unseen.is_empty());
            }
            assert_eq!(
                answer_possible,
                absence(view, Card::new(Karo, Ass)).is_none()
            );
            // Enumerate every compatible hidden distribution: M holds no Karo
            // (public void), 7 + 7 + 2 of the 16 unseen cards. Each replays
            // through core to the identical view; core then decides whether M or
            // H can trump the Ass.
            let original = d.deal(case.seed()).unwrap();
            let all = d.replay(case.seed()).unwrap().omniscient_view();
            let cards: Vec<Card> = unseen.iter().collect();
            let played = |seat: Seat| original.hand(seat) - unseen;
            let (mut total, mut m_trumps, mut h_trumps) = (0u32, 0u32, 0u32);
            let others: Vec<Card> = cards
                .iter()
                .copied()
                .filter(|c| !karo.contains(c))
                .collect();
            assert_eq!(others.len(), 12);
            for mask in 0u32..1 << 12 {
                if mask.count_ones() != 7 {
                    continue;
                }
                let m: CardSet = (0..12)
                    .filter(|i| mask >> i & 1 == 1)
                    .map(|i| others[i])
                    .collect();
                let rest: Vec<Card> = cards.iter().copied().filter(|c| !m.contains(*c)).collect();
                for skat_mask in 0u32..1 << 9 {
                    if skat_mask.count_ones() != 2 {
                        continue;
                    }
                    let pick = |wanted: bool| -> CardSet {
                        (0..9)
                            .filter(|i| (skat_mask >> i & 1 == 1) == wanted)
                            .map(|i| rest[i])
                            .collect()
                    };
                    let mut hands = all.original_hands;
                    hands[Mittelhand.index()] = m | played(Mittelhand);
                    hands[Hinterhand.index()] = pick(false) | played(Hinterhand);
                    let witness = d
                        .replay_deal(Deal::new(hands, pick(true)).unwrap())
                        .unwrap();
                    assert_eq!(witness.view(Vorhand), *view);
                    total += 1;
                    m_trumps += u32::from(can_complete(witness.clone(), action, Mittelhand, false));
                    h_trumps += u32::from(can_complete(witness, action, Hinterhand, false));
                }
            }
            assert_eq!(total, 792 * 36);
            if answer_possible {
                assert!(m_trumps > 0 && m_trumps < total, "possible, not certain");
                assert_eq!(h_trumps, 0, "H keeps a Karo in every distribution");
            } else {
                assert_eq!((m_trumps, h_trumps), (0, 0), "absent in every distribution");
            }
            wires.push(serde_json::to_value(&position).unwrap());
        }
        assert_ne!(wires[0], wires[1]);
    }

    // Independent reference (docs/practice-catalogue.md, next-lead family):
    // Hinterhand plays last in trick 1, V leading. Winner and the declarer's
    // position are worked out by hand from the three cards and seat order.
    #[test]
    fn next_lead_cases_match_reference_in_alternate_hidden_deals() {
        // (index, id, game, declarer, card, leader next, declarer position)
        let reference = [
            (
                34u8,
                "next-lead.intro",
                GameType::Farbe(Herz),
                Mittelhand,
                Card::new(Karo, Neun),
                Vorhand,
                2u8,
            ),
            (
                35,
                "next-lead.changed",
                GameType::Grand,
                Vorhand,
                Card::new(Pik, Acht),
                Mittelhand,
                3,
            ),
            (
                36,
                "next-lead.boundary",
                GameType::Grand,
                Mittelhand,
                Card::new(Herz, Zehn),
                Hinterhand,
                3,
            ),
            (
                37,
                "next-lead.transfer",
                GameType::Farbe(Pik),
                Mittelhand,
                Card::new(Karo, Acht),
                Mittelhand,
                1,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, game, declarer, card, leader, position) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::NextLead));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!((d.game, d.declarer), (game, declarer));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::NextLead { action });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!(view.seat, Hinterhand);
            assert_eq!(view.declarer, Some(declarer));
            assert!(view.tricks.is_empty());
            assert_eq!(view.current_trick.leader, Some(Vorhand));
            assert_eq!(view.current_trick.len(), 2);
            assert!(view.legal_actions.contains(&action));
            let expected = NextLead {
                leader,
                declarer_position: position,
            };
            assert_eq!(p.feedback(), PracticeFeedback::NextLead(Some(expected)));
            // Every deal that completes the anchors replays to the identical
            // view; core itself then decides who leads next.
            let mut checked = 0;
            for seed in 0..300 {
                let Ok(game_state) = d.deal(seed).and_then(|deal| d.replay_deal(deal)) else {
                    continue;
                };
                assert_eq!(game_state.view(Hinterhand), *view);
                let mut played = game_state.clone();
                played.apply(action).unwrap();
                assert_eq!(played.current_seat(), Some(leader));
                assert_eq!(
                    played.view(leader).tricks[0].winner,
                    leader,
                    "{id}: core's trick winner"
                );
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            // The card named is one of several legal cards.
            assert!(view.legal_actions.len() > 1);
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // The boundary card wins whatever it is played against; its lower
        // legal sibling gives the lead up in the same position.
        let p = PracticeCase { index: 36 }.position().unwrap();
        let lead = |card| next_lead(p.view(), Action::Play(card));
        assert_eq!(lead(Card::new(Herz, Zehn)).unwrap().leader, Hinterhand);
        assert_eq!(lead(Card::new(Herz, Acht)).unwrap().leader, Vorhand);
        // A card that is not legal, or not a play, has no deduction.
        assert_eq!(lead(Card::new(Kreuz, Ass)), None);
        assert_eq!(next_lead(p.view(), Action::Pass), None);
    }

    // Independent reference (docs/practice-catalogue.md, Null overtaking
    // family): the declarer's card wins the trick so far; can a later
    // defender take it? The answers are written by hand and checked against
    // an enumeration of every compatible placement of the led suit's unseen
    // cards (the other unseen cards fill the remaining places freely).
    #[test]
    fn null_overtaking_cases_match_reference_and_enumeration() {
        use Overtaking::{Certain as All, Never as None_, Possible as Some_};
        // (index, id, declarer, card, hand-written answer, later seats,
        // seats publicly void in the led suit)
        let reference = [
            (
                38u8,
                "null-overtaking.intro",
                Mittelhand,
                Card::new(Karo, Neun),
                Some_,
                vec![Hinterhand],
                vec![],
            ),
            (
                39,
                "null-overtaking.changed",
                Vorhand,
                Card::new(Pik, Acht),
                All,
                vec![Mittelhand, Hinterhand],
                vec![],
            ),
            (
                40,
                "null-overtaking.boundary",
                Mittelhand,
                Card::new(Herz, Zehn),
                Some_,
                vec![Hinterhand],
                vec![],
            ),
            (
                41,
                "null-overtaking.transfer",
                Vorhand,
                Card::new(Kreuz, Bube),
                None_,
                vec![Mittelhand],
                vec![Mittelhand],
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, declarer, card, answer, later, void) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::NullOvertaking));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            assert_eq!((d.game, d.declarer), (GameType::Null, declarer));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::NullOvertake { action });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!(view.seat, declarer);
            assert_eq!(view.own_skat, None, "Hand game: Skat stays unknown");
            assert!(view.legal_actions.contains(&action) && view.legal_actions.len() > 1);
            let PracticeFeedback::NullOvertake(Some(found)) = p.feedback() else {
                panic!("{id}: supported")
            };
            assert_eq!((found.outcome, &found.later), (answer, &later), "{id}");

            // Enumeration over the led suit's unseen cards.
            let led = card.suit();
            let seen: CardSet = view
                .tricks
                .iter()
                .flat_map(|t| t.cards)
                .chain(view.current_trick.cards.iter().flatten().copied())
                .chain(view.hand.iter())
                .collect();
            let unseen: Vec<Card> = GameType::Null
                .cards_of(GameType::Null.follow(card))
                .iter()
                .filter(|c| !seen.contains(*c) && c.suit() == led)
                .collect();
            let higher = |c: &Card| GameType::Null.beats(*c, card, card);
            let others: Vec<Seat> = Seat::ALL.into_iter().filter(|&s| s != declarer).collect();
            let mut cap = [0usize; 4];
            for (i, s) in others.iter().enumerate() {
                cap[i] = usize::from(view.hand_sizes[s.index()]);
            }
            cap[2] = 2; // the unseen Skat
            let (mut some, mut every) = (false, true);
            let mut count = 0u32;
            for code in 0..3usize.pow(unseen.len() as u32) {
                let mut left = cap;
                let mut taken = false;
                let mut ok = true;
                for (i, c) in unseen.iter().enumerate() {
                    let slot = code / 3usize.pow(i as u32) % 3; // 0,1: defenders; 2: Skat
                    if slot < 2 && void.contains(&others[slot]) {
                        ok = false;
                    }
                    if left[slot] == 0 {
                        ok = false;
                    } else {
                        left[slot] -= 1;
                    }
                    taken |= slot < 2 && higher(c) && later.contains(&others[slot]);
                }
                if ok {
                    count += 1;
                    some |= taken;
                    every &= taken;
                }
            }
            assert!(count > 0);
            let enumerated = match (some, every) {
                (false, _) => None_,
                (true, false) => Some_,
                (true, true) => All,
            };
            assert_eq!(
                enumerated, answer,
                "{id}: enumeration of {count} placements"
            );

            // Alternate hidden deals with the same anchors: identical view,
            // prompt and feedback; the real hands show the same ability.
            let (mut wins, mut checked) = (0, 0);
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(game_state) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(game_state.view(declarer), *view);
                let twin = PracticePosition {
                    view: game_state.view(declarer),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                assert_eq!(twin.accepted_observations(), p.accepted_observations());
                let can = later
                    .iter()
                    .any(|&s| deal.hand(s).iter().any(|c| c.suit() == led && higher(&c)));
                wins += usize::from(can);
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            match answer {
                All => assert_eq!(wins, checked, "{id}: certain in every deal"),
                None_ => assert_eq!(wins, 0, "{id}: absent in every deal"),
                Some_ => assert!(0 < wins && wins < checked, "{id}: {wins}/{checked}"),
            }
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // Exactly the three answers occur; the boundary Zehn is beaten only
        // by the Bube of its suit; the proven void keeps the Bube safe.
        let p = PracticeCase { index: 40 }.position().unwrap();
        let PracticeFeedback::NullOvertake(Some(o)) = p.feedback() else {
            panic!()
        };
        assert_eq!(
            o.higher_unseen,
            [Card::new(Herz, Bube)].into_iter().collect()
        );
        let p = PracticeCase { index: 41 }.position().unwrap();
        let PracticeFeedback::NullOvertake(Some(o)) = p.feedback() else {
            panic!()
        };
        assert!(!o.higher_unseen.is_empty() && o.higher_possible.is_empty());
        // Not a legal card, or not a play, has no deduction.
        let ask = |action| PracticePosition {
            view: p.view.clone(),
            question: PracticeQuestion::NullOvertake { action },
        };
        assert_eq!(
            ask(Action::Play(Card::new(Karo, Neun))).feedback(),
            PracticeFeedback::NullOvertake(None)
        );
        assert_eq!(
            ask(Action::Pass).feedback(),
            PracticeFeedback::NullOvertake(None)
        );
    }

    // Independent reference (docs/practice-catalogue.md, Drücken family): the
    // declarer's twelve cards and a named legal discard. The answers are
    // written by hand and checked against the real hidden deals that complete
    // the same anchors: after the discard is applied through core, the Skat's
    // Augen and the side suits without a card are counted from the real hands.
    #[test]
    fn druecken_cases_match_reference_and_real_discards() {
        use DiscardFact::{Augen, OpenSuits};
        // (index, id, declarer, discard, game, fact, hand-written answer)
        let reference = [
            (
                42u8,
                "druecken.intro",
                Vorhand,
                [Card::new(Karo, Zehn), Card::new(Pik, Koenig)],
                GameType::Farbe(Herz),
                Augen,
                14u8,
            ),
            (
                43,
                "druecken.changed",
                Mittelhand,
                [Card::new(Karo, Acht), Card::new(Karo, Koenig)],
                GameType::Farbe(Herz),
                OpenSuits,
                1,
            ),
            (
                44,
                "druecken.boundary",
                Vorhand,
                [Card::new(Kreuz, Acht), Card::new(Herz, Sieben)],
                GameType::Farbe(Herz),
                OpenSuits,
                1,
            ),
            (
                45,
                "druecken.transfer",
                Hinterhand,
                [Card::new(Karo, Zehn), Card::new(Karo, Dame)],
                GameType::Grand,
                Augen,
                13,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, declarer, cards, game, fact, answer) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::Druecken));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let discard = cards.into_iter().collect::<CardSet>();
            let action = Action::Discard(discard);
            assert_eq!(d.question, PracticeQuestion::Discard { action, game, fact });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (declarer, Phase::Druecken));
            assert_eq!(view.hand.len(), 12);
            assert!(view.legal_actions.contains(&action) && view.legal_actions.len() == 66);
            let PracticeFeedback::Discard {
                effect: Some(found),
                ..
            } = p.feedback()
            else {
                panic!("{id}: supported")
            };
            let given = match fact {
                Augen => found.augen,
                OpenSuits => found.open_suits.len() as u8,
            };
            assert_eq!(given, answer, "{id}");
            assert_eq!(focus_answer(&p), Some(answer));
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            // Alternate hidden deals: identical view, prompt and feedback, and
            // the real discard fixes the hand-written numbers.
            let mut checked = 0;
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(mut real) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(real.view(declarer), *view);
                let twin = PracticePosition {
                    view: real.view(declarer),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                real.apply(action).unwrap();
                let after = real.view(declarer);
                assert_eq!(after.own_skat, Some(discard));
                let skat_augen: u8 = discard.iter().map(|c| c.augen()).sum();
                let side: Vec<Suit> = Suit::ALL
                    .into_iter()
                    .filter(|&s| game != GameType::Farbe(s))
                    .filter(|&s| {
                        !after
                            .hand
                            .iter()
                            .any(|c| c.suit() == s && c.rank() != Rank::Bube)
                    })
                    .collect();
                let real_answer = match fact {
                    Augen => skat_augen,
                    OpenSuits => side.len() as u8,
                };
                assert_eq!(real_answer, answer, "{id}: seed {seed}");
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // Boundary: the Kreuz Bube is Trumpf, so Kreuz is open; the Herz 7 is
        // Trumpf and opens no side suit. Named games differ for the same hand.
        let p = PracticeCase { index: 44 }.position().unwrap();
        let ask = |action, game| PracticePosition {
            view: p.view.clone(),
            question: PracticeQuestion::Discard {
                action,
                game,
                fact: OpenSuits,
            },
        };
        let both = Action::Discard(
            [Card::new(Kreuz, Acht), Card::new(Herz, Sieben)]
                .into_iter()
                .collect(),
        );
        let PracticeFeedback::Discard {
            effect: Some(grand),
            ..
        } = ask(both, GameType::Grand).feedback()
        else {
            panic!()
        };
        assert_eq!(grand.open_suits, vec![Kreuz]);
        // Not a discard of the twelve cards, or Null, has no deduction.
        for action in [Action::Pass, Action::Play(Card::new(Karo, Ass))] {
            assert_eq!(
                ask(action, GameType::Grand).feedback(),
                PracticeFeedback::Discard {
                    fact: OpenSuits,
                    effect: None
                }
            );
        }
        assert_eq!(
            ask(both, GameType::Null).feedback(),
            PracticeFeedback::Discard {
                fact: OpenSuits,
                effect: None
            }
        );
    }

    // Independent reference (docs/practice-catalogue.md, Augen balance family):
    // the answers are written by hand and checked against the real hidden
    // deals that complete the same anchors: the card is applied through core
    // and the sides' Augen are summed from the real tricks (and the real Skat).
    #[test]
    fn augen_balance_cases_match_reference_and_real_deals() {
        use BalanceTarget::*;
        // (index, id, acting seat, declarer, card, target, hand-written answer)
        let reference = [
            (
                48u8,
                "augen-balance.intro",
                Hinterhand,
                Vorhand,
                Card::new(Herz, Sieben),
                DefendersTo31,
                10u8,
            ),
            (
                49,
                "augen-balance.changed",
                Hinterhand,
                Hinterhand,
                Card::new(Pik, Ass),
                DeclarerTo61,
                37,
            ),
            (
                50,
                "augen-balance.boundary",
                Mittelhand,
                Vorhand,
                Card::new(Pik, Dame),
                DefendersTo60,
                0,
            ),
            (
                51,
                "augen-balance.transfer",
                Hinterhand,
                Hinterhand,
                Card::new(Karo, Acht),
                DeclarerTo61,
                47,
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, seat, declarer, card, target, answer) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::AugenBalance));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::Balance { action, target });
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (seat, Phase::Spiel));
            assert!(view.legal_actions.contains(&action));
            let PracticeFeedback::Balance {
                balance: Some(found),
                ..
            } = p.feedback()
            else {
                panic!("{id}: supported")
            };
            assert_eq!(target.count(&found), Some(answer), "{id}");
            assert_eq!(focus_answer(&p), Some(answer));
            assert!(p.accepted_observations().is_empty(), "{id}: no step");
            let skat = view.own_skat.map_or(0, CardSet::augen);

            let mut checked = 0;
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(mut real) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(real.view(seat), *view);
                let twin = PracticePosition {
                    view: real.view(seat),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                real.apply(action).unwrap();
                let after = real.view(seat);
                let (mut decl, mut defs) = (0u8, 0u8);
                for trick in &after.tricks {
                    if trick.winner == declarer {
                        decl += trick.augen();
                    } else {
                        defs += trick.augen();
                    }
                }
                let real_answer = match target {
                    DeclarerTo61 => 61 - (decl + skat),
                    DefendersTo60 => 60 - defs.min(60),
                    DefendersTo31 => 31 - defs.min(31),
                };
                assert_eq!(real_answer, answer, "{id}: seed {seed}");
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // A defender with an unknown Skat: the declarer's total of a Hand game
        // is only a lower bound, so that count is not offered as exact.
        let p = PracticeCase { index: 48 }.position().unwrap();
        let ask = |action, target| PracticePosition {
            view: p.view.clone(),
            question: PracticeQuestion::Balance { action, target },
        };
        let PracticeFeedback::Balance {
            balance: Some(b), ..
        } = ask(Action::Play(Card::new(Herz, Sieben)), DeclarerTo61).feedback()
        else {
            panic!()
        };
        assert!(b.declarer_lower_bound);
        assert_eq!(DeclarerTo61.count(&b), None);
        assert_eq!(
            crate::focus_expected(&PracticeFeedback::Balance {
                target: DeclarerTo61,
                balance: Some(b)
            }),
            None
        );
        // A card that is not legal, or no card, has no balance.
        for action in [Action::Pass, Action::Play(Card::new(Karo, Ass))] {
            assert_eq!(
                ask(action, DefendersTo60).feedback(),
                PracticeFeedback::Balance {
                    target: DefendersTo60,
                    balance: None
                }
            );
        }
    }

    // Independent reference (docs/practice-catalogue.md, opposing-Trumpf
    // family): the bounds are written by hand and checked against a direct
    // enumeration of every distribution of the unseen cards (hand sizes,
    // proven voids, unknown Skat) and against alternate real deals.
    #[test]
    fn opposing_trumpf_cases_match_reference_and_enumeration() {
        use GameType::{Farbe, Grand};
        use TrumpfBound::*;
        // (index, id, game, led card, asked bound, hand-written (fewest, most))
        let reference = [
            (
                56u8,
                "opposing-trumpf.intro",
                Farbe(Herz),
                Card::new(Kreuz, Bube),
                Fewest,
                (2u8, 5u8),
            ),
            (
                57,
                "opposing-trumpf.changed",
                Grand,
                Card::new(Pik, Bube),
                Most,
                (0, 0),
            ),
            (
                58,
                "opposing-trumpf.boundary",
                Farbe(Pik),
                Card::new(Pik, Neun),
                Most,
                (0, 1),
            ),
            (
                59,
                "opposing-trumpf.transfer",
                Farbe(Karo),
                Card::new(Karo, Koenig),
                Fewest,
                (2, 4),
            ),
        ];
        let mut wires = Vec::new();
        for (index, id, game, card, bound, (fewest, most)) in reference {
            let case = PracticeCase { index };
            let d = case.definition().unwrap();
            assert_eq!(case.id(), id);
            assert_eq!((case.seed(), case.version()), (500 + u64::from(index), 1));
            assert_eq!(case.family(), Some(PracticeFamily::OpposingTrumpf));
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let action = Action::Play(card);
            assert_eq!(d.question, PracticeQuestion::Opposing { action, bound });
            assert_eq!(d.game, game);
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!((view.seat, view.phase), (Vorhand, Phase::Spiel));
            assert_eq!(view.hand.len(), 6);
            assert!(view.legal_actions.contains(&action));
            assert!(view.own_skat.is_none(), "{id}: Hand game");
            let PracticeFeedback::Opposing { left: Some(t), .. } = p.feedback() else {
                panic!("{id}: supported")
            };
            assert_eq!((t.min, t.max), (fewest, most), "{id}");
            assert_eq!(t.none_left, most == 0);
            assert_eq!(focus_answer(&p), Some(bound.count(&t)));
            assert!(p.accepted_observations().is_empty(), "{id}: no step");

            // Every distribution of the unseen cards over the two followers
            // (six cards each) and the Skat (two) that respects proven voids.
            let mut unseen: Vec<Card> = CardSet::ALL.iter().collect();
            let mut seen = view.hand;
            for trick in &view.tricks {
                seen |= trick.cards.iter().copied().collect::<CardSet>();
            }
            unseen.retain(|c| !seen.contains(*c));
            assert_eq!(unseen.len(), 14);
            let trumps = game.trumps();
            let voids = view.proven_voids();
            let (a, b) = (Mittelhand.index(), Hinterhand.index());
            let allowed = |seat: usize, mask: u32| {
                (0..14).all(|i| mask >> i & 1 == 0 || !voids[seat].contains(unseen[i]))
            };
            let trumps_in = |mask: u32| {
                (0..14)
                    .filter(|i| mask >> i & 1 == 1 && trumps.contains(unseen[*i]))
                    .count() as u8
            };
            let (mut lo, mut hi, mut found) = (u8::MAX, 0, 0u32);
            for ma in (0u32..1 << 14).filter(|m| m.count_ones() == 6 && allowed(a, *m)) {
                for mb in
                    (0u32..1 << 14).filter(|m| m.count_ones() == 6 && m & ma == 0 && allowed(b, *m))
                {
                    let left = trumps_in(ma).saturating_sub(1) + trumps_in(mb).saturating_sub(1);
                    (lo, hi, found) = (lo.min(left), hi.max(left), found + 1);
                }
            }
            assert!(found > 0);
            assert_eq!((lo, hi), (fewest, most), "{id}: enumeration of {found}");

            let mut checked = 0;
            for seed in 0..300 {
                let Ok(deal) = d.deal(seed) else { continue };
                let Ok(real) = d.replay_deal(deal) else {
                    continue;
                };
                assert_eq!(real.view(Vorhand), *view);
                let twin = PracticePosition {
                    view: real.view(Vorhand),
                    question: d.question,
                };
                assert_eq!(twin.feedback(), p.feedback());
                checked += 1;
            }
            assert!(checked >= 100, "{id}: {checked}");
            wires.push(serde_json::to_value(&p).unwrap());
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(wires[i], wires[j]);
            }
        }
        // The Skat alone decides in the boundary case: Fewest 0, Most 1.
        let boundary = PracticeCase { index: 58 }.position().unwrap();
        let ask = |bound| PracticePosition {
            view: boundary.view.clone(),
            question: PracticeQuestion::Opposing {
                action: Action::Play(Card::new(Pik, Neun)),
                bound,
            },
        };
        assert_eq!(
            (focus_answer(&ask(Fewest)), focus_answer(&ask(Most))),
            (Some(0), Some(1))
        );
        // A card that is not a legal Trumpf lead, or no card, has no bounds.
        for action in [Action::Pass, Action::Play(Card::new(Kreuz, Ass))] {
            let q = PracticePosition {
                view: boundary.view.clone(),
                question: PracticeQuestion::Opposing {
                    action,
                    bound: Most,
                },
            };
            assert_eq!(
                q.feedback(),
                PracticeFeedback::Opposing {
                    bound: Most,
                    left: None
                }
            );
        }
    }

    fn focus_answer(p: &PracticePosition) -> Option<u8> {
        match p.feedback() {
            PracticeFeedback::Opposing { bound, left } => left.map(|t| bound.count(&t)),
            PracticeFeedback::Balance { target, balance } => balance.and_then(|b| target.count(&b)),
            PracticeFeedback::Discard { fact, effect } => effect.map(|e| match fact {
                DiscardFact::Augen => e.augen,
                DiscardFact::OpenSuits => e.open_suits.len() as u8,
            }),
            _ => None,
        }
    }

    #[test]
    fn replay_rejects_bad_deals_and_actions_and_void_evidence_is_historical() {
        let case = PRACTICE_CASES[3];
        let mut d = case.definition().unwrap();
        d.played.pop(); // M has not failed to follow yet.
        let before = d.replay(case.seed()).unwrap();
        assert!(
            before
                .view(Hinterhand)
                .proven_voids()
                .iter()
                .all(|v| v.is_empty())
        );
        d.played.push(Card::new(Kreuz, Bube));
        let after = d.replay(case.seed()).unwrap();
        assert!(!after.view(Hinterhand).proven_voids()[Mittelhand.index()].is_empty());
        assert!(
            before
                .view(Hinterhand)
                .proven_voids()
                .iter()
                .all(|v| v.is_empty())
        );
        d.played.push(Card::new(Kreuz, Ass)); // Already played, never legal again.
        assert!(matches!(
            d.replay(case.seed()),
            Err(CatalogueError::InvalidPosition)
        ));
        d.anchors[1] |= d.anchors[0]; // Duplicate card / overfull hand.
        assert_eq!(d.deal(case.seed()), Err(CatalogueError::InvalidPosition));
    }

    // Hand-derived in docs/practice-catalogue.md; Spitzen, base and Null
    // values come from core, the multipliers from ISkO 5.1 by hand.
    #[test]
    fn preplay_cases_match_hand_derived_references_and_core_valuation() {
        use crate::FocusAnswer as R;
        use crate::focus_expected;
        let expected = [
            (Mittelhand, R::Count(6)),
            (Vorhand, R::Count(2)),
            (Hinterhand, R::Count(1)),
            (Vorhand, R::Value(36)),
            (Mittelhand, R::Value(72)),
            (Hinterhand, R::Value(59)),
        ];
        for (case, (seat, answer)) in PRACTICE_CASES[18..].iter().zip(expected) {
            let p = case.position().unwrap();
            let view = p.view();
            assert_eq!(view.seat, seat, "{}", case.id());
            assert_eq!(view.own_skat, None);
            assert!(view.tricks.is_empty() && view.current_trick.cards.iter().all(Option::is_none));
            assert_eq!(view.hand.len(), 10);
            assert_eq!(focus_expected(&p.feedback()), Some(answer), "{}", case.id());
            match p.question() {
                PracticeQuestion::Structure { game, fact } => {
                    let own = skat_core::spitzen(game, view.hand).unwrap();
                    let counted = match fact {
                        HandFact::Trumpf => (view.hand & game.trumps()).len() as u8,
                        HandFact::Spitzen => own.count,
                    };
                    assert_eq!(R::Count(counted), answer);
                }
                PracticeQuestion::LowestValue { game } => {
                    assert!(skat_core::is_reizwert(view.bid));
                    let count =
                        skat_core::spitzen(game, view.hand).map_or(0, |s| u16::from(s.count));
                    let (hand, hand_ouvert) = match game.base_value() {
                        // Hand adds 1; Hand Ouvert Hand 1 + Schneider/Schwarz
                        // twice each + Ouvert 1 (ISkO 5.1, 5.2.6).
                        Some(base) => (base * (count + 2), base * (count + 7)),
                        None => (35, 59),
                    };
                    let reached = [hand, hand_ouvert].into_iter().find(|&v| v >= view.bid);
                    assert_eq!(reached.map(R::Value), Some(answer), "{}", case.id());
                }
                _ => panic!("pre-play question"),
            }
        }
        // The Null case is independent of the own cards; the bid is what
        // moves the answer (35 < 36 only reaches with Ouvert).
        assert_eq!(PRACTICE_CASES[23].position().unwrap().view().bid, 36);
    }

    // Hand-derived in docs/practice-catalogue.md (transfer cases): Pik, ohne 2
    // and ohne 1, the latter's Hand value checked against every possible Skat.
    #[test]
    fn preplay_transfer_cases_match_references_and_every_skat() {
        use crate::{FocusAnswer as R, focus_expected};
        let pik = GameType::Farbe(Suit::Pik);
        let structure = PracticeCase { index: 46 };
        let value = PracticeCase { index: 47 };
        for (case, id, family, answer) in [
            (
                structure,
                "hand-structure.transfer",
                PracticeFamily::HandStructure,
                R::Count(2),
            ),
            (
                value,
                "game-value.transfer",
                PracticeFamily::GameValue,
                R::Value(33),
            ),
        ] {
            assert_eq!(case.id(), id);
            assert_eq!(
                (case.seed(), case.version()),
                (500 + u64::from(case.index), 1)
            );
            assert_eq!(
                (case.family(), case.role()),
                (Some(family), CaseRole::Changed)
            );
            assert_eq!(PracticeCase::find(id, 1), Some(case));
            let p = case.position().unwrap();
            assert_eq!(p.view().hand.len(), 10);
            assert_eq!(p.view().own_skat, None);
            assert_eq!(focus_expected(&p.feedback()), Some(answer), "{id}");
            // A Farbspiel no other case of the family uses.
            for other in PRACTICE_CASES {
                if other != case && other.family() == Some(family) {
                    let asked = |c: PracticeCase| match c.position().unwrap().question() {
                        PracticeQuestion::Structure { game, .. }
                        | PracticeQuestion::LowestValue { game } => game,
                        _ => panic!("pre-play question"),
                    };
                    assert_ne!(asked(other), asked(case), "{id} vs {}", other.id());
                }
            }
        }
        assert_eq!(
            structure.position().unwrap().question(),
            PracticeQuestion::Structure {
                game: pik,
                fact: HandFact::Spitzen
            }
        );
        // ohne 2: Herz Bube held, Kreuz and Pik Bube missing.
        let own = structure.position().unwrap().view().hand;
        assert_eq!(
            skat_core::spitzen(pik, own).map(|s| (s.mit, s.count)),
            Some((false, 2))
        );
        // Game value: base 11, Hand 11 x (1 + 1 + 1) = 33 for the worst Skat
        // (Kreuz Bube stays out), 88 for Hand Ouvert 11 x (1 + 7); every Skat
        // gives at least 33, so the bid of 30 is reached by Hand for each.
        let p = value.position().unwrap();
        let view = p.view();
        assert_eq!(view.bid, 30);
        let unseen: Vec<Card> = (Suit::ALL.into_iter())
            .flat_map(|s| Rank::ALL.into_iter().map(move |r| Card::new(s, r)))
            .filter(|&c| !view.hand.contains(c))
            .collect();
        assert_eq!(unseen.len(), 22);
        let mut lowest = u16::MAX;
        let mut skats = 0;
        for (i, &a) in unseen.iter().enumerate() {
            for &b in &unseen[i + 1..] {
                let all = view.hand | CardSet::from_iter([a, b]);
                let n = skat_core::spitzen(pik, all).map_or(0, |s| u16::from(s.count));
                lowest = lowest.min(11 * (n + 2));
                skats += 1;
            }
        }
        assert_eq!((skats, lowest), (231, 33));
    }

    fn swapped(deal: Deal, a: Card, b: Card) -> Deal {
        let swap = |mut cards: CardSet| {
            if cards.contains(a) != cards.contains(b) {
                if cards.contains(a) {
                    cards.remove(a);
                    cards.insert(b);
                } else {
                    cards.remove(b);
                    cards.insert(a);
                }
            }
            cards
        };
        Deal::new(Seat::ALL.map(|s| swap(deal.hand(s))), swap(deal.skat())).unwrap()
    }

    #[test]
    fn hidden_hands_and_unknown_skat_substitutions_preserve_all_task_data() {
        for case in PRACTICE_CASES.into_iter().chain(RESERVED_CASES) {
            let d = case.definition().unwrap();
            let deal = d.deal(case.seed()).unwrap();
            let game = d.replay_deal(deal).unwrap();
            let original = case.position().unwrap();
            let all = game.omniscient_view();
            let others: Vec<_> = Seat::ALL
                .into_iter()
                .filter(|&s| s != original.view.seat)
                .collect();
            let mut hands_checked = 0;
            let mut skat_checked = 0;
            for a in all.hands[others[0].index()] {
                for b in all.hands[others[1].index()] | all.skat {
                    let Ok(other) = d.replay_deal(swapped(deal, a, b)) else {
                        continue;
                    };
                    let view = other.view(original.view.seat);
                    if view != original.view {
                        continue;
                    }
                    assert_ne!(other.omniscient_view(), all);
                    let position = PracticePosition {
                        view,
                        question: original.question,
                    };
                    assert_eq!(position, original);
                    assert_eq!(position.feedback(), original.feedback());
                    for &action in &position.view.legal_actions {
                        assert_eq!(
                            mechanisms(&position.view, action),
                            mechanisms(&original.view, action)
                        );
                    }
                    if all.skat.contains(b) {
                        skat_checked += 1;
                    } else {
                        hands_checked += 1;
                    }
                }
            }
            // Drücken and a declarer who discarded: the Skat is known, so only
            // the other hands can be substituted.
            let skat_known = matches!(original.question, PracticeQuestion::Discard { .. })
                || original.view.own_skat.is_some();
            assert!(
                hands_checked > 0 && (skat_checked > 0 || skat_known),
                "{}",
                case.id()
            );
        }
    }

    // Construct a *different* legal hidden distribution in which the target
    // cannot win, or can trump, as requested. Keep all already played cards
    // and the viewer's entire original hand unchanged.
    fn hidden_witness(case: PracticeCase, target: Seat, trumping: bool) -> Game {
        let d = case.definition().unwrap();
        let original = d.deal(case.seed()).unwrap();
        let game = d.replay_deal(original).unwrap();
        let all = game.omniscient_view();
        let viewer = game.current_seat().unwrap();
        let other = Seat::ALL
            .into_iter()
            .find(|&s| s != viewer && s != target)
            .unwrap();
        let mut pool = all.hands[target.index()] | all.hands[other.index()] | all.skat;
        let overtake = matches!(
            d.question,
            PracticeQuestion::Consequence {
                kind: MechanismKind::Overtake,
                ..
            }
        );
        let led = if let PracticeQuestion::Consequence {
            action: Action::Play(card),
            kind: MechanismKind::Abstich,
        } = d.question
        {
            card
        } else {
            game.view(viewer).current_trick.led().unwrap()
        };
        let required = if trumping {
            CardSet::single((pool & d.game.trumps()).iter().next().unwrap())
        } else {
            CardSet::EMPTY
        };
        let chosen: CardSet = required
            | (pool - required)
                .iter()
                .filter(|&c| {
                    // Exclude Trumpf for the negative witness; always exclude
                    // the led side class for either overtaking witness.
                    (trumping || !d.game.trumps().contains(c))
                        && (!overtake || d.game.follow(c) != d.game.follow(led))
                })
                .take(all.hands[target.index()].len() - required.len())
                .collect::<CardSet>();
        assert_eq!(chosen.len(), all.hands[target.index()].len());
        pool -= chosen;
        let other_hand: CardSet = pool.iter().take(all.hands[other.index()].len()).collect();
        pool -= other_hand;
        let mut hands = all.original_hands;
        hands[target.index()] = chosen | (original.hand(target) - all.hands[target.index()]);
        hands[other.index()] = other_hand | (original.hand(other) - all.hands[other.index()]);
        let witness = d.replay_deal(Deal::new(hands, pool).unwrap()).unwrap();
        assert_eq!(witness.view(viewer), game.view(viewer));
        witness
    }

    // Independent core oracle for the *one trick* claim. Enumerate legal
    // continuations in a concrete distribution, never call mechanisms or
    // shared sampling/feasibility code to determine this witness result.
    fn can_complete(mut game: Game, action: Action, target: Seat, overtake: bool) -> bool {
        let game_type = game.contract().unwrap().game;
        game.apply(action).unwrap();
        let completed = game.view(target).tricks.len();
        fn visit(
            game: &Game,
            target: Seat,
            overtake: bool,
            game_type: GameType,
            completed: usize,
        ) -> bool {
            let view = game.view(target);
            if view.tricks.len() > completed {
                return overtake && view.tricks.last().unwrap().winner == target;
            }
            for action in game.legal_actions() {
                let seat = game.current_seat().unwrap();
                let mut next = game.clone();
                next.apply(action).unwrap();
                if !overtake
                    && seat == target
                    && matches!(action, Action::Play(c) if game_type.follow(c) == Follow::Trumpf)
                {
                    return true;
                }
                if visit(&next, target, overtake, game_type, completed) {
                    return true;
                }
            }
            false
        }
        visit(&game, target, overtake, game_type, completed)
    }

    #[test]
    fn concrete_legal_witnesses_prove_possible_and_not_certain_without_engine_oracle() {
        for (index, targets) in [
            (6, vec![Mittelhand, Hinterhand]),
            (7, vec![Hinterhand]),
            (9, vec![Hinterhand]),
            (10, vec![Mittelhand]),
            (25, vec![Hinterhand]),
            (14, vec![Mittelhand, Hinterhand]),
            (15, vec![Hinterhand]),
        ] {
            let case = PracticeCase { index: index as u8 };
            let overtake = matches!(
                case.position().unwrap().question(),
                PracticeQuestion::Consequence {
                    kind: MechanismKind::Overtake,
                    ..
                }
            );
            let PracticeQuestion::Consequence { action, .. } = case.position().unwrap().question()
            else {
                unreachable!()
            };
            for target in targets {
                let actual = case.definition().unwrap().replay(case.seed()).unwrap();
                assert!(
                    can_complete(actual, action, target, overtake),
                    "positive witness {}",
                    case.id()
                );
                if overtake {
                    assert!(
                        can_complete(hidden_witness(case, target, true), action, target, true),
                        "separate core-legal trumping witness {}",
                        case.id()
                    );
                }
                assert!(
                    !can_complete(
                        hidden_witness(case, target, false),
                        action,
                        target,
                        overtake
                    ),
                    "negative witness {}",
                    case.id()
                );
            }
        }
    }

    // Independent reference (docs/practice-catalogue.md): Herz, V declares and
    // leads Kreuz A at trick 3. V holds all Kreuz not played; M and H served
    // Kreuz twice, so no Kreuz and no Trumpf is unseen/seen respectively:
    // 18 unseen = 7 Karo + the 11 Trumpf. Each defender holds 8 of them, only
    // 7 are not Trumpf, so each holds a Trumpf in every distribution.
    fn certain_case() -> (PracticeCase, Definition, Game) {
        let case = PracticeCase {
            index: SIDE_CERTAIN,
        };
        let d = case.definition().unwrap();
        let game = d.replay(case.seed()).unwrap();
        (case, d, game)
    }

    fn unseen_of(view: &PlayerView) -> CardSet {
        let mut seen = view.hand;
        for trick in &view.tricks {
            seen |= trick.cards.iter().copied().collect::<CardSet>();
        }
        seen |= view
            .current_trick
            .cards
            .iter()
            .flatten()
            .copied()
            .collect::<CardSet>();
        CardSet::ALL - seen
    }

    #[test]
    fn certain_case_matches_independent_counting_reference() {
        let (case, d, game) = certain_case();
        let p = case.position().unwrap();
        assert_eq!(
            (case.family(), case.role()),
            (
                Some(PracticeFamily::SideCardVulnerability),
                CaseRole::Changed
            )
        );
        assert_eq!(case.id(), "side-card.certain");
        assert_eq!(p.view().seat, Vorhand);
        assert!(p.view().current_trick.led().is_none(), "V leads trick 3");
        assert_eq!(p.view().tricks.len(), 2);
        let unseen = unseen_of(p.view());
        let trumps = d.game.trumps();
        assert_eq!(unseen.len(), 18);
        assert_eq!((unseen & trumps).len(), 11);
        assert_eq!((unseen - trumps).len(), 7);
        assert!(unseen.iter().all(|c| c.suit() != Kreuz || c.rank() == Bube));
        assert_eq!(game.view(Vorhand), *p.view());
        let PracticeFeedback::Consequences(found) = p.feedback() else {
            panic!("mechanism")
        };
        assert_eq!(found.len(), 2, "both later opponents");
        for (m, seat) in found.iter().zip([Mittelhand, Hinterhand]) {
            let Mechanism::Abstich(a) = m else {
                panic!("Abstich")
            };
            assert_eq!((a.seat, a.certainty), (seat, Certainty::Certain));
            assert!(a.suit_unseen.is_empty());
            assert_eq!(a.trumpf_unseen.len(), 11);
        }
    }

    // Every possible hand of the target (C(18,8)) is a core-legal hidden
    // distribution with the identical view. In each one the target holds a
    // Trumpf (pigeonhole) and core lets it trump the Kreuz Ass.
    #[test]
    fn certain_case_holds_in_every_hidden_distribution() {
        let (case, d, game) = certain_case();
        let action = Action::Play(Card::new(Kreuz, Ass));
        let all = game.omniscient_view();
        let view = game.view(Vorhand);
        let unseen: Vec<Card> = unseen_of(&view).iter().collect();
        assert_eq!(unseen.len(), 18);
        let original = d.deal(case.seed()).unwrap();
        let mut checked = 0;
        for target in [Mittelhand, Hinterhand] {
            let other = if target == Mittelhand {
                Hinterhand
            } else {
                Mittelhand
            };
            for mask in 0u32..(1 << 18) {
                if mask.count_ones() != 8 {
                    continue;
                }
                let pick = |wanted: bool| -> Vec<Card> {
                    (0..18)
                        .filter(|i| (mask >> i & 1 == 1) == wanted)
                        .map(|i| unseen[i])
                        .collect()
                };
                let chosen: CardSet = pick(true).into_iter().collect();
                let rest = pick(false);
                let other_hand: CardSet = rest[..8].iter().copied().collect();
                let skat: CardSet = rest[8..].iter().copied().collect();
                assert!(!(chosen & d.game.trumps()).is_empty(), "pigeonhole");
                let mut hands = all.original_hands;
                hands[target.index()] =
                    chosen | (original.hand(target) - all.hands[target.index()]);
                hands[other.index()] =
                    other_hand | (original.hand(other) - all.hands[other.index()]);
                let witness = d.replay_deal(Deal::new(hands, skat).unwrap()).unwrap();
                assert_eq!(witness.view(Vorhand), view);
                assert!(can_complete(witness, action, target, false));
                checked += 1;
            }
        }
        assert_eq!(checked, 2 * 43_758);
    }

    #[test]
    fn nearby_variants_are_possible_and_absent_not_certain() {
        let (case, d, _) = certain_case();
        let feedback = |d: &Definition| {
            let game = d.replay(case.seed()).unwrap();
            let view = game.view(Vorhand);
            let PracticeFeedback::Consequences(found) = (PracticePosition {
                view,
                question: d.question,
            })
            .feedback() else {
                panic!("mechanism")
            };
            found
        };
        // V holds Herz 7 instead of Pik 7: 8 non-Trumpf unseen, so a defender
        // can hold none. Core witness: M holds exactly the 8 non-Trumpf.
        let mut possible = Definition {
            anchors: d.anchors,
            declarer: d.declarer,
            game: d.game,
            played: d.played.clone(),
            preplay: None,
            skat: CardSet::EMPTY,
            question: d.question,
        };
        possible.anchors[0].remove(Card::new(Pik, Sieben));
        possible.anchors[0].insert(Card::new(Herz, Sieben));
        let found = feedback(&possible);
        assert_eq!(found.len(), 2);
        for m in &found {
            let Mechanism::Abstich(a) = m else {
                panic!("Abstich")
            };
            assert_eq!(a.certainty, Certainty::Possible);
        }
        let game = possible.replay(case.seed()).unwrap();
        let all = game.omniscient_view();
        let view = game.view(Vorhand);
        let no_trumpf = unseen_of(&view) - possible.game.trumps();
        assert_eq!(no_trumpf.len(), 8);
        let original = possible.deal(case.seed()).unwrap();
        let rest = unseen_of(&view) - no_trumpf;
        let mut hands = all.original_hands;
        hands[Mittelhand.index()] =
            no_trumpf | (original.hand(Mittelhand) - all.hands[Mittelhand.index()]);
        let hinter: CardSet = rest.iter().take(8).collect();
        hands[Hinterhand.index()] =
            hinter | (original.hand(Hinterhand) - all.hands[Hinterhand.index()]);
        let skat = rest - hinter;
        let witness = possible
            .replay_deal(Deal::new(hands, skat).unwrap())
            .unwrap();
        assert_eq!(witness.view(Vorhand), view);
        assert!(!can_complete(
            witness,
            Action::Play(Card::new(Kreuz, Ass)),
            Mittelhand,
            false
        ));
        // Leading a King is not the supported Ass/Zehn side card: absent.
        let mut absent = Definition {
            anchors: d.anchors,
            declarer: d.declarer,
            game: d.game,
            played: d.played.clone(),
            preplay: None,
            skat: CardSet::EMPTY,
            question: d.question,
        };
        absent.question = PracticeQuestion::Consequence {
            action: Action::Play(Card::new(Pik, Koenig)),
            kind: MechanismKind::Abstich,
        };
        assert!(feedback(&absent).is_empty());
    }

    // Independent references: docs/practice-catalogue.md, transfer cases.
    #[test]
    fn transfer_cases_match_independent_references_and_use_new_trump_suits() {
        let transfer = &PRACTICE_CASES[15..18];
        let seeds = [523, 524, 525];
        let ids = [
            "remaining-trumpf.transfer",
            "proven-void.transfer",
            "partner-overtaking.transfer",
        ];
        let families = [
            PracticeFamily::RemainingTrumpf,
            PracticeFamily::ProvenVoid,
            PracticeFamily::PartnerOvertaking,
        ];
        for (i, case) in transfer.iter().enumerate() {
            assert_eq!(case.id(), ids[i]);
            assert_eq!((case.seed(), case.version()), (seeds[i], 1));
            assert_eq!(case.family(), Some(families[i]));
            assert_eq!(case.role(), CaseRole::Changed);
            // A Farbspiel whose trump suit no other case of the family uses.
            let GameType::Farbe(trump) = case.definition().unwrap().game else {
                panic!("Farbspiel")
            };
            for other in PRACTICE_CASES {
                if other != *case && other.family() == case.family() {
                    assert_ne!(
                        other.definition().unwrap().game,
                        GameType::Farbe(trump),
                        "{} vs {}",
                        case.id(),
                        other.id()
                    );
                }
            }
            assert_eq!(case.position().unwrap().view().own_skat, None);
        }
        // 11 Pik-Trumpf: 3 own (Herz J, Pik 7/8), 2 played (Pik 10, Kreuz J).
        let p = transfer[0].position().unwrap();
        assert_eq!(p.view().seat, Hinterhand);
        let PracticeFeedback::Count(Some(d)) = p.feedback() else {
            panic!("count")
        };
        assert_eq!(d.expected(), 11 - 3 - 2);
        // Only M failed to follow the led Karo A (Pik 8 is Trumpf, not Karo).
        let p = transfer[1].position().unwrap();
        assert_eq!(p.view().seat, Hinterhand);
        let PracticeFeedback::Count(Some(d)) = p.feedback() else {
            panic!("count")
        };
        assert_eq!(d.expected(), 1);
        let Derivation::ProvenVoids { seats, .. } = d else {
            panic!("voids")
        };
        assert_eq!(seats, [false, true, false]);
        // Own Karo 7 under V's Karo 10: H may hold the Karo A or trump.
        let p = transfer[2].position().unwrap();
        assert_eq!(p.view().seat, Mittelhand);
        let PracticeFeedback::Consequences(found) = p.feedback() else {
            panic!("mechanism")
        };
        let [Mechanism::Overtake(o)] = found.as_slice() else {
            panic!("one partner")
        };
        assert_eq!((o.partner, o.declarer), (Hinterhand, Vorhand));
        assert_eq!(o.certainty, Certainty::Possible);
        assert_eq!(o.higher, CardSet::single(Card::new(Karo, Ass)));
        assert!(o.trumping);
    }

    #[test]
    fn identities_versions_and_seed_reconstruction_are_deterministic() {
        for case in PRACTICE_CASES
            .into_iter()
            .take(13)
            .chain(PRACTICE_CASES[15..].iter().copied())
        {
            assert_eq!(PracticeCase::find(case.id(), 1), Some(case));
            assert_eq!(PracticeCase::find(case.id(), 2), None);
            assert_eq!(case.position(), case.position());
            assert_eq!(
                case.definition().unwrap().deal(case.seed()),
                case.definition().unwrap().deal(case.seed())
            );
            assert!(case.family().is_some());
            let deal = case.definition().unwrap().deal(case.seed()).unwrap();
            let fingerprint = Seat::ALL
                .into_iter()
                .map(|s| deal.hand(s))
                .chain([deal.skat()])
                .fold(0u64, |hash, cards| {
                    cards
                        .iter()
                        .fold(hash.wrapping_mul(37).wrapping_add(33), |hash, c| {
                            hash.wrapping_mul(37).wrapping_add(u64::from(c.index()))
                        })
                });
            // Mechanical version-1 deal fingerprints, not strategic oracles.
            const DEALS_V1: [u64; 86] = [
                6603650931012932804,
                16396792070140690284,
                6120153699476858896,
                5937786575545013724,
                11167381227663647440,
                9894812411341126644,
                1689532884444888628,
                17615805915700891608,
                12734977507600124480,
                9247904279603279512,
                14760203069699986548,
                16154748840130836108,
                4482179650366931656,
                8587975216072257764,
                17763660288294635208,
                7508464864975190920,
                6545105168857630164,
                850203783715016540,
                9759007995529230336,
                75446991763438196,
                4723481773704721800,
                3218066389371570160,
                8445028597493012380,
                2088377637572104772,
                3711660488386854276,
                11379503425428640820,
                8329141979056893392,
                3901882471373919560,
                12167156562505467320,
                11929996127328579668,
                1988096197202869804,
                126169107942826800,
                5664613278234058724,
                18355640177606378432,
                16177888450332603124,
                13415260900141208488,
                7562166654683590416,
                3319815657268985116,
                3877090056901680000,
                7834729641014780276,
                14018627092375083844,
                5153535956735942112,
                3450790794482590108,
                3969986909874900764,
                870715729494458032,
                16081346452495603916,
                14024549552309445528,
                2098691705147192364,
                15960301902783609660,
                8842415848071700072,
                3147952877480848424,
                12728437818229092708,
                10020349221013517556,
                13357901441447025768,
                4172792786129236876,
                14065898351282553908,
                17848451835696192344,
                13383343920047961696,
                16825408644004061992,
                13643103400274916700,
                13755296057098241668,
                5314784178152807020,
                453372796738845648,
                15077173440878831944,
                6897266020520649228,
                8742431017377667504,
                9350223573541463412,
                2905786605337789104,
                5631345177157572372,
                14227680415652353840,
                3110365421079266432,
                10808234638820567656,
                2661084347467161328,
                12477820776604455920,
                16701747343347529612,
                17310878012854250864,
                15179217453967977384,
                6009955902362426228,
                6243279673871557520,
                5557515840314229792,
                11763842036531444288,
                3181994714161038160,
                16204615581349075308,
                3700992931803266028,
                9361169670727070792,
                16997778422178141088,
            ];
            let slot = if case.index == SIDE_CERTAIN {
                12
            } else if case.index >= 23 {
                usize::from(case.index) - 10
            } else {
                usize::from(case.index)
            };
            assert_eq!(fingerprint, DEALS_V1[slot]);
            // No answer, seed, family/role or preferred move on the position.
            let wire = serde_json::to_value(case.position().unwrap()).unwrap();
            assert_eq!(wire.as_object().unwrap().len(), 2);
        }
        assert_eq!(PracticeCase::find("absent", 1), None);
        let invalid = PracticeCase { index: 255 };
        assert_eq!(invalid.position(), Err(CatalogueError::UnknownCase));
    }
}
