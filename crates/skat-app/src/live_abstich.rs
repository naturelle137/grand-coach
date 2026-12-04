// SPDX-License-Identifier: EUPL-1.2

//! Deliberately entered hypothetical live questions, from a closed PlayerView.
//! Absence only when proven (version 2); no strategic diagnosis or hidden-deal reconstruction.
use serde::{Deserialize, Serialize};
use skat_analysis::mechanism::{
    Absence, Abstich, AugenBalance, Certainty, Mechanism, NextLead, NullOvertake, NullStayUnder,
    Overtake, Overtaking, Staying, TrumpfLeft, absence, augen_balance, mechanisms, next_lead,
    null_overtake, null_stay_under, trumpf_left,
};
use skat_analysis::partner_takes::{PartnerTakes, partner_takes};
use skat_analysis::preplay::{DiscardEffect, discard_effect};
use skat_analysis::trick_news::{TrickNews, trick_news};
use skat_analysis::trick_safety::{Safety, TrickSafety, trick_safety};

use skat_analysis::augen_target::{Settled, THRESHOLDS, augen_target};
use skat_analysis::mechanism::MechanismKind;
use skat_analysis::null_exposure::{Exposure, SuitExposure, null_low_lead_exposure};
use skat_analysis::public_reading::{Following, public_following};
use skat_analysis::standing::Standing;
use skat_analysis::trump_standing::outstanding_higher_trump;
use skat_core::{CardSet, GameType, Rank, Suit};

use crate::practice_catalogue::{
    DiscardFact, FollowEvidence, Observation, PracticeFeedback, PracticePosition, PublicEvidence,
    RangeBound, RangeSeat, TargetSide, TrumpfEvidence, follow_evidence, public_evidence,
    seats_with_news,
};
use crate::training::{ObservationCounts, ObservationResponse, ObservationView};
use crate::{
    Action, AttemptId, AttemptKind, Card, FocusAnswer, LearningError, LearningHistory,
    MechanismCounts, MechanismResponse, Phase, PlayerView, Seat, Session,
};

/// The live question asked at a decision: which seat's hypothetical response
/// is explored. Each kind has its own persisted observations and denominators.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LiveKind {
    /// Can a later opponent trump the card (history formats 6 and later).
    #[default]
    Abstich,
    /// Can the partner, playing last, overtake the declarer's lead (format 9).
    Overtake,
    /// Which seat leads next and where the declarer plays, for a defender
    /// playing last in the trick (format 11).
    NextLead,
    /// Can a defender playing later still take the trick from the Null
    /// declarer's card, at the first or second seat (format 12).
    NullOvertake,
    /// How many Augen the own side still lacks to 61 (declarer) or 60
    /// (defender) after a legal card at the last seat (format 14).
    AugenBalance,
    /// Can the Null declarer, playing after this defender, still stay under
    /// the trick (format 13).
    NullStay,
    /// Can a defender playing later still beat the declarer's card, at the
    /// first or second seat of a non-Ouvert Farbspiel or Grand (format 18).
    TrickSafety,
    /// Can a defender hold an unseen card below every own card of a suit the
    /// leading Null declarer holds (format 16). The identity card is the
    /// lowest own card of that suit.
    NullExposure,
    /// Can the partner take the trick from a lead of this leading defender
    /// (format 27).
    PartnerLead,
    /// Is a named threshold of a named side reached, open or out of reach, for
    /// the seat that is to lead a non-Ouvert Farbspiel or Grand trick after at
    /// least one completed trick (format 21). The identity names side and
    /// threshold in `target`; its card is the first legal card and means
    /// nothing.
    AugenTarget,
    /// What the public cards alone prove about a seat following a side suit,
    /// after a completed trick, before a lead in a non-Ouvert Farbspiel or
    /// Grand (format 22). The learner names suit and seat: the identity card
    /// is the Sieben of the suit, a marker that is never played, and
    /// `opponent` is the named seat.
    PublicReading,
    /// How many opposing Trumpf can remain after the leading declarer's
    /// Trumpf lead (format 24).
    TrumpfLeft,
    /// The fewest or most Trumpf the declarer or the partner can hold, for a
    /// defender about to lead a non-Ouvert Farbspiel or Grand trick (format
    /// 23). The identity names seat role and bound in `range` and the asked
    /// seat in `opponent`; its card is the first legal card and means nothing.
    TrumpfRange,
    /// Before the viewer leads a non-Ouvert Farbspiel or Grand trick, whether
    /// a named other seat can still follow a side suit of the own legal leads,
    /// from the whole permitted view (format 25). Identity as for
    /// [`LiveKind::PublicReading`]: the Sieben of the suit marks it, and
    /// `opponent` is the named seat.
    FollowSuit,
    /// How many higher Trumpf than a named own Trumpf can be in the other two
    /// hands, before a Trumpf lead of the declarer in a non-Ouvert Farbspiel
    /// or Grand (format 26).
    TrumpfStanding,
    /// About how many other seats the last completed trick gave news (a new
    /// void or a moved Trumpf range), before the viewer leads a non-Ouvert
    /// Farbspiel or Grand trick (format 28). Nothing is named: the card is
    /// the first legal card and means nothing; `opponent` is the declarer.
    TrickNews,
    /// The Spitzen and the lowest game value of a named Farbspiel or Grand,
    /// at the viewer's own Reizen decision (format 29). The identity names
    /// the game in `asked`; its card is the first own card and means nothing,
    /// `opponent` is the viewer's seat.
    HandValue,
    /// What a hypothetical two-card discard fixes for a named Farbspiel or
    /// Grand, at the viewer's own Drücken decision (format 30). The identity
    /// names the game in `asked` and the two cards in `discard`; its card is
    /// the first own card and means nothing, `opponent` is the viewer's seat.
    Discard,
}

/// The shared answer of a live Spitzen and game-value question (#676).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveHandValue {
    /// The asked Farbspiel or Grand.
    pub game: GameType,
    /// Played "with" the Kreuz Bube.
    pub mit: bool,
    /// Spitzen of the own ten cards; the unknown Skat can change them.
    pub spitzen: u8,
    /// Lowest game value without Hand, Schneider, Schwarz or Ouvert.
    pub value: u16,
}

/// Whose Trumpf and which end of the range a live question asks about (#668).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveRange {
    /// The declarer or the other defender.
    pub whose: RangeSeat,
    /// The smallest or largest count.
    pub bound: RangeBound,
}

/// The side and threshold a live Augen-target question asks about (#667).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveTarget {
    /// Whose final Augen are asked about.
    pub side: TargetSide,
    /// One of `skat_analysis::augen_target::THRESHOLDS`.
    pub threshold: u8,
}

/// The counting bound answering a live Augen-target question (#667).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAugenTarget {
    /// Whose final Augen were asked about.
    pub side: TargetSide,
    /// The threshold asked about.
    pub threshold: u8,
    /// Proven Augen of that side.
    pub proven: u8,
    /// Smallest possible final Augen.
    pub min: u8,
    /// Largest possible final Augen.
    pub max: u8,
    /// Status of the asked threshold.
    pub status: Settled,
}

/// Immutable live question identity inside a store-assigned attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LiveAbstichId {
    /// Session lineage, not a deal seed.
    pub lineage: u64,
    /// One-based game number.
    pub game: u32,
    /// Applied actions at the decision boundary.
    pub actions: usize,
    /// Learner-selected hypothetical card.
    pub card: Card,
    /// First positive opponent in stable seat order; absent for unsupported selections.
    pub opponent: Option<Seat>,
    /// Question and shared-evidence version: 1 Abstich, 2 proven absence.
    pub version: u32,
    /// Question kind; absent in files before format 9, which means Abstich.
    #[serde(default)]
    pub kind: LiveKind,
    /// Side and threshold of an Augen-target question; absent for every other
    /// kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<LiveTarget>,
    /// Seat role and bound of a Trumpf-range question; absent for every other
    /// kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<LiveRange>,
    /// Asked game of a Spitzen and game-value or a Drücken question; absent
    /// for every other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<GameType>,
    /// The two cards of a Drücken question; absent for every other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discard: Option<CardSet>,
}

/// The asked game of a question before card play and, at Drücken, the two
/// hypothetically discarded cards.
type Asked = (GameType, Option<CardSet>);

impl LiveAbstichId {
    fn asked_pair(&self) -> Option<Asked> {
        self.asked.map(|game| (game, self.discard))
    }
}

/// Shared evidence of one question: a possible/certain Abstich, or (question
/// version 2) a proven absence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Proof {
    Danger(Abstich),
    Absent(Absence),
    Overtake(Overtake),
    /// The exact next leader and the declarer's position; the seat is the
    /// declarer, never part of the answer.
    NextLead(NextLead, Seat),
    /// The Null declarer's card against the later defenders: the outcome and
    /// the first later defender (the full evidence is recomputed for display).
    NullOvertake(Overtaking, Seat),
    /// The Augen balance after the card, whether the acting seat is the
    /// declarer, and the declarer seat.
    Augen(AugenBalance, bool, Seat),
    /// The Null declarer's ability to stay under after the defender's card.
    NullStay(Staying, Seat),
    /// The declarer's card against the later defenders: the frequency of a
    /// beating play and the first later defender (the full evidence is
    /// recomputed for display).
    Safety(Safety, Seat),
    /// The partner's ability to take the defender's lead; the seat is the
    /// partner.
    PartnerLead(PartnerTakes, Seat),
    /// Whether a defender can undercut a low lead of the suit, and the
    /// declarer seat.
    NullExposure(Exposure, Seat),
    /// The status of the asked threshold and the declarer seat (the full
    /// bound is recomputed for display).
    AugenTarget(Settled, Seat),
    /// The public answer about the named seat and what the own cards sharpen.
    PublicReading(PublicEvidence),
    /// Whether the named seat can still follow, from the whole permitted view.
    FollowSuit(FollowEvidence),
    /// The asked end of the Trumpf range and the asked seat (the full range
    /// is recomputed for display).
    TrumpfRange(u8, Seat),
    /// The opposing Trumpf that can remain after the declarer's lead; the seat
    /// is the declarer, never part of the answer.
    Trumpf(TrumpfLeft, Seat),
    /// The higher Trumpf above the named own Trumpf; the seat is the
    /// declarer, never part of the answer.
    Higher(Standing, Seat),
    /// What the last completed trick newly proved; the seat is the declarer,
    /// never part of the answer.
    TrickNews(TrickNews, Seat),
    /// Spitzen and lowest value of the asked game, and the viewer's seat.
    HandValue(LiveHandValue, Seat),
    /// Augen of the two cards, side suits left without a card, and the
    /// viewer's seat (the full effect is recomputed for display).
    Discard(u8, u8, Seat),
}

/// The Augen the own side still lacks after the card (#569). For the declarer
/// the unknown Skat is not counted (`skat_not_counted`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAugen {
    /// Augen still lacking to 61 (declarer) or 60 (defender).
    pub lacking: u8,
    /// The own side is the declarer.
    pub declarer: bool,
    /// Proven Augen of the own side after the trick.
    pub own_augen: u8,
    /// Augen of the completed trick.
    pub trick_augen: u8,
    /// The declarer's total does not include the unknown Skat.
    pub skat_not_counted: bool,
}

impl LiveAugen {
    fn of(b: AugenBalance, declarer: bool) -> Self {
        Self {
            lacking: if declarer {
                b.declarer_to_61
            } else {
                b.defenders_to_60
            },
            declarer,
            own_augen: if declarer {
                b.declarer_augen
            } else {
                b.defenders_augen
            },
            trick_augen: b.trick_augen,
            skat_not_counted: declarer && b.declarer_lower_bound,
        }
    }
}

impl Proof {
    fn seat(self) -> Seat {
        match self {
            Proof::Danger(a) => a.seat,
            Proof::Absent(a) => a.seat,
            Proof::Overtake(o) => o.partner,
            Proof::NextLead(_, declarer) => declarer,
            Proof::NullOvertake(_, later) => later,
            Proof::Augen(_, _, declarer) => declarer,
            Proof::NullStay(_, declarer) => declarer,
            Proof::Safety(_, later) => later,
            Proof::PartnerLead(_, partner) => partner,
            Proof::NullExposure(_, declarer) => declarer,
            Proof::AugenTarget(_, declarer) => declarer,
            Proof::PublicReading(e) => e.seat,
            Proof::FollowSuit(e) => e.seat,
            Proof::TrumpfRange(_, asked) => asked,
            Proof::Trumpf(_, declarer) => declarer,
            Proof::Higher(_, declarer) => declarer,
            Proof::TrickNews(_, declarer) => declarer,
            Proof::HandValue(_, viewer) => viewer,
            Proof::Discard(_, _, viewer) => viewer,
        }
    }
}

/// Explicit transitions; none plays the candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiveAbstichAction {
    /// Submit a conditional answer.
    Answer(FocusAnswer),
    /// Reveal the shared deduction, permanently marking assistance.
    Help,
    /// Explicitly skip without answering.
    Skip,
    /// Return to play, retaining an unanswered presentation.
    Close,
    /// Name the observation that supported an unaided answer (#546). Only in
    /// the open observation step; Help and Skip then apply to that step.
    Observe(Observation),
}

/// The optional observation step after an unaided answer (#546). It never
/// changes the stored answer, its score or its assistance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LiveStep {
    /// Typed options of the shared catalogue derivation; empty = no step.
    options: Vec<Observation>,
    /// Observations the shared analysis names (never sent to a frontend).
    accepted: Vec<Observation>,
    /// Help was requested during the step (sticky for this response only).
    help: bool,
    pub(crate) response: Option<(ObservationResponse, bool)>,
}

impl LiveStep {
    fn pending(&self) -> bool {
        !self.options.is_empty() && self.response.is_none()
    }
}

/// The shared catalogue position of a live question: the observation options
/// and the accepted set come from `PracticePosition`, never a second copy.
pub(crate) fn live_position(o: &LiveAbstichObservation) -> PracticePosition {
    let kind = match o.id.kind {
        LiveKind::Abstich => MechanismKind::Abstich,
        LiveKind::Overtake => MechanismKind::Overtake,
        LiveKind::NextLead => {
            return PracticePosition::live_next_lead(o.provenance.clone(), o.id.card);
        }
        LiveKind::NullOvertake => {
            return PracticePosition::live_null_overtake(o.provenance.clone(), o.id.card);
        }
        LiveKind::AugenBalance => {
            return PracticePosition::live_augen_balance(o.provenance.clone(), o.id.card);
        }
        LiveKind::NullStay => {
            return PracticePosition::live_null_stay(o.provenance.clone(), o.id.card);
        }
        LiveKind::TrickSafety => {
            return PracticePosition::live_trick_safety(
                o.provenance.clone(),
                o.id.card,
                crate::practice_catalogue::SafetyAspect::Any,
            );
        }
        LiveKind::PartnerLead => {
            return PracticePosition::live_partner_lead(o.provenance.clone(), o.id.card);
        }
        LiveKind::NullExposure => {
            return PracticePosition::live_null_exposure(o.provenance.clone(), o.id.card.suit());
        }
        LiveKind::AugenTarget => {
            let t =
                o.id.target
                    .expect("validated Augen-target identity names a target");
            return PracticePosition::live_augen_target(o.provenance.clone(), t.side, t.threshold);
        }
        LiveKind::TrumpfRange => {
            let r =
                o.id.range
                    .expect("validated Trumpf-range identity names a range");
            let seat = range_seat(&o.provenance, r.whose)
                .expect("validated Trumpf-range view names the seat");
            return PracticePosition::live_trumpf_range(
                o.provenance.clone(),
                r.whose,
                seat,
                r.bound,
            );
        }
        LiveKind::PublicReading => {
            // A validated public-reading observation always names its seat.
            return PracticePosition::live_public_reading(
                o.provenance.clone(),
                o.id.card.suit(),
                o.id.opponent.unwrap_or(o.provenance.seat),
            );
        }
        LiveKind::FollowSuit => {
            // A validated follow-suit observation always names its seat.
            return PracticePosition::live_follow_suit(
                o.provenance.clone(),
                o.id.card.suit(),
                o.id.opponent.unwrap_or(o.provenance.seat),
            );
        }
        LiveKind::TrumpfStanding => {
            return PracticePosition::live_trumpf_standing(o.provenance.clone(), o.id.card);
        }
        LiveKind::TrickNews => {
            // A validated view has at most ten tricks.
            return PracticePosition::live_trick_news(
                o.provenance.clone(),
                o.provenance.tricks.len() as u8,
            );
        }
        LiveKind::TrumpfLeft => {
            return PracticePosition::live_opposing(
                o.provenance.clone(),
                o.id.card,
                crate::practice_catalogue::TrumpfBound::Fewest,
            );
        }
        LiveKind::HandValue => {
            let game =
                o.id.asked
                    .expect("validated hand-value identity names a game");
            return PracticePosition::live_spitzen(o.provenance.clone(), game);
        }
        LiveKind::Discard => {
            let (game, cards) = asked_discard(o.id.asked_pair())
                .expect("validated Drücken identity names a discard");
            return PracticePosition::live_discard(
                o.provenance.clone(),
                cards,
                game,
                DiscardFact::Augen,
            );
        }
    };
    PracticePosition::live(o.provenance.clone(), o.id.card, kind)
}

/// One bounded permitted-view observation. Expected answers are never persisted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveAbstichObservation {
    pub(crate) id: LiveAbstichId,
    pub(crate) provenance: PlayerView,
    pub(crate) given: Option<FocusAnswer>,
    pub(crate) assisted: bool,
    pub(crate) skipped: bool,
    #[serde(skip)]
    pub(crate) evidence: Option<Proof>,
    #[serde(skip)]
    pub(crate) step: LiveStep,
}

impl LiveAbstichObservation {
    /// Identity, including candidate and target.
    pub fn id(&self) -> LiveAbstichId {
        self.id
    }
    /// Explicit response category, never a judgement of the played card.
    pub fn response(&self) -> MechanismResponse {
        if self.evidence.is_none() {
            return MechanismResponse::Unsupported;
        }
        if self.skipped {
            return MechanismResponse::Skipped;
        }
        self.given.map_or(MechanismResponse::Unanswered, |given| {
            match (given, self.evidence) {
                (FocusAnswer::NextLead(g), Some(Proof::NextLead(e, _))) if g == e => {
                    MechanismResponse::Correct
                }
                (FocusAnswer::NextLead(_), Some(Proof::NextLead(..))) => {
                    MechanismResponse::Incorrect
                }
                (FocusAnswer::Count(g), Some(Proof::Augen(b, declarer, _))) => {
                    if g == LiveAugen::of(b, declarer).lacking {
                        MechanismResponse::Correct
                    } else {
                        MechanismResponse::Incorrect
                    }
                }
                (FocusAnswer::HandValue { .. }, Some(proof @ Proof::HandValue(..)))
                | (FocusAnswer::Discard { .. }, Some(proof @ Proof::Discard(..))) => {
                    if given == expected(proof) {
                        MechanismResponse::Correct
                    } else {
                        MechanismResponse::Incorrect
                    }
                }
                (FocusAnswer::Bounds { .. }, Some(Proof::Higher(s, _))) => {
                    if given == bounds_of(s) {
                        MechanismResponse::Correct
                    } else {
                        MechanismResponse::Incorrect
                    }
                }
                (FocusAnswer::Bounds { min, max }, Some(Proof::Trumpf(t, _))) => {
                    if (min, max) == (t.min, t.max) {
                        MechanismResponse::Correct
                    } else {
                        MechanismResponse::Incorrect
                    }
                }
                (FocusAnswer::Count(g), Some(Proof::TrickNews(news, _))) => {
                    if g == seats_with_news(&news) {
                        MechanismResponse::Correct
                    } else {
                        MechanismResponse::Incorrect
                    }
                }
                (FocusAnswer::Count(g), Some(Proof::TrumpfRange(n, _))) => {
                    if g == n {
                        MechanismResponse::Correct
                    } else {
                        MechanismResponse::Incorrect
                    }
                }
                _ => MechanismResponse::classify(given, self.evidence.map(expected)),
            }
        })
    }
    fn validate(&mut self) -> Result<(), LearningError> {
        let v = &self.provenance;
        if !matches!(self.id.version, 1 | 2)
            || self.id.game == 0
            || self.id.actions > crate::MAX_RECORDING_ACTIONS
            || v.tricks.len() > 10
            || v.bidding.len() > crate::MAX_RECORDING_ACTIONS
            || v.legal_actions.len()
                > match self.id.kind {
                    LiveKind::HandValue => 64,
                    // Every pair of the twelve cards.
                    LiveKind::Discard => 66,
                    _ => 12,
                }
            || v.own_skat.is_some()
                != (v.declarer == Some(v.seat) && v.contract.is_some_and(|c| !c.hand))
            || !valid_provenance(v)
            || !eligible_for(v, self.id.kind)
            || if suit_question(self.id.kind) {
                self.id.card != suit_marker(self.id.card.suit()) || self.id.opponent.is_none()
            } else if preplay_question(self.id.kind) {
                false
            } else {
                !v.legal_actions.contains(&Action::Play(self.id.card))
            }
            || self.id.target.is_some() != (self.id.kind == LiveKind::AugenTarget)
            || self.id.range.is_some() != (self.id.kind == LiveKind::TrumpfRange)
            || self.id.asked.is_some() != preplay_question(self.id.kind)
            || self.id.discard.is_some() != (self.id.kind == LiveKind::Discard)
            || (placeholder_card(self.id.kind)
                && placeholder(v, self.id.kind) != Some(self.id.card))
            || self.given.is_some_and(|g| !answer_allowed(self.id.kind, g))
            || (self.skipped && self.given.is_some())
        {
            return Err(LearningError::InvalidProvenance);
        }
        let evidence = deduction(
            v,
            self.id.card,
            self.id.kind,
            self.id.opponent,
            self.id.target,
            self.id.range,
            self.id.asked_pair(),
        )
        .filter(|e| matches!(e, Proof::Absent(_)) == (self.id.version == 2));
        let null = v.contract.is_some_and(|c| c.game == crate::GameType::Null);
        let null_kind = matches!(
            self.id.kind,
            LiveKind::NullOvertake | LiveKind::NullStay | LiveKind::NullExposure
        );
        if (null != null_kind)
            || (self.id.kind != LiveKind::Abstich
                && (self.id.version != 1 || !asks(v, self.id.kind)))
            || evidence.map(Proof::seat) != self.id.opponent
            || (evidence.is_none() && (self.given.is_some() || self.assisted || self.skipped))
        {
            return Err(LearningError::InvalidProvenance);
        }
        self.evidence = evidence;
        Ok(())
    }
}

/// The shared evidence of one question, from its stored permitted view.
fn evidence_of(o: &LiveAbstichObservation, proof: Proof) -> LiveEvidence {
    LiveEvidence {
        abstich: match proof {
            Proof::Danger(a) => Some(a),
            _ => None,
        },
        absence: match proof {
            Proof::Absent(a) => Some(a),
            _ => None,
        },
        overtake: match proof {
            Proof::Overtake(e) => Some(e),
            _ => None,
        },
        next_lead: match proof {
            Proof::NextLead(n, _) => Some(n),
            _ => None,
        },
        null_overtake: match proof {
            Proof::NullOvertake(..) => null_overtake(&o.provenance, o.id.card),
            _ => None,
        },
        augen: match proof {
            Proof::Augen(b, d, _) => Some(LiveAugen::of(b, d)),
            _ => None,
        },
        null_stay: match proof {
            Proof::NullStay(..) => null_stay_under(&o.provenance, o.id.card),
            _ => None,
        },
        trick_safety: match proof {
            Proof::Safety(..) => trick_safety(&o.provenance, o.id.card),
            _ => None,
        },
        partner_lead: match proof {
            Proof::PartnerLead(t, _) => Some(t),
            _ => None,
        },
        null_exposure: match proof {
            Proof::NullExposure(..) => suit_exposure(&o.provenance, o.id.card),
            _ => None,
        },
        discard: match proof {
            Proof::Discard(..) => discard_evidence(&o.provenance, o.id.asked_pair()),
            _ => None,
        },
        hand_value: match proof {
            Proof::HandValue(e, _) => Some(e),
            _ => None,
        },
        trumpf_standing: match proof {
            Proof::Higher(s, _) => Some(s),
            _ => None,
        },
        augen_target: match proof {
            Proof::AugenTarget(..) => target_evidence(&o.provenance, o.id.target),
            _ => None,
        },
        public_reading: match proof {
            Proof::PublicReading(e) => Some(e),
            _ => None,
        },
        follow_suit: match proof {
            Proof::FollowSuit(e) => Some(e),
            _ => None,
        },
        trumpf_left: match proof {
            Proof::Trumpf(t, _) => Some(t),
            _ => None,
        },
        trumpf_range: match proof {
            Proof::TrumpfRange(..) => range_evidence(&o.provenance, o.id.range),
            _ => None,
        },
        trick_news: match proof {
            Proof::TrickNews(n, _) => Some(n),
            _ => None,
        },
    }
}

/// The question a recorded own card decision supports, from the historical
/// permitted view `view` alone (#576): the recorded card, the live kind and
/// its shared evidence. `None` for every unsupported decision. Unaided,
/// unscored and unstored; the identity borrows the recording's game number.
pub(crate) fn replay_question(
    view: &PlayerView,
    number: u32,
    prefix: usize,
    action: Action,
) -> Option<LiveAbstichObservation> {
    let Action::Play(card) = action else {
        return None;
    };
    if !eligible(view) || !valid_provenance(view) {
        return None;
    }
    let kind = question_kind(view, None);
    let evidence = deduction(view, card, kind, None, None, None, None)?;
    Some(LiveAbstichObservation {
        id: LiveAbstichId {
            lineage: 0,
            game: number,
            actions: prefix,
            card,
            opponent: Some(evidence.seat()),
            version: if matches!(evidence, Proof::Absent(_)) {
                2
            } else {
                1
            },
            kind,
            target: None,
            range: None,
            asked: None,
            discard: None,
        },
        provenance: view.clone(),
        evidence: Some(evidence),
        given: None,
        assisted: false,
        skipped: false,
        step: LiveStep::default(),
    })
}

/// A replayed question as the frontend sees it: the same fields as the live
/// screen, withheld until an answer, help or skip (#576).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayQuestionView {
    /// Question kind.
    pub kind: LiveKind,
    /// Identity: the recorded card and the seat the question names.
    pub id: LiveAbstichId,
    /// Shared evidence, revealed after an answer or help.
    #[serde(flatten)]
    pub evidence: LiveEvidence,
    /// Descriptive settlement after an answer or skip.
    pub response: Option<MechanismResponse>,
    /// Help was used.
    pub assisted: bool,
}

impl LiveAbstichObservation {
    /// Applies a replay answer, help or skip; `false` if not applicable.
    /// Nothing is stored or scored.
    pub(crate) fn replay_respond(&mut self, action: LiveAbstichAction) -> bool {
        if self.given.is_some() || self.skipped {
            return false;
        }
        match action {
            LiveAbstichAction::Help => self.assisted = true,
            LiveAbstichAction::Skip => self.skipped = true,
            LiveAbstichAction::Answer(g) if answer_allowed(self.id.kind, g) => {
                self.given = Some(g);
            }
            _ => return false,
        }
        true
    }

    /// The screen of a replayed question.
    pub(crate) fn replay_view(&self) -> ReplayQuestionView {
        let shown = self.assisted || self.given.is_some();
        ReplayQuestionView {
            kind: self.id.kind,
            id: self.id,
            evidence: self
                .evidence
                .filter(|_| shown)
                .map(|p| evidence_of(self, p))
                .unwrap_or_default(),
            response: (self.given.is_some() || self.skipped).then(|| self.response()),
            assisted: self.assisted,
        }
    }
}

/// The answers a question kind accepts: the three conditional answers, or for
/// the next-lead question one seat and one declarer position.
fn answer_allowed(kind: LiveKind, answer: FocusAnswer) -> bool {
    match (kind, answer) {
        (LiveKind::NextLead, FocusAnswer::NextLead(a)) => (1..=3).contains(&a.declarer_position),
        (LiveKind::AugenBalance, FocusAnswer::Count(n)) => n <= 120,
        // At most ten Trumpf rank above any card.
        (LiveKind::TrumpfStanding, FocusAnswer::Bounds { min, max }) => min <= max && max <= 10,
        (LiveKind::TrumpfLeft, FocusAnswer::Bounds { min, max }) => min <= max && max <= 11,
        // At most eleven Trumpf, so at most eleven Spitzen.
        (LiveKind::HandValue, FocusAnswer::HandValue { spitzen, .. }) => {
            (1..=11).contains(&spitzen)
        }
        // Two cards hold at most 22 Augen; Grand has four side suits.
        (LiveKind::Discard, FocusAnswer::Discard { augen, open_suits }) => {
            augen <= 22 && open_suits <= 4
        }
        // A hand holds at most 11 Trumpf: four Buben and seven suit cards.
        (LiveKind::TrumpfRange, FocusAnswer::Count(n)) => n <= 11,
        // There are two other seats.
        (LiveKind::TrickNews, FocusAnswer::Count(n)) => n <= 2,
        (
            LiveKind::AugenBalance
            | LiveKind::TrickNews
            | LiveKind::TrumpfStanding
            | LiveKind::TrumpfLeft
            | LiveKind::TrumpfRange
            | LiveKind::HandValue
            | LiveKind::Discard,
            _,
        )
        | (
            _,
            FocusAnswer::Count(_)
            | FocusAnswer::Bounds { .. }
            | FocusAnswer::HandValue { .. }
            | FocusAnswer::Discard { .. },
        ) => false,
        (LiveKind::NextLead, _) | (_, FocusAnswer::NextLead(_)) => false,
        (_, g) => matches!(
            g,
            FocusAnswer::Possible | FocusAnswer::Certain | FocusAnswer::Absent
        ),
    }
}

/// The permitted view of an own Reizen decision: ten own cards, nothing of
/// the Skat and only bidding calls to choose from.
fn bidding_provenance(v: &PlayerView) -> bool {
    v.hand.len() == 10
        && v.contract.is_none()
        && v.hand_game.is_none()
        && v.own_skat.is_none()
        && v.result.is_none()
        && v.tricks.is_empty()
        && v.current_trick.is_empty()
        && v.legal_actions
            .iter()
            .all(|a| matches!(a, Action::Bid(_) | Action::Hold | Action::Pass))
}

/// The viewer's own Reizen decision, with bid, hold or pass offered (#676).
fn bidding_seat(v: &PlayerView) -> bool {
    v.phase == Phase::Reizen
        && v.current_seat == Some(v.seat)
        && v.declarer.is_none()
        && v.declarer_cards.is_none()
        && !v.legal_actions.is_empty()
}

/// The permitted view of the own Drücken decision: the twelve own cards after
/// picking up the Skat, no contract yet and only discards to choose from.
fn discard_provenance(v: &PlayerView) -> bool {
    v.hand.len() == 12
        && v.contract.is_none()
        && v.hand_game == Some(false)
        && v.own_skat.is_none()
        && v.result.is_none()
        && v.tricks.is_empty()
        && v.current_trick.is_empty()
        && v.legal_actions
            .iter()
            .all(|a| matches!(a, Action::Discard(c) if c.len() == 2 && c.is_subset(v.hand)))
}

/// The human declarer's own Drücken decision (#677).
fn discard_seat(v: &PlayerView) -> bool {
    v.phase == Phase::Druecken
        && v.current_seat == Some(v.seat)
        && v.declarer == Some(v.seat)
        && v.declarer_cards.is_none()
        && !v.legal_actions.is_empty()
}

/// Whether the decision can carry a question of `kind`: the Reizen question
/// at a bidding decision, the Drücken question at the own discard, every other
/// kind in card play.
fn eligible_for(v: &PlayerView, kind: LiveKind) -> bool {
    match kind {
        LiveKind::HandValue => bidding_seat(v),
        LiveKind::Discard => discard_seat(v),
        _ => eligible(v),
    }
}

/// Kinds asked before card play: their identity names a game in `asked`.
fn preplay_question(kind: LiveKind) -> bool {
    matches!(kind, LiveKind::HandValue | LiveKind::Discard)
}

/// The named game and cards of a Drücken question.
fn asked_discard(asked: Option<Asked>) -> Option<(GameType, CardSet)> {
    let (game, cards) = asked?;
    Some((game, cards?))
}

/// The shared effect of the named discard, as in the catalogue family.
fn discard_evidence(v: &PlayerView, asked: Option<Asked>) -> Option<DiscardEffect> {
    let (game, cards) = asked_discard(asked)?;
    discard_effect(v, game, cards)
}

fn valid_provenance(v: &PlayerView) -> bool {
    if v.phase == Phase::Reizen {
        return bidding_provenance(v);
    }
    if v.phase == Phase::Druecken {
        return discard_provenance(v);
    }
    let Some(contract) = v.contract else {
        return false;
    };
    let legal: crate::CardSet = v
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(*c),
            _ => None,
        })
        .collect();
    legal == skat_core::legal_cards(contract.game, v.hand, v.current_trick.led())
        && v.hand_game == Some(contract.hand)
        && v.result.is_none()
        && v.declarer.is_some()
        && v.current_trick
            .cards
            .iter()
            .skip(v.current_trick.len())
            .all(Option::is_none)
        && v.current_trick.len() < 3
        && v.current_trick
            .leader
            .unwrap_or(v.seat)
            .index()
            .wrapping_add(v.current_trick.len())
            % 3
            == v.seat.index()
}

fn eligible(v: &PlayerView) -> bool {
    v.phase == Phase::Spiel
        && v.current_seat == Some(v.seat)
        && v.legal_actions
            .iter()
            .filter(|a| matches!(a, Action::Play(_)))
            .count()
            > 1
        && v.declarer_cards.is_none()
        && (v
            .contract
            .is_some_and(|c| !c.ouvert && !matches!(c.game, crate::GameType::Null))
            || null_overtake_seat(v)
            || null_stay_seat(v))
}

/// The non-Ouvert Null declarer at the first or second seat of a trick.
fn null_overtake_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game == crate::GameType::Null && !c.ouvert)
        && v.declarer == Some(v.seat)
        && v.current_trick.len() < 2
}
/// The last seat of a non-Ouvert Farbspiel or Grand trick (#569).
fn augen_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.declarer.is_some()
        && v.current_trick.len() == 2
}
/// The declarer leading a trick of a non-Ouvert Farbspiel or Grand (#577).
fn trumpf_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.declarer == Some(v.seat)
        && v.current_trick.is_empty()
}
/// The non-Ouvert Null declarer before a lead.
fn null_exposure_seat(v: &PlayerView) -> bool {
    null_overtake_seat(v) && v.current_trick.is_empty()
}
/// The declarer leading a trick of a non-Ouvert Farbspiel or Grand (#666).
fn trumpf_lead_seat(v: &PlayerView) -> bool {
    safety_seat(v) && v.current_trick.is_empty()
}
/// The legal own Trumpf among the plays, which the higher-Trumpf question
/// lets the learner name.
fn legal_trumpf(v: &PlayerView) -> impl Iterator<Item = Card> {
    let game = v.contract.map(|c| c.game);
    v.legal_actions.iter().filter_map(move |a| match a {
        Action::Play(c) if game.is_some_and(|g| g.is_trump(*c)) => Some(*c),
        _ => None,
    })
}
/// Whether the view asks this kind: the Augen question is asked at every last
/// seat of a Farbspiel or Grand, beside the kind of #556 at a defender's last
/// seat, the Trumpf question at every declarer lead, beside Abstich, the
/// suit-exposure question at every Null declarer lead, beside the overtaking
/// question, and the higher-Trumpf question at every declarer lead of a
/// Farbspiel or Grand.
fn asks(v: &PlayerView, kind: LiveKind) -> bool {
    match kind {
        LiveKind::AugenBalance => augen_seat(v),
        LiveKind::TrumpfLeft => trumpf_seat(v),
        LiveKind::TrickSafety => safety_seat(v),
        LiveKind::NullExposure => null_exposure_seat(v),
        LiveKind::AugenTarget => augen_target_seat(v),
        LiveKind::TrickNews => trick_news_lead(v),
        LiveKind::PublicReading => public_reading_seat(v),
        LiveKind::FollowSuit => follow_suit_lead(v),
        LiveKind::TrumpfRange => trumpf_range_lead(v),
        LiveKind::TrumpfStanding => trumpf_lead_seat(v),
        LiveKind::PartnerLead => lead_seat(v),
        LiveKind::HandValue => bidding_seat(v),
        LiveKind::Discard => discard_seat(v),
        _ => question_kind(v, None) == kind,
    }
}
/// Any seat to lead a non-Ouvert Farbspiel or Grand trick after at least one
/// completed trick (#667).
fn augen_target_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.declarer.is_some()
        && v.current_trick.is_empty()
        && !v.tricks.is_empty()
}
/// A lead of a non-Ouvert Farbspiel or Grand trick after at least one completed
/// trick (#680). The shared analysis refuses a card on the table.
fn trick_news_lead(v: &PlayerView) -> bool {
    augen_target_seat(v)
}
/// A defender to lead a non-Ouvert Farbspiel or Grand trick (#668).
fn trumpf_range_lead(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.declarer.is_some_and(|d| d != v.seat)
        && v.current_trick.is_empty()
}
/// The seat holding the asked role, from the acting defender's view.
fn range_seat(v: &PlayerView, whose: RangeSeat) -> Option<Seat> {
    let declarer = v.declarer?;
    match whose {
        RangeSeat::Declarer => Some(declarer),
        RangeSeat::Partner => Seat::ALL
            .into_iter()
            .find(|&s| s != declarer && s != v.seat),
    }
}
/// The shared exact range of the asked seat.
fn range_evidence(v: &PlayerView, range: Option<LiveRange>) -> Option<TrumpfEvidence> {
    let whose = range?.whose;
    TrumpfEvidence::of(v, whose, range_seat(v, whose)?)
}
/// Kinds that name no card: their identity carries the first legal one.
fn placeholder_card(kind: LiveKind) -> bool {
    matches!(
        kind,
        LiveKind::AugenTarget
            | LiveKind::TrumpfRange
            | LiveKind::TrickNews
            | LiveKind::HandValue
            | LiveKind::Discard
    )
}
/// The identity card of a question that names none: the first own card before
/// card play, the first legal one in card play.
fn placeholder(v: &PlayerView, kind: LiveKind) -> Option<Card> {
    if preplay_question(kind) {
        v.hand.iter().next()
    } else {
        first_legal(v)
    }
}
/// The first legal card.
fn first_legal(v: &PlayerView) -> Option<Card> {
    v.legal_actions.iter().find_map(|a| match a {
        Action::Play(c) => Some(*c),
        _ => None,
    })
}
/// The shared counting bound for the asked side and threshold.
fn target_evidence(v: &PlayerView, target: Option<LiveTarget>) -> Option<LiveAugenTarget> {
    let LiveTarget { side, threshold } = target?;
    let at = THRESHOLDS.iter().position(|&t| t == threshold)?;
    let bound = augen_target(v)?;
    let range = match side {
        TargetSide::Declarer => bound.declarer,
        TargetSide::Defenders => bound.defenders,
    };
    Some(LiveAugenTarget {
        side,
        threshold,
        proven: range.proven,
        min: range.min,
        max: range.max,
        status: range.settled[at],
    })
}
/// The declarer at the first or second seat of a non-Ouvert Farbspiel or Grand
/// trick (#656).
fn safety_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.declarer == Some(v.seat)
        && v.current_trick.len() < 2
}
/// A defender leading a trick of a non-Ouvert Farbspiel or Grand (#657).
fn lead_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.declarer.is_some_and(|d| d != v.seat)
        && v.current_trick.is_empty()
}
/// A lead in a non-Ouvert Farbspiel or Grand after a completed trick (#669).
/// The shared analysis refuses a card on the table.
fn public_reading_seat(v: &PlayerView) -> bool {
    v.contract
        .is_some_and(|c| c.game != crate::GameType::Null && !c.ouvert)
        && v.current_trick.is_empty()
        && !v.tricks.is_empty()
}
/// A lead of a non-Ouvert Farbspiel or Grand trick with a side card among the
/// legal leads (#586).
fn follow_suit_lead(v: &PlayerView) -> bool {
    v.contract.is_some_and(|c| {
        c.game != crate::GameType::Null
            && !c.ouvert
            && v.legal_actions
                .iter()
                .any(|a| matches!(a, Action::Play(card) if !c.game.is_trump(*card)))
    }) && v.current_trick.is_empty()
}
/// The shared follow-suit evidence, for a side suit among the own legal leads
/// and a named other seat.
fn follow_lead_evidence(v: &PlayerView, suit: Suit, seat: Seat) -> Option<FollowEvidence> {
    let evidence = follow_evidence(v, suit, seat)?;
    let class = v.contract?.game.cards_of(skat_core::Follow::Farbe(suit));
    v.legal_actions
        .iter()
        .any(|a| matches!(a, Action::Play(c) if class.contains(*c)))
        .then_some(evidence)
}
/// Kinds that ask about a side suit and a seat: their identity carries the
/// suit's marker card.
fn suit_question(kind: LiveKind) -> bool {
    matches!(kind, LiveKind::PublicReading | LiveKind::FollowSuit)
}
/// The identity card of a public-reading or follow-suit question about `suit`.
fn suit_marker(suit: Suit) -> Card {
    Card::new(suit, Rank::Sieben)
}
/// The non-Ouvert Null defender who plays before the declarer in this trick.
fn null_stay_seat(v: &PlayerView) -> bool {
    let Some(declarer) = v.declarer.filter(|&d| d != v.seat) else {
        return false;
    };
    let leader = v.current_trick.leader.unwrap_or(v.seat);
    v.contract
        .is_some_and(|c| c.game == crate::GameType::Null && !c.ouvert)
        && (declarer.index() + 3 - leader.index()) % 3 > v.current_trick.len()
}
/// The question a new selection at this decision asks: the one the learner
/// opened beside the default one where it applies (Augen at the last seat,
/// Trumpf at a declarer lead, suit exposure at a Null declarer lead, partner
/// lead at a defender lead), else the partner-overtake question for a defender
/// answering the declarer's lead, the next-lead question for a defender playing
/// last, otherwise Abstich.
fn question_kind(v: &PlayerView, chosen: Option<LiveKind>) -> LiveKind {
    if let Some(kind) = chosen.filter(|&k| asks(v, k)) {
        return kind;
    }
    if null_overtake_seat(v) {
        return LiveKind::NullOvertake;
    }
    if null_stay_seat(v) {
        return LiveKind::NullStay;
    }
    let defender = v.declarer.is_some_and(|d| d != v.seat);
    if defender && v.current_trick.len() == 1 && v.current_trick.leader == v.declarer {
        LiveKind::Overtake
    } else if defender && v.current_trick.len() == 2 {
        LiveKind::NextLead
    } else {
        LiveKind::Abstich
    }
}
/// The shared exposure of the suit of `card`, which must be the lowest own
/// card of that suit: one identity per held suit.
fn suit_exposure(v: &PlayerView, card: Card) -> Option<SuitExposure> {
    null_low_lead_exposure(v)?
        .into_iter()
        .find(|e| e.lowest == card)
}
/// Possible/Certain first; only when no later opponent can trump is absence proven.
/// Partner overtaking has no absence proof: an empty result stays unsupported.
fn deduction(
    v: &PlayerView,
    card: Card,
    kind: LiveKind,
    named: Option<Seat>,
    target: Option<LiveTarget>,
    range: Option<LiveRange>,
    asked: Option<Asked>,
) -> Option<Proof> {
    if kind == LiveKind::Discard {
        return discard_evidence(v, asked)
            .map(|e| Proof::Discard(e.augen, e.open_suits.len() as u8, v.seat));
    }
    if kind == LiveKind::HandValue {
        // The `hand-structure` evaluator of the catalogue, from the same view.
        let PracticeFeedback::Structure {
            structure: Some(s), ..
        } = PracticePosition::live_spitzen(v.clone(), asked?.0).feedback()
        else {
            return None;
        };
        let found = LiveHandValue {
            game: s.game,
            mit: s.spitzen.mit,
            spitzen: s.spitzen.count,
            value: s.own_value(),
        };
        return Some(Proof::HandValue(found, v.seat));
    }
    if kind == LiveKind::TrumpfRange {
        let bound = range?.bound;
        return range_evidence(v, range).map(|e| Proof::TrumpfRange(bound.count(&e), e.seat));
    }
    if kind == LiveKind::PublicReading {
        return public_evidence(v, card.suit(), named?).map(Proof::PublicReading);
    }
    if kind == LiveKind::FollowSuit {
        return follow_lead_evidence(v, card.suit(), named?).map(Proof::FollowSuit);
    }
    if kind == LiveKind::TrickNews {
        return trick_news(v)
            .zip(v.declarer)
            .map(|(n, d)| Proof::TrickNews(n, d));
    }
    if kind == LiveKind::AugenTarget {
        return target_evidence(v, target)
            .zip(v.declarer)
            .map(|(e, d)| Proof::AugenTarget(e.status, d));
    }
    if kind == LiveKind::NextLead {
        return next_lead(v, Action::Play(card))
            .zip(v.declarer)
            .map(|(n, d)| Proof::NextLead(n, d));
    }
    if kind == LiveKind::TrumpfLeft {
        return trumpf_left(v, card)
            .zip(v.declarer)
            .map(|(t, d)| Proof::Trumpf(t, d));
    }
    if kind == LiveKind::AugenBalance {
        return augen_balance(v, card)
            .zip(v.declarer)
            .map(|(b, d)| Proof::Augen(b, d == v.seat, d));
    }
    if kind == LiveKind::TrumpfStanding {
        return outstanding_higher_trump(v, card)
            .zip(v.declarer)
            .map(|(s, d)| Proof::Higher(s, d));
    }
    if kind == LiveKind::NullOvertake {
        return null_overtake(v, card)
            .and_then(|n| Some(Proof::NullOvertake(n.outcome, *n.later.first()?)));
    }
    if kind == LiveKind::PartnerLead {
        let partner = Seat::ALL
            .into_iter()
            .find(|&s| s != v.seat && Some(s) != v.declarer)?;
        return partner_takes(v, card).map(|t| Proof::PartnerLead(t, partner));
    }
    if kind == LiveKind::NullStay {
        return null_stay_under(v, card)
            .zip(v.declarer)
            .map(|(n, d)| Proof::NullStay(n.outcome, d));
    }
    if kind == LiveKind::TrickSafety {
        // The first later defender, in play order.
        let first = v.current_trick.leader.unwrap_or(v.seat).index() + v.current_trick.len() + 1;
        return trick_safety(v, card).map(|t| Proof::Safety(t.any, Seat::from_index(first)));
    }
    if kind == LiveKind::NullExposure {
        return suit_exposure(v, card)
            .zip(v.declarer)
            .map(|(e, d)| Proof::NullExposure(e.exposure, d));
    }
    let found = mechanisms(v, Action::Play(card));
    if kind == LiveKind::Overtake {
        return found.iter().find_map(|m| match m {
            Mechanism::Overtake(o) => Some(Proof::Overtake(*o)),
            _ => None,
        });
    }
    Seat::ALL
        .into_iter()
        .find_map(|seat| {
            found.iter().find_map(|m| match m {
                Mechanism::Abstich(a) if a.seat == seat => Some(Proof::Danger(*a)),
                _ => None,
            })
        })
        .or_else(|| absence(v, card).map(Proof::Absent))
}
fn bounds_of(s: Standing) -> FocusAnswer {
    FocusAnswer::Bounds {
        min: s.min,
        max: s.max,
    }
}
fn expected(p: Proof) -> FocusAnswer {
    match p {
        Proof::Discard(augen, open_suits, _) => FocusAnswer::Discard { augen, open_suits },
        Proof::HandValue(e, _) => FocusAnswer::HandValue {
            mit: e.mit,
            spitzen: e.spitzen,
            value: e.value,
        },
        Proof::Danger(a) => match a.certainty {
            Certainty::Possible => FocusAnswer::Possible,
            Certainty::Certain => FocusAnswer::Certain,
        },
        Proof::Absent(_) => FocusAnswer::Absent,
        Proof::Overtake(o) => match o.certainty {
            Certainty::Possible => FocusAnswer::Possible,
            Certainty::Certain => FocusAnswer::Certain,
        },
        Proof::NextLead(n, _) => FocusAnswer::NextLead(n),
        Proof::Augen(b, declarer, _) => FocusAnswer::Count(LiveAugen::of(b, declarer).lacking),
        Proof::Higher(s, _) => bounds_of(s),
        Proof::Trumpf(t, _) => FocusAnswer::Bounds {
            min: t.min,
            max: t.max,
        },
        Proof::NullOvertake(o, _) => match o {
            Overtaking::Never => FocusAnswer::Absent,
            Overtaking::Possible => FocusAnswer::Possible,
            Overtaking::Certain => FocusAnswer::Certain,
        },
        Proof::Safety(o, _) => match o {
            Safety::Absent => FocusAnswer::Absent,
            Safety::Possible => FocusAnswer::Possible,
            Safety::Certain => FocusAnswer::Certain,
        },
        Proof::NullStay(o, _) => match o {
            Staying::Never => FocusAnswer::Absent,
            Staying::Possible => FocusAnswer::Possible,
            Staying::Certain => FocusAnswer::Certain,
        },
        Proof::PartnerLead(t, _) => match t {
            PartnerTakes::Absent => FocusAnswer::Absent,
            PartnerTakes::Possible => FocusAnswer::Possible,
            PartnerTakes::Certain => FocusAnswer::Certain,
        },
        Proof::AugenTarget(s, _) => match s {
            Settled::Reached => FocusAnswer::Certain,
            Settled::Open => FocusAnswer::Possible,
            Settled::Missed => FocusAnswer::Absent,
        },
        Proof::TrumpfRange(n, _) => FocusAnswer::Count(n),
        Proof::TrickNews(n, _) => FocusAnswer::Count(seats_with_news(&n)),
        Proof::NullExposure(e, _) => match e {
            Exposure::Absent => FocusAnswer::Absent,
            Exposure::Possible => FocusAnswer::Possible,
            Exposure::Certain => FocusAnswer::Certain,
        },
        Proof::FollowSuit(e) => match e.answer() {
            Following::Absent => FocusAnswer::Absent,
            Following::Possible => FocusAnswer::Possible,
            Following::Certain => FocusAnswer::Certain,
        },
        Proof::PublicReading(e) => match e.answer() {
            Following::Absent => FocusAnswer::Absent,
            Following::Possible => FocusAnswer::Possible,
            Following::Certain => FocusAnswer::Certain,
        },
    }
}

impl LiveAbstichView {
    /// The catalogue family matching a settled, supported question: a
    /// descriptive offer, never a judgement of the answer. `None` before
    /// settlement (an open observation step withholds `response`), for
    /// unsupported candidates and without a selection.
    pub fn practice_family(&self) -> Option<crate::practice_catalogue::PracticeFamily> {
        use crate::practice_catalogue::PracticeFamily;
        if self.unsupported || self.id.is_none() || self.response.is_none() {
            return None;
        }
        Some(match self.kind {
            LiveKind::Abstich => PracticeFamily::SideCardVulnerability,
            LiveKind::Overtake => PracticeFamily::PartnerOvertaking,
            LiveKind::NextLead => PracticeFamily::NextLead,
            LiveKind::NullOvertake => PracticeFamily::NullOvertaking,
            LiveKind::AugenBalance => PracticeFamily::AugenBalance,
            LiveKind::NullStay => PracticeFamily::NullDefender,
            LiveKind::TrickSafety => PracticeFamily::TrickSafety,
            LiveKind::PartnerLead => PracticeFamily::PartnerLead,
            LiveKind::NullExposure => PracticeFamily::NullExposure,
            LiveKind::AugenTarget => PracticeFamily::AugenTarget,
            LiveKind::PublicReading => PracticeFamily::PublicReading,
            LiveKind::TrumpfRange => PracticeFamily::TrumpfRange,
            LiveKind::FollowSuit => PracticeFamily::FollowSuit,
            LiveKind::TrumpfLeft => PracticeFamily::OpposingTrumpf,
            LiveKind::TrumpfStanding => PracticeFamily::TrumpfStanding,
            LiveKind::TrickNews => PracticeFamily::TrickNews,
            LiveKind::HandValue => PracticeFamily::HandStructure,
            LiveKind::Discard => PracticeFamily::Druecken,
        })
    }
}

/// A settled, supported question whose named card the learner then played
/// (#558). In memory only: never stored, scored or part of the history.
#[derive(Clone, Debug)]
pub(crate) struct LiveCompare {
    observation: LiveAbstichObservation,
    /// Index of the trick the card was played to, among the completed tricks.
    trick: usize,
}

/// The shared evidence of one settled question, as in [`LiveAbstichView`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveEvidence {
    /// Possible or certain Abstich.
    pub abstich: Option<Abstich>,
    /// Proven absence.
    pub absence: Option<Absence>,
    /// Partner overtaking.
    pub overtake: Option<Overtake>,
    /// Exact next leader and the declarer's position.
    pub next_lead: Option<NextLead>,
    /// Null declarer against the later defenders.
    pub null_overtake: Option<NullOvertake>,
    /// Augen the own side still lacks.
    pub augen: Option<LiveAugen>,
    /// Null defender against the declarer staying under.
    pub null_stay: Option<NullStayUnder>,
    /// Declarer card against the later defenders.
    pub trick_safety: Option<TrickSafety>,
    /// The partner's ability to take the defender's lead.
    pub partner_lead: Option<PartnerTakes>,
    /// Null declarer suit against a low lead.
    pub null_exposure: Option<SuitExposure>,
    /// Counting bound for the asked side and threshold.
    pub augen_target: Option<LiveAugenTarget>,
    /// Public answers about a side suit and the own cards' sharpening.
    pub public_reading: Option<PublicEvidence>,
    /// Whether the named seat can still follow the side suit.
    pub follow_suit: Option<FollowEvidence>,
    /// Trumpf range of the asked seat.
    pub trumpf_range: Option<TrumpfEvidence>,
    /// Opposing Trumpf that can remain after the declarer's lead.
    pub trumpf_left: Option<TrumpfLeft>,
    /// Higher Trumpf above the named own Trumpf.
    pub trumpf_standing: Option<Standing>,
    /// What the last completed trick newly proved.
    pub trick_news: Option<TrickNews>,
    /// Spitzen and lowest value of the asked game at Reizen.
    pub hand_value: Option<LiveHandValue>,
    /// What the hypothetical discard fixes for the asked game.
    pub discard: Option<DiscardEffect>,
}

/// An optional look back at the trick a settled live question was about
/// (#558): the question, the answer, the evidence and the one thing that
/// publicly happened. It never changes an answer, a score or the history, and
/// an outcome that did not occur does not refute a possibility.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveCompareView {
    /// Question kind.
    pub kind: LiveKind,
    /// Identity of the question: the card the learner then played and the seat
    /// the question named (`opponent`).
    pub id: LiveAbstichId,
    /// The learner's own answer.
    pub answer: FocusAnswer,
    /// Descriptive settlement of that answer.
    pub response: MechanismResponse,
    /// Help was used on the question.
    pub assisted: bool,
    /// The evidence the question had, from the stored permitted view.
    pub evidence: LiveEvidence,
    /// The completed trick in play order (public).
    pub trick: Vec<(Seat, Card)>,
    /// Winner of the trick.
    pub winner: Seat,
    /// Whether what the question asked about occurred: the named seat played
    /// a Trumpf (Abstich), won the trick (partner overtaking), the winner is
    /// the exact next leader (next lead) or a defender took the Null
    /// declarer's trick, or (suit exposure) a defender played a card of the
    /// suit below the one led.
    pub occurred: bool,
}

/// Current screen; neither the selection nor the pending prompt exposes certainty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAbstichView {
    /// Question kind of the selected opportunity, else of this decision.
    pub kind: LiveKind,
    /// Current decision token; selection commands must echo it.
    pub boundary: (u64, u32, usize),
    /// All legal candidates, in game order, without ranking. For the suit
    /// exposure question one per held suit: its lowest own card.
    pub candidates: Vec<Card>,
    /// Selected opportunity, if any.
    pub id: Option<LiveAbstichId>,
    /// Unsupported mode or selected candidate.
    pub unsupported: bool,
    /// Revealed only after explicit answer or help.
    pub evidence: Option<Abstich>,
    /// Proven absence, revealed like `evidence`.
    pub absence: Option<Absence>,
    /// Partner-overtake evidence, revealed like `evidence`.
    pub overtake: Option<Overtake>,
    /// Exact next leader and the declarer's position, revealed like `evidence`.
    pub next_lead: Option<NextLead>,
    /// Null declarer evidence against the later defenders, revealed like `evidence`.
    pub null_overtake: Option<NullOvertake>,
    /// Augen the own side still lacks, revealed like `evidence`.
    pub augen: Option<LiveAugen>,
    /// Null defender evidence about the declarer staying under, revealed like `evidence`.
    pub null_stay: Option<NullStayUnder>,
    /// Declarer evidence about a later defender beating the card, revealed like `evidence`.
    pub trick_safety: Option<TrickSafety>,
    /// The partner's ability to take the lead, revealed like `evidence`.
    pub partner_lead: Option<PartnerTakes>,
    /// Exposure of the picked Null declarer suit, revealed like `evidence`.
    pub null_exposure: Option<SuitExposure>,
    /// Counting bound of the Augen-target question, revealed like `evidence`.
    pub augen_target: Option<LiveAugenTarget>,
    /// Public answers about the named suit and the own cards' sharpening,
    /// revealed like `evidence`.
    pub public_reading: Option<PublicEvidence>,
    /// Follow-suit evidence about the named seat, revealed like `evidence`.
    pub follow_suit: Option<FollowEvidence>,
    /// Trumpf range of the Trumpf-range question, revealed like `evidence`.
    pub trumpf_range: Option<TrumpfEvidence>,
    /// Opposing Trumpf bounds after the lead, revealed like `evidence`.
    pub trumpf_left: Option<TrumpfLeft>,
    /// Higher Trumpf above the named own Trumpf, revealed like `evidence`.
    pub trumpf_standing: Option<Standing>,
    /// What the last completed trick newly proved, revealed like `evidence`.
    pub trick_news: Option<TrickNews>,
    /// Spitzen and lowest value of the asked game at Reizen, revealed like
    /// `evidence`.
    pub hand_value: Option<LiveHandValue>,
    /// What the hypothetical discard of the Drücken question fixes, revealed
    /// like `evidence`.
    pub discard: Option<DiscardEffect>,
    /// Descriptive settlement, only after explicit answer or skip; withheld
    /// while the observation step is open unless help was requested there.
    pub response: Option<MechanismResponse>,
    /// The observation step of an unaided answer (#546), without the
    /// accepted set; none where it is not offered.
    pub observation: Option<ObservationView>,
    /// Sticky assistance.
    pub assisted: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LiveAbstichState {
    pub(crate) open: bool,
    selected: Option<usize>,
    /// The question the learner opened beside the default one (#569, #577, #657,
    /// #658).
    chosen: Option<LiveKind>,
    pub(crate) observations: Vec<LiveAbstichObservation>,
}

impl Session {
    /// Forget in-memory observations after confirmed history reset. The game is unchanged.
    pub fn forget_live_abstich(&mut self) {
        self.live_abstich = Default::default();
        self.live_compare = None;
    }
    /// Offer the observation step after unaided live answers. Off by default.
    pub fn offer_live_observation_step(&mut self) {
        self.live_observation_step = true;
    }
    /// Frozen observations of this decision, for the single learning history.
    pub fn live_abstich_observations(&self) -> &[LiveAbstichObservation] {
        &self.live_abstich.observations
    }
    /// Deliberate entry remains available even when this mode is unsupported.
    pub fn live_abstich(&self) -> Option<LiveAbstichView> {
        if !self.live_abstich.open {
            return None;
        }
        let o = self
            .live_abstich
            .selected
            .map(|i| &self.live_abstich.observations[i]);
        // While the step is open the answer's feedback stays hidden (help in
        // the step reveals it).
        let o_shown = o.filter(|o| !o.step.pending() || o.step.help);
        let kind = o.map_or_else(
            || {
                question_kind(
                    &self.game.view(crate::PlayerId::HUMAN.seat(self.dealer)),
                    self.live_abstich.chosen,
                )
            },
            |o| o.id.kind,
        );
        Some(LiveAbstichView {
            kind,
            boundary: self
                .human_decision()
                .map_or((0, 0, 0), |k| (k.lineage, k.number, k.actions)),
            candidates: self.view_candidates(kind),
            id: o.map(|o| o.id),
            unsupported: !self.live_abstich_eligible(kind)
                || o.is_some_and(|o| o.evidence.is_none())
                // A declarer lead without a Trumpf has nothing to name.
                || (kind == LiveKind::TrumpfStanding && self.view_candidates(kind).is_empty()),
            evidence: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::Danger(a)) => Some(a),
                    _ => None,
                }),
            absence: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::Absent(a)) => Some(a),
                    _ => None,
                }),
            overtake: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::Overtake(e)) => Some(e),
                    _ => None,
                }),
            next_lead: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::NextLead(n, _)) => Some(n),
                    _ => None,
                }),
            null_overtake: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::NullOvertake(..))))
                .and_then(|o| null_overtake(&o.provenance, o.id.card)),
            augen: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::Augen(b, d, _)) => Some(LiveAugen::of(b, d)),
                    _ => None,
                }),
            null_stay: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::NullStay(..))))
                .and_then(|o| null_stay_under(&o.provenance, o.id.card)),
            trick_safety: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::Safety(..))))
                .and_then(|o| trick_safety(&o.provenance, o.id.card)),
            partner_lead: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::PartnerLead(t, _)) => Some(t),
                    _ => None,
                }),
            null_exposure: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::NullExposure(..))))
                .and_then(|o| suit_exposure(&o.provenance, o.id.card)),
            augen_target: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::AugenTarget(..))))
                .and_then(|o| target_evidence(&o.provenance, o.id.target)),
            public_reading: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::PublicReading(e)) => Some(e),
                    _ => None,
                }),
            follow_suit: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::FollowSuit(e)) => Some(e),
                    _ => None,
                }),
            trumpf_left: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::Trumpf(t, _)) => Some(t),
                    _ => None,
                }),
            trumpf_range: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::TrumpfRange(..))))
                .and_then(|o| range_evidence(&o.provenance, o.id.range)),
            trumpf_standing: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::Higher(s, _)) => Some(s),
                    _ => None,
                }),
            trick_news: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::TrickNews(n, _)) => Some(n),
                    _ => None,
                }),
            hand_value: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .and_then(|o| match o.evidence {
                    Some(Proof::HandValue(e, _)) => Some(e),
                    _ => None,
                }),
            discard: o_shown
                .filter(|o| o.assisted || o.given.is_some())
                .filter(|o| matches!(o.evidence, Some(Proof::Discard(..))))
                .and_then(|o| discard_evidence(&o.provenance, o.id.asked_pair())),
            response: o_shown
                .filter(|o| o.given.is_some() || o.skipped)
                .map(|o| o.response()),
            observation: o.filter(|o| !o.step.options.is_empty()).map(|o| {
                let pending = o.step.pending();
                ObservationView {
                    options: if pending {
                        o.step.options.clone()
                    } else {
                        Vec::new()
                    },
                    pending,
                    response: o.step.response.map(|r| r.0),
                    matching: o.step.response.is_some_and(|r| r.1),
                }
            }),
            assisted: o.is_some_and(|o| o.assisted),
        })
    }
    /// Remember the settled question whose named card the learner now plays;
    /// any other human action drops an earlier offer. Opponent actions leave
    /// it untouched. Call before the decision's observations are cleared.
    pub(crate) fn note_live_compare(&mut self, actor: Option<Seat>, action: Action) {
        if !actor.is_some_and(|s| crate::PlayerId::on_seat(s, self.dealer).is_human()) {
            return;
        }
        self.live_compare = match action {
            Action::Play(card) if !self.is_practice() => self
                .live_abstich
                .observations
                .iter()
                .find(|o| {
                    o.id.card == card
                        // Its card is a placeholder or suit marker: nothing was
                        // asked about it.
                        && !placeholder_card(o.id.kind)
                        && !suit_question(o.id.kind)
                        && o.evidence.is_some()
                        && o.given.is_some()
                        && !o.skipped
                        && !o.step.pending()
                })
                .map(|o| LiveCompare {
                    trick: o.provenance.tricks.len(),
                    observation: o.clone(),
                }),
            _ => None,
        };
    }
    /// The comparison offered once the trick of a settled question is complete.
    /// Built from public play and the stored permitted view only.
    pub fn live_compare(&self) -> Option<LiveCompareView> {
        let c = self.live_compare.as_ref()?;
        let o = &c.observation;
        let t = *self
            .game
            .view(crate::PlayerId::HUMAN.seat(self.dealer))
            .tricks
            .get(c.trick)?;
        let trick: Vec<(Seat, Card)> = t
            .cards
            .iter()
            .enumerate()
            .map(|(i, &card)| (Seat::ALL[(t.leader.index() + i) % 3], card))
            .collect();
        let named = o.id.opponent?;
        let game = o.provenance.contract?.game;
        let proof = o.evidence?;
        let occurred = match proof {
            Proof::Danger(_) | Proof::Absent(_) => trick
                .iter()
                .any(|&(seat, card)| seat == named && game.is_trump(card)),
            Proof::Overtake(_) => t.winner == named,
            Proof::NextLead(n, _) => t.winner == n.leader,
            Proof::NullOvertake(..) => t.winner != o.provenance.seat,
            // A count has no occurrence to compare with the trick (#569).
            // No card is named, so none is compared (#669, #586).
            Proof::PublicReading(..)
            | Proof::FollowSuit(..)
            | Proof::HandValue(..)
            | Proof::Discard(..) => return None,
            Proof::Augen(..)
            | Proof::AugenTarget(..)
            | Proof::Higher(..)
            | Proof::Trumpf(..)
            | Proof::TrumpfRange(..)
            | Proof::TrickNews(..) => return None,
            Proof::NullStay(_, declarer) => t.winner != declarer,
            Proof::Safety(..) => t.winner != o.provenance.seat,
            Proof::PartnerLead(_, partner) => t.winner == partner,
            Proof::NullExposure(_, declarer) => trick.iter().any(|&(seat, card)| {
                seat != declarer
                    && card.suit() == o.id.card.suit()
                    && game.beats(o.id.card, card, card)
            }),
        };
        Some(LiveCompareView {
            kind: o.id.kind,
            id: o.id,
            answer: o.given?,
            response: o.response(),
            assisted: o.assisted,
            evidence: evidence_of(o, proof),
            trick,
            winner: t.winner,
            occurred,
        })
    }
    fn view_candidates(&self, kind: LiveKind) -> Vec<Card> {
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        if placeholder_card(kind) {
            // The learner names what is asked, never a card.
            return Vec::new();
        }
        if kind == LiveKind::NullExposure {
            return null_low_lead_exposure(&view)
                .into_iter()
                .flatten()
                .map(|e| e.lowest)
                .collect();
        }
        if kind == LiveKind::PublicReading {
            return Suit::ALL
                .into_iter()
                .filter(|&s| public_reading_seat(&view) && public_following(&view, s).is_some())
                .map(suit_marker)
                .collect();
        }
        if kind == LiveKind::FollowSuit {
            // Any other seat: both are askable wherever one is.
            return Suit::ALL
                .into_iter()
                .filter(|&s| {
                    let other = Seat::from_index(view.seat.index() + 1);
                    follow_suit_lead(&view) && follow_lead_evidence(&view, s, other).is_some()
                })
                .map(suit_marker)
                .collect();
        }
        if kind == LiveKind::TrumpfStanding {
            return legal_trumpf(&view).collect();
        }
        view.legal_actions
            .into_iter()
            .filter_map(|a| {
                if let Action::Play(c) = a {
                    Some(c)
                } else {
                    None
                }
            })
            .collect()
    }
    fn live_abstich_eligible(&self, kind: LiveKind) -> bool {
        !self.is_practice()
            && !self.config().shows_all_cards()
            && self.human_decision().is_some()
            && eligible_for(
                &self.game.view(crate::PlayerId::HUMAN.seat(self.dealer)),
                kind,
            )
    }
    pub(crate) fn start_live_abstich(&mut self) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        if self.quiz.is_pending() || self.guided.is_some() || self.coach.pending.is_some() {
            return Err(crate::AppError::QuestionPending);
        }
        self.live_abstich.open = true;
        self.live_abstich.selected = None;
        self.live_abstich.chosen = None;
        Ok(Vec::new())
    }
    /// Open the Augen question instead of the default one of this decision.
    pub(crate) fn start_live_augen(&mut self) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::AugenBalance);
        Ok(events)
    }
    /// Open the Trumpf question instead of the default one of this decision.
    pub(crate) fn start_live_trumpf(&mut self) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::TrumpfLeft);
        Ok(events)
    }
    /// Open the partner-lead question instead of the default one of this decision.
    pub(crate) fn start_live_partner_lead(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::PartnerLead);
        Ok(events)
    }
    /// Open the suit-exposure question instead of the default one of a Null
    /// declarer lead.
    pub(crate) fn start_live_null_exposure(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::NullExposure);
        Ok(events)
    }
    /// Open the public-reading question instead of the default one (#669).
    pub(crate) fn start_live_public_reading(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::PublicReading);
        Ok(events)
    }
    /// Open the follow-suit question instead of the default one of a lead
    /// (#586).
    pub(crate) fn start_live_follow_suit(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::FollowSuit);
        Ok(events)
    }
    /// Open the trick-safety question instead of the default one (#656).
    pub(crate) fn start_live_trick_safety(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::TrickSafety);
        Ok(events)
    }
    /// Open the Augen-target question instead of the default one of a lead
    /// (#667).
    pub(crate) fn start_live_augen_target(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::AugenTarget);
        Ok(events)
    }
    /// Name the side and threshold of the opened Augen-target question.
    pub(crate) fn select_live_augen_target(
        &mut self,
        boundary: (u64, u32, usize),
        target: LiveTarget,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        let card = first_legal(&view)
            .filter(|_| {
                question_kind(&view, self.live_abstich.chosen) == LiveKind::AugenTarget
                    && THRESHOLDS.contains(&target.threshold)
            })
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        self.select_live(boundary, card, None, Some(target), None, None)
    }
    /// Open the Trumpf-range question instead of the default one of a
    /// defender's lead (#668).
    pub(crate) fn start_live_trumpf_range(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::TrumpfRange);
        Ok(events)
    }
    /// Name the seat role and bound of the opened Trumpf-range question.
    pub(crate) fn select_live_trumpf_range(
        &mut self,
        boundary: (u64, u32, usize),
        range: LiveRange,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        let card = first_legal(&view)
            .filter(|_| question_kind(&view, self.live_abstich.chosen) == LiveKind::TrumpfRange)
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        self.select_live(boundary, card, None, None, Some(range), None)
    }
    /// Open the trick-news question instead of the default one of a lead
    /// (#680). It names nothing, so entering it presents it.
    pub(crate) fn start_live_trick_news(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::TrickNews);
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        match (self.human_decision(), first_legal(&view)) {
            (Some(key), Some(card))
                if self.live_abstich_eligible(LiveKind::TrickNews)
                    && asks(&view, LiveKind::TrickNews) =>
            {
                self.select_live(
                    (key.lineage, key.number, key.actions),
                    card,
                    None,
                    None,
                    None,
                    None,
                )
            }
            // Entry stays available where the question is unsupported.
            _ => Ok(events),
        }
    }
    /// Open the higher-Trumpf question instead of the default one (#666).
    pub(crate) fn start_live_trumpf_standing(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::TrumpfStanding);
        Ok(events)
    }
    /// Open the Spitzen and game-value question at an own Reizen decision
    /// (#676).
    pub(crate) fn start_live_hand_value(
        &mut self,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::HandValue);
        Ok(events)
    }
    /// Name the Farbspiel or Grand of the opened Reizen question.
    pub(crate) fn select_live_hand_value(
        &mut self,
        boundary: (u64, u32, usize),
        game: GameType,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        let card = placeholder(&view, LiveKind::HandValue)
            .filter(|_| {
                question_kind(&view, self.live_abstich.chosen) == LiveKind::HandValue
                    && game != GameType::Null
            })
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        self.select_live(boundary, card, None, None, None, Some((game, None)))
    }
    /// Open the question about a hypothetical discard at the own Drücken
    /// decision (#677).
    pub(crate) fn start_live_discard(&mut self) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let events = self.start_live_abstich()?;
        self.live_abstich.chosen = Some(LiveKind::Discard);
        Ok(events)
    }
    /// Name the Farbspiel or Grand and the two own cards of the opened Drücken
    /// question. Nothing is discarded.
    pub(crate) fn select_live_discard(
        &mut self,
        boundary: (u64, u32, usize),
        game: GameType,
        cards: CardSet,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        let card = placeholder(&view, LiveKind::Discard)
            .filter(|_| {
                question_kind(&view, self.live_abstich.chosen) == LiveKind::Discard
                    && discard_effect(&view, game, cards).is_some()
            })
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        self.select_live(boundary, card, None, None, None, Some((game, Some(cards))))
    }
    pub(crate) fn select_live_abstich(
        &mut self,
        boundary: (u64, u32, usize),
        card: Card,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let kind = question_kind(
            &self.game.view(crate::PlayerId::HUMAN.seat(self.dealer)),
            self.live_abstich.chosen,
        );
        if suit_question(kind) || !self.view_candidates(kind).contains(&card) {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        self.select_live(boundary, card, None, None, None, None)
    }
    /// Open the observation of one validated selection at this decision.
    fn select_live(
        &mut self,
        boundary: (u64, u32, usize),
        card: Card,
        named: Option<Seat>,
        target: Option<LiveTarget>,
        range: Option<LiveRange>,
        asked: Option<Asked>,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let kind = question_kind(
            &self.game.view(crate::PlayerId::HUMAN.seat(self.dealer)),
            self.live_abstich.chosen,
        );
        if !self.live_abstich.open || !self.live_abstich_eligible(kind) {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        let key = self
            .human_decision()
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        if boundary != (key.lineage, key.number, key.actions) {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        if let Some(i) = self.live_abstich.observations.iter().position(|o| {
            let id = o.id;
            (id.card, id.kind, id.target, id.range, id.asked_pair())
                == (card, kind, target, range, asked)
                && named.is_none_or(|s| id.opponent == Some(s))
        }) {
            self.live_abstich.selected = Some(i);
        } else {
            let provenance = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
            let evidence = deduction(&provenance, card, kind, named, target, range, asked);
            let id = LiveAbstichId {
                lineage: key.lineage,
                game: key.number,
                actions: key.actions,
                card,
                opponent: evidence.map(Proof::seat),
                version: if matches!(evidence, Some(Proof::Absent(_))) {
                    2
                } else {
                    1
                },
                kind,
                target,
                range,
                asked: asked.map(|a| a.0),
                discard: asked.and_then(|a| a.1),
            };
            self.live_abstich.selected = Some(self.live_abstich.observations.len());
            self.live_abstich.observations.push(LiveAbstichObservation {
                id,
                provenance,
                evidence,
                given: None,
                assisted: false,
                skipped: false,
                step: LiveStep::default(),
            });
        }
        Ok(vec![crate::AppEvent::LiveAbstich])
    }
    pub(crate) fn select_live_public_reading(
        &mut self,
        boundary: (u64, u32, usize),
        suit: Suit,
        seat: Seat,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        self.select_live_suit(LiveKind::PublicReading, boundary, suit, seat)
    }
    /// Name the side suit and the other seat of the follow-suit question.
    pub(crate) fn select_live_follow_suit(
        &mut self,
        boundary: (u64, u32, usize),
        suit: Suit,
        seat: Seat,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        if seat == crate::PlayerId::HUMAN.seat(self.dealer) {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        self.select_live_suit(LiveKind::FollowSuit, boundary, suit, seat)
    }
    fn select_live_suit(
        &mut self,
        kind: LiveKind,
        boundary: (u64, u32, usize),
        suit: Suit,
        seat: Seat,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let marker = suit_marker(suit);
        let view = self.game.view(crate::PlayerId::HUMAN.seat(self.dealer));
        if question_kind(&view, self.live_abstich.chosen) != kind
            || !self.view_candidates(kind).contains(&marker)
        {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        self.select_live(boundary, marker, Some(seat), None, None, None)
    }
    pub(crate) fn respond_live_abstich(
        &mut self,
        id: LiveAbstichId,
        action: LiveAbstichAction,
    ) -> Result<Vec<crate::AppEvent>, crate::AppError> {
        let key = self
            .human_decision()
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        if !self.live_abstich.open
            || (id.lineage, id.game, id.actions) != (key.lineage, key.number, key.actions)
        {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        let offer = self.live_observation_step;
        let o = self
            .live_abstich
            .selected
            .and_then(|i| self.live_abstich.observations.get_mut(i))
            .filter(|o| o.id == id)
            .ok_or(crate::AppError::StaleLiveAbstich)?;
        if action == LiveAbstichAction::Close {
            self.live_abstich.open = false;
            return Ok(Vec::new());
        }
        if o.evidence.is_none() {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        if o.step.pending() {
            // The answer is stored and scored; nothing here touches it.
            match action {
                LiveAbstichAction::Observe(choice) if o.step.options.contains(&choice) => {
                    let matching = o.step.accepted.contains(&choice);
                    o.step.response = Some((ObservationResponse::Chosen(choice), matching));
                }
                LiveAbstichAction::Observe(_) => return Err(crate::AppError::StaleLiveAbstich),
                LiveAbstichAction::Skip => {
                    o.step.response = Some((ObservationResponse::Skipped, false));
                }
                LiveAbstichAction::Help => o.step.help = true,
                _ => {}
            }
            return Ok(vec![crate::AppEvent::LiveAbstich]);
        }
        if matches!(action, LiveAbstichAction::Observe(_)) {
            return Err(crate::AppError::StaleLiveAbstich);
        }
        if o.given.is_none() && !o.skipped {
            match action {
                LiveAbstichAction::Help => o.assisted = true,
                LiveAbstichAction::Skip => o.skipped = true,
                LiveAbstichAction::Answer(g) if answer_allowed(o.id.kind, g) => {
                    o.given = Some(g);
                    if offer && !o.assisted {
                        let accepted = live_position(o).accepted_observations();
                        if !accepted.is_empty() {
                            o.step.options = live_position(o).observation_options();
                            o.step.accepted = accepted;
                        }
                    }
                }
                _ => return Err(crate::AppError::StaleLiveAbstich),
            }
        }
        Ok(vec![crate::AppEvent::LiveAbstich])
    }
}

/// The observation response to one unaided live answer (#546), stored apart
/// from the answer. Descriptive only; never part of its score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveObservationEntry {
    /// Attempt of the answered question.
    pub attempt: AttemptId,
    /// Identity of the answered question.
    pub id: LiveAbstichId,
    /// Choice or skip.
    pub response: ObservationResponse,
    /// The choice is among the observations the analysis names.
    pub matching: bool,
    /// Help was requested during the step.
    pub assisted: bool,
}

/// Persisted observation, independently namespaced by the store attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAbstichEntry {
    /// Durable attempt; no seed or restart collision.
    pub attempt: AttemptId,
    /// Immutable provenance and monotone response state.
    pub observation: LiveAbstichObservation,
}

impl LearningHistory {
    /// Live observations in original presentation order.
    pub fn live_abstich_entries(&self) -> &[LiveAbstichEntry] {
        &self.live_abstich
    }
    /// Idempotently record a snapshot batch; provenance is checked at entry/load, never per frame.
    pub fn record_live_abstich(
        &mut self,
        attempt: AttemptId,
        observations: &[LiveAbstichObservation],
    ) -> Result<bool, LearningError> {
        let a = self
            .attempts
            .iter()
            .find(|a| a.id == attempt)
            .ok_or(LearningError::UnknownAttempt)?;
        if a.kind != AttemptKind::Series {
            return Err(LearningError::InvalidContext);
        }
        let mut updates = Vec::new();
        let mut new = Vec::new();
        for o in observations {
            let mut o = o.clone();
            o.step = LiveStep::default();
            let key = (attempt, o.id);
            if let Some(&i) = self.live_keys.get(&key) {
                let old = &self.live_abstich[i].observation;
                if old.provenance != o.provenance {
                    return Err(LearningError::InvalidProvenance);
                }
                // A settled response and assistance cannot be replaced by resent old batches.
                o.evidence = old.evidence;
                if old.given.is_some() || old.skipped {
                    continue;
                }
                if old.assisted {
                    o.assisted = true;
                }
                if o.given.is_some_and(|g| !answer_allowed(o.id.kind, g))
                    || (o.given.is_some() && o.skipped)
                    || (o.evidence.is_none() && (o.given.is_some() || o.skipped || o.assisted))
                {
                    return Err(LearningError::InvalidProvenance);
                }
                if *old != o {
                    updates.push((i, o));
                }
            } else {
                if new
                    .iter()
                    .any(|e: &LiveAbstichEntry| e.observation.id == o.id)
                {
                    continue;
                }
                o.validate()?;
                new.push(LiveAbstichEntry {
                    attempt,
                    observation: o,
                });
            }
        }
        if self.events.len() + self.focus.len() + self.live_abstich.len() + new.len()
            > crate::MAX_LEARNING_EVENTS
        {
            self.refused = true;
            return Err(LearningError::Full);
        }
        let mut changed = !updates.is_empty() || !new.is_empty();
        for (i, o) in updates {
            self.live_abstich[i].observation = o;
        }
        for e in new {
            self.live_keys
                .insert((attempt, e.observation.id), self.live_abstich.len());
            self.live_abstich.push(e);
        }
        for o in observations {
            let Some((response, matching)) = o.step.response else {
                continue;
            };
            if self
                .live_observations
                .iter()
                .any(|e| e.attempt == attempt && e.id == o.id)
            {
                continue;
            }
            if self.total_stored() >= crate::MAX_LEARNING_EVENTS {
                self.refused = true;
                return Err(LearningError::Full);
            }
            let entry = LiveObservationEntry {
                attempt,
                id: o.id,
                response,
                matching,
                assisted: o.step.help,
            };
            self.check_live_observation(&entry)?;
            self.live_observations.push(entry);
            changed = true;
        }
        Ok(changed)
    }

    /// Observation responses of live questions in persisted order.
    pub fn live_observation_entries(&self) -> &[LiveObservationEntry] {
        &self.live_observations
    }

    /// Descriptive counts of the responses of one question kind; their own
    /// denominators, never mixed with the catalogue responses.
    pub fn live_observation_counts(&self, kind: LiveKind) -> ObservationCounts {
        ObservationCounts::tally(
            self.live_observations
                .iter()
                .filter(|e| e.id.kind == kind)
                .map(|e| (e.response, e.matching, e.assisted)),
        )
    }

    /// The response belongs to a stored, unaided, supported answer; its
    /// choice and `matching` follow the shared accepted-set derivation.
    fn check_live_observation(&self, e: &LiveObservationEntry) -> Result<(), LearningError> {
        let invalid = LearningError::InvalidProvenance;
        let o = &self
            .live_abstich
            .get(*self.live_keys.get(&(e.attempt, e.id)).ok_or(invalid)?)
            .ok_or(invalid)?
            .observation;
        if o.given.is_none() || o.assisted || o.skipped || o.evidence.is_none() {
            return Err(invalid);
        }
        let position = live_position(o);
        let accepted = position.accepted_observations();
        let ok = match e.response {
            ObservationResponse::Skipped => !e.matching,
            ObservationResponse::Chosen(c) => {
                position.observation_options().contains(&c) && e.matching == accepted.contains(&c)
            }
        };
        if ok && !accepted.is_empty() {
            Ok(())
        } else {
            Err(invalid)
        }
    }

    pub(crate) fn validate_live_observations(&self) -> Result<(), LearningError> {
        if self.total_stored() > crate::MAX_LEARNING_EVENTS {
            return Err(LearningError::TooLarge);
        }
        let mut seen = std::collections::HashSet::new();
        for e in &self.live_observations {
            if !seen.insert((e.attempt, e.id)) {
                return Err(LearningError::DuplicateEvent);
            }
            self.check_live_observation(e)?;
        }
        Ok(())
    }
    pub(crate) fn validate_live_abstich(&mut self) -> Result<(), LearningError> {
        if self.events.len() + self.focus.len() + self.live_abstich.len()
            > crate::MAX_LEARNING_EVENTS
        {
            return Err(LearningError::TooLarge);
        }
        self.live_keys.clear();
        let kinds: std::collections::HashMap<_, _> =
            self.attempts.iter().map(|a| (a.id, a.kind)).collect();
        for (i, e) in self.live_abstich.iter_mut().enumerate() {
            if kinds.get(&e.attempt) != Some(&AttemptKind::Series) {
                return Err(LearningError::InvalidContext);
            }
            e.observation.validate()?;
            if self
                .live_keys
                .insert((e.attempt, e.observation.id), i)
                .is_some()
            {
                return Err(LearningError::DuplicateEvent);
            }
        }
        Ok(())
    }
    /// Separate series/closed-view/schema-v1 rows split by sticky assistance.
    pub fn live_abstich_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::Abstich)
    }
    /// The partner-overtake observations with their own denominators.
    pub fn live_overtake_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::Overtake)
    }
    /// The Null overtaking observations with their own denominators.
    pub fn live_null_overtake_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::NullOvertake)
    }
    /// The partner-lead observations with their own denominators.
    pub fn live_partner_lead_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::PartnerLead)
    }
    /// The Augen balance observations with their own denominators.
    pub fn live_augen_balance_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::AugenBalance)
    }
    /// The Null suit-exposure observations with their own denominators.
    pub fn live_null_exposure_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::NullExposure)
    }
    /// The Null defender stay-under observations with their own denominators.
    pub fn live_null_stay_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::NullStay)
    }
    /// The declarer trick-safety observations with their own denominators.
    pub fn live_trick_safety_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::TrickSafety)
    }
    /// The Augen-target observations with their own denominators.
    pub fn live_augen_target_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::AugenTarget)
    }
    /// The public-reading observations with their own denominators.
    pub fn live_public_reading_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::PublicReading)
    }
    /// The trick-news observations with their own denominators.
    pub fn live_trick_news_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::TrickNews)
    }
    /// The follow-suit observations with their own denominators.
    pub fn live_follow_suit_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::FollowSuit)
    }
    /// The Trumpf-range observations with their own denominators.
    pub fn live_trumpf_range_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::TrumpfRange)
    }
    /// The declarer Trumpf-lead observations with their own denominators.
    pub fn live_trumpf_left_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::TrumpfLeft)
    }
    /// The declarer higher-Trumpf observations with their own denominators.
    pub fn live_trumpf_standing_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::TrumpfStanding)
    }
    /// The Reizen Spitzen and game-value observations with their own
    /// denominators.
    pub fn live_hand_value_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::HandValue)
    }
    /// The Drücken discard observations with their own denominators.
    pub fn live_discard_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::Discard)
    }
    /// The next-lead observations with their own denominators.
    pub fn live_next_lead_summary(&self) -> [(bool, MechanismCounts); 2] {
        self.live_summary(LiveKind::NextLead)
    }
    fn live_summary(&self, kind: LiveKind) -> [(bool, MechanismCounts); 2] {
        let mut rows = [
            (false, MechanismCounts::default()),
            (true, MechanismCounts::default()),
        ];
        for e in self
            .live_abstich
            .iter()
            .filter(|e| e.observation.id.kind == kind)
        {
            let c = &mut rows[usize::from(e.observation.assisted)].1;
            if e.observation.evidence.is_none() {
                c.presented += 1;
                c.unsupported += 1;
                c.unknown += 1;
            } else {
                c.add(e.observation.response());
            }
        }
        rows
    }
}

#[cfg(test)]
mod practice_offer_tests {
    use super::*;
    use crate::practice_catalogue::PracticeFamily;

    fn settled(kind: LiveKind) -> LiveAbstichView {
        let card = Card::new(skat_core::Suit::Kreuz, skat_core::Rank::Ass);
        LiveAbstichView {
            kind,
            boundary: (1, 1, 0),
            candidates: vec![card],
            id: Some(LiveAbstichId {
                lineage: 1,
                game: 1,
                actions: 0,
                card,
                opponent: Some(Seat::Mittelhand),
                version: 1,
                kind,
                target: None,
                range: None,
                asked: None,
                discard: None,
            }),
            unsupported: false,
            evidence: None,
            absence: None,
            overtake: None,
            next_lead: None,
            null_overtake: None,
            augen: None,
            null_stay: None,
            trick_safety: None,
            partner_lead: None,
            null_exposure: None,
            augen_target: None,
            public_reading: None,
            follow_suit: None,
            trumpf_range: None,
            trumpf_left: None,
            trumpf_standing: None,
            trick_news: None,
            hand_value: None,
            discard: None,
            response: Some(MechanismResponse::Skipped),
            observation: None,
            assisted: false,
        }
    }

    #[test]
    fn offered_only_when_settled_and_supported() {
        let family = |k| settled(k).practice_family();
        assert_eq!(
            family(LiveKind::Abstich),
            Some(PracticeFamily::SideCardVulnerability)
        );
        assert_eq!(
            family(LiveKind::Overtake),
            Some(PracticeFamily::PartnerOvertaking)
        );
        let mut view = settled(LiveKind::Abstich);
        view.response = None;
        assert_eq!(view.practice_family(), None);
        let mut view = settled(LiveKind::Abstich);
        view.unsupported = true;
        assert_eq!(view.practice_family(), None);
        assert_eq!(family(LiveKind::NextLead), Some(PracticeFamily::NextLead));
        let mut view = settled(LiveKind::Overtake);
        view.id = None;
        assert_eq!(view.practice_family(), None);
    }
}
