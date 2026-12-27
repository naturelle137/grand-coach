// SPDX-License-Identifier: EUPL-1.2

//! The post-game teacher review (#735): after a completed game the one to
//! three own card, bidding or discard decisions with the largest sampled cost,
//! each with the better choice and a reason. Nothing is analysed here; the
//! items come from comparisons the live coach already finished.
//! Counts and costs describe those sampled comparisons;
//! they say nothing about mastery.

use serde::{Deserialize, Serialize};
use skat_analysis::debrief::Reason;
use skat_analysis::discard_advice::DiscardCandidate;
use skat_core::{Action, Card, GameResult, GameType, Rank, Seat, Suit};

use crate::context::DecisionContext;

/// Most decisions the review lists.
pub const MAX_POST_GAME_ITEMS: usize = 3;

/// Most series decisions stored per game (bid, Hand, declaration).
pub const MAX_SERIES_DECISIONS: usize = 3;

/// Detector id of a clear gap without a supported tactical pattern.
pub const DETECTOR_GAP: &str = "card-gap";

/// One listed decision: the chosen and better actions and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostGameItem {
    /// Actions applied before the decision: the position in the recording
    /// the link opens.
    pub actions: usize,
    /// The table as the player saw it, with the chosen action.
    pub context: DecisionContext,
    /// The better card from the player's own hand.
    pub better: Option<Card>,
    /// Better discard and game, for a discard decision.
    pub discard: Option<DiscardCandidate>,
    /// Better legal action: a bid or pass, Hand or pickup, or announcement.
    pub alternative: Option<Action>,
    /// Sampled outcome contrast for the bidding choice.
    pub bid_reason: Option<skat_coach::Reason>,
    /// Own cards behind a bidding choice without hand advice (#812).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts: Option<HandFacts>,
    /// The bidding or declaration advice behind a pre-play item (#760): game,
    /// bid limit or announcement, losers and standing cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advice: Option<crate::PrePlayAdvice>,
    /// The supported model pattern, if any.
    pub reason: Option<Reason>,
    /// The clearly located card behind a reading mistake.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<skat_coach::CardReading>,
    /// A Null declarer's advised card with its reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub null: Option<skat_analysis::null_declarer::Declarer>,
    /// Id of the detector behind the item.
    pub detector: String,
    /// Sampled expected loss of the chosen action against the better one, in
    /// the seat's utility points (game points; a defender counts half).
    pub cost: f64,
    /// Id of the drill that practises this decision, card-play or pre-play
    /// theme; none where no drill fits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
}

impl PostGameItem {
    fn drill(&self) -> Option<String> {
        use crate::training::{PreTheme, pre_theme_of_detector};
        let pre = match pre_theme_of_detector(&self.detector) {
            // That drill asks Null or a trump game: nothing else to practise
            // there when neither game was Null.
            Some(PreTheme::Null) if !self.involves_null() => None,
            None if self.context.phase == skat_core::Phase::Reizen => Some(PreTheme::BidLimit),
            theme => theme,
        };
        pre.map(PreTheme::id)
            .or_else(|| {
                self.reason
                    .as_ref()
                    .and_then(crate::training::CardTheme::of_reason)
                    .map(crate::training::CardTheme::id)
            })
            .map(str::to_owned)
    }

    fn involves_null(&self) -> bool {
        [Some(self.context.action), self.alternative]
            .into_iter()
            .any(|a| matches!(a, Some(Action::Announce(a)) if a.game == GameType::Null))
    }
}

/// Own cards that carry the reason of a bidding, Hand or announcement
/// choice (#812).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandFacts {
    /// Buben in the hand.
    pub jacks: u8,
    /// Asse in the hand.
    pub aces: u8,
    /// The longest suit, Buben not counted.
    pub suit: Suit,
    /// Its number of cards.
    pub length: u8,
}

impl HandFacts {
    /// The facts of `hand`; with a suit `game` its Trumpf suit instead of
    /// the longest one.
    pub fn of(hand: &[Card], game: Option<GameType>) -> HandFacts {
        let count = |rank| hand.iter().filter(|c| c.rank() == rank).count() as u8;
        let length = |suit| {
            hand.iter()
                .filter(|c| c.rank() != Rank::Bube && c.suit() == suit)
                .count() as u8
        };
        let suit = match game {
            Some(GameType::Farbe(suit)) => suit,
            _ => Suit::ALL
                .into_iter()
                .rev()
                .max_by_key(|&s| length(s))
                .unwrap_or(Suit::Kreuz),
        };
        HandFacts {
            jacks: count(Rank::Bube),
            aces: count(Rank::Ass),
            suit,
            length: length(suit),
        }
    }
}

/// A game lost as überreizt (ISkO 5.4) and the own bidding step behind it
/// (#889). Stated from the result, so it is not a ranked gap: a bid that was
/// sound before the Skat is named without counting as a mistake.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OverbidReview {
    /// The bid the game had to reach.
    pub bid: u16,
    /// The game played.
    pub game: GameType,
    /// What it was worth.
    pub value: u16,
    /// Played without picking up the Skat.
    pub hand: bool,
    /// The bidding step, if an own one was compared: the first above the
    /// hand's limit, otherwise the last.
    pub step: Option<BidStep>,
}

/// One own bidding step and what the hand carried then.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BidStep {
    /// Actions applied before it: its position in the recording.
    pub actions: usize,
    /// The bid value the step committed to.
    pub value: u16,
    /// Highest bid the hand carried (0: none).
    pub limit: u16,
    /// The game that limit is for.
    pub game: GameType,
}

impl OverbidReview {
    /// The review of `result` if the player at `seat` lost as überreizt, with
    /// the step chosen from `steps`, the own bidding steps in game order.
    pub(crate) fn of(
        result: &GameResult,
        seat: Seat,
        steps: impl Iterator<Item = BidStep>,
    ) -> Option<OverbidReview> {
        let outcome = &result.outcome;
        if !result.ueberreizt || outcome.declarer != seat {
            return None;
        }
        let mut last = None;
        let over = steps
            .inspect(|&s| last = Some(s))
            .find(|s| s.value > s.limit);
        Some(OverbidReview {
            bid: outcome.bid,
            game: outcome.contract.game,
            value: result.game_value,
            hand: outcome.contract.hand,
            step: over.or(last),
        })
    }
}

/// The review of one finished game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostGameReview {
    /// Up to [`MAX_POST_GAME_ITEMS`] decisions, costliest first; empty when
    /// there is no clear mistake.
    pub items: Vec<PostGameItem>,
    /// Own decisions compared with enough evidence to judge the gap.
    pub analysed: u32,
    /// Compared decisions with a clear gap (listed or not).
    pub clear: u32,
    /// Set when the player lost the game as überreizt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overbid: Option<OverbidReview>,
}

impl PostGameReview {
    /// Ranks `clear` gaps by cost (ties in game order) and keeps the top ones.
    /// The steps of one auction are one decision: only the costliest bid,
    /// hold or pass is listed (#884).
    pub(crate) fn select(mut clear: Vec<PostGameItem>, analysed: u32) -> PostGameReview {
        let count = clear.len() as u32;
        clear.sort_by(|a, b| b.cost.total_cmp(&a.cost).then(a.actions.cmp(&b.actions)));
        let mut bid_listed = false;
        clear.retain(|item| {
            !matches!(
                item.context.action,
                Action::Bid(_) | Action::Hold | Action::Pass
            ) || !std::mem::replace(&mut bid_listed, true)
        });
        clear.truncate(MAX_POST_GAME_ITEMS);
        for item in &mut clear {
            item.theme = item.drill();
        }
        PostGameReview {
            items: clear,
            analysed,
            clear: count,
            overbid: None,
        }
    }
}

/// One stored labelled moment of a finished game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostGameMoment {
    /// Position in the game's recording.
    pub actions: u32,
    /// Detector id.
    pub detector: String,
    /// Sampled cost in tenths of a point (rounded).
    pub cost_tenths: u32,
    /// Whether the learner declared or defended the game; none before the
    /// game was played (bidding, Hand, declaration).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<MomentRole>,
}

/// The learner's role in the game of a labelled moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MomentRole {
    /// The learner was the declarer (Alleinspieler).
    Declarer,
    /// The learner defended.
    Defender,
}

impl MomentRole {
    /// The role at a decision with `declarer` known; none while unknown.
    pub fn of(declarer: Option<crate::PlayerId>) -> Option<MomentRole> {
        declarer.map(|d| {
            if d == crate::PlayerId::HUMAN {
                MomentRole::Declarer
            } else {
                MomentRole::Defender
            }
        })
    }
}

/// The labelled moments of one game, keyed by its recording fingerprint so
/// storing the same game again changes nothing (#735).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostGameRecord {
    /// Fingerprint of the game's recording.
    pub recording: u64,
    /// The listed moments, costliest first.
    pub moments: Vec<PostGameMoment>,
    /// Own decisions clearly wrong for the series standings (#796), in game
    /// order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub series: Vec<crate::SeriesDecision>,
}

impl PostGameRecord {
    /// The record of `recording` with `moments`; `None` if there are none or
    /// more than [`MAX_POST_GAME_ITEMS`] (tests and fixtures).
    pub fn new(
        recording: &crate::GameRecording,
        moments: Vec<PostGameMoment>,
    ) -> Option<PostGameRecord> {
        (!moments.is_empty() && moments.len() <= MAX_POST_GAME_ITEMS).then(|| PostGameRecord {
            recording: crate::strategic::recording_fingerprint(recording),
            moments,
            series: Vec::new(),
        })
    }

    pub(crate) fn of(
        recording: u64,
        review: &PostGameReview,
        series: Vec<crate::SeriesDecision>,
    ) -> Option<PostGameRecord> {
        (!review.items.is_empty() || !series.is_empty()).then(|| PostGameRecord {
            recording,
            series: series.into_iter().take(MAX_SERIES_DECISIONS).collect(),
            moments: review
                .items
                .iter()
                .map(|i| PostGameMoment {
                    actions: i.actions as u32,
                    detector: i.detector.clone(),
                    cost_tenths: (i.cost * 10.0).round().max(0.0) as u32,
                    role: MomentRole::of(i.context.declarer),
                })
                .collect(),
        })
    }
}

impl crate::LearningHistory {
    /// The stored post-game moments in game order.
    pub fn post_game_records(&self) -> &[PostGameRecord] {
        &self.post_game
    }

    /// Stores one game's moments; idempotent per recording. Returns whether
    /// anything changed.
    pub fn record_post_game(
        &mut self,
        record: &PostGameRecord,
    ) -> Result<bool, crate::LearningError> {
        if record.moments.len() > MAX_POST_GAME_ITEMS {
            return Err(crate::LearningError::InvalidProvenance);
        }
        if self
            .post_game
            .iter()
            .any(|r| r.recording == record.recording)
        {
            return Ok(false);
        }
        if self.total_stored() + 1 > crate::MAX_LEARNING_EVENTS {
            self.refused = true;
            return Err(crate::LearningError::Full);
        }
        self.post_game.push(record.clone());
        Ok(true)
    }

    /// Removes the review moments of deleted games (#869). Returns whether
    /// anything changed.
    pub fn forget_post_game(&mut self, recordings: &[u64]) -> bool {
        let before = self.post_game.len();
        self.post_game
            .retain(|r| !recordings.contains(&r.recording));
        self.post_game.len() != before
    }

    pub(crate) fn validate_post_game(&self) -> Result<(), crate::LearningError> {
        if self.total_stored() > crate::MAX_LEARNING_EVENTS {
            return Err(crate::LearningError::TooLarge);
        }
        let mut seen = std::collections::HashSet::new();
        for r in &self.post_game {
            if r.moments.len() > MAX_POST_GAME_ITEMS
                || r.series.len() > MAX_SERIES_DECISIONS
                || !seen.insert(r.recording)
            {
                return Err(crate::LearningError::InvalidProvenance);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::PlayerId;
    use skat_core::{Action, KontraLevel, Phase, Seat};

    fn item(actions: usize, cost: f64) -> PostGameItem {
        let card = Card::from_index(0).unwrap();
        PostGameItem {
            actions,
            context: DecisionContext {
                game_number: 1,
                actions: actions as u32,
                dealer: PlayerId::HUMAN,
                seats: [Seat::Vorhand, Seat::Mittelhand, Seat::Hinterhand],
                phase: Phase::Spiel,
                hand: vec![card],
                hand_sizes: [10; 3],
                bidding: Vec::new(),
                bid: 18,
                declarer: None,
                hand_game: None,
                contract: None,
                kontra: KontraLevel::None,
                own_skat: None,
                declarer_cards: None,
                tricks: Vec::new(),
                current_trick: Vec::new(),
                action: Action::Play(card),
            },
            better: Some(card),
            discard: None,
            alternative: None,
            bid_reason: None,
            facts: None,
            advice: None,
            reason: None,
            reading: None,
            null: None,
            detector: DETECTOR_GAP.to_owned(),
            cost,
            theme: None,
        }
    }

    #[test]
    fn one_auction_lists_one_bidding_step() {
        let step = |actions, cost, action| {
            let mut i = item(actions, cost);
            i.context.phase = Phase::Reizen;
            i.context.action = action;
            i
        };
        let review = PostGameReview::select(
            vec![
                step(3, 200.0, Action::Hold),
                step(5, 220.0, Action::Hold),
                step(7, 210.0, Action::Pass),
                item(20, 30.0),
                item(24, 20.0),
            ],
            9,
        );
        let listed: Vec<_> = review.items.iter().map(|i| i.actions).collect();
        assert_eq!(listed, [5, 20, 24]);
        assert_eq!(review.clear, 5);
    }

    #[test]
    fn keeps_the_three_costliest_and_orders_ties_by_game_order() {
        let review = PostGameReview::select(
            vec![item(9, 12.0), item(3, 30.0), item(5, 12.0), item(7, 20.0)],
            7,
        );
        let order: Vec<_> = review.items.iter().map(|i| i.actions).collect();
        assert_eq!(order, [3, 7, 5]);
        assert_eq!((review.analysed, review.clear), (7, 4));
        let none = PostGameReview::select(Vec::new(), 5);
        assert!(none.items.is_empty() && none.clear == 0);
        assert!(PostGameRecord::of(1, &none, Vec::new()).is_none());
    }

    #[test]
    fn moments_are_stored_once_per_game_with_their_detector() {
        let review = PostGameReview::select(vec![item(3, 30.04), item(7, 20.0)], 4);
        let record = PostGameRecord::of(42, &review, Vec::new()).unwrap();
        assert_eq!(record.moments[0].cost_tenths, 300);
        assert_eq!(record.moments[1].detector, DETECTOR_GAP);
        let mut history = crate::LearningHistory::new();
        assert_eq!(history.record_post_game(&record), Ok(true));
        assert_eq!(history.record_post_game(&record), Ok(false));
        let json = serde_json::to_string(&history).unwrap();
        let mut back: crate::LearningHistory = serde_json::from_str(&json).unwrap();
        back.validate().unwrap();
        assert_eq!(back.post_game_records(), history.post_game_records());
    }
}

#[cfg(test)]
mod overbid_tests {
    use super::*;
    use skat_core::{Announcement, Contract, GameOutcome, KontraLevel, Spitzen, settle};

    fn result(bid: u16) -> GameResult {
        settle(&GameOutcome {
            declarer: Seat::Vorhand,
            contract: Contract::new(Announcement::plain(GameType::Farbe(Suit::Herz)), false),
            bid,
            spitzen: Some(Spitzen {
                mit: true,
                count: 1,
            }),
            declarer_augen: 70,
            declarer_tricks: 6,
            tricks_played: 10,
            kontra: KontraLevel::None,
        })
    }

    fn step(actions: usize, value: u16, limit: u16) -> BidStep {
        BidStep {
            actions,
            value,
            limit,
            game: GameType::Grand,
        }
    }

    fn named(steps: &[BidStep]) -> Option<BidStep> {
        OverbidReview::of(&result(36), Seat::Vorhand, steps.iter().copied())
            .expect("overbid")
            .step
    }

    #[test]
    fn the_first_step_above_the_limit_is_named_else_the_committing_one() {
        let over = [step(1, 18, 27), step(3, 30, 27), step(5, 36, 27)];
        assert_eq!(named(&over), Some(over[1]));
        let within = [step(1, 18, 48), step(3, 36, 48)];
        assert_eq!(named(&within), Some(within[1]));
        assert_eq!(named(&[]), None);
    }

    #[test]
    fn only_the_players_own_overbid_loss_is_reviewed() {
        let review =
            |bid, seat| OverbidReview::of(&result(bid), seat, std::iter::empty::<BidStep>());
        assert_eq!(
            review(36, Seat::Vorhand).map(|o| (o.bid, o.value, o.hand)),
            Some((36, 20, false))
        );
        assert_eq!(review(36, Seat::Mittelhand), None);
        assert_eq!(review(20, Seat::Vorhand), None);
    }
}
