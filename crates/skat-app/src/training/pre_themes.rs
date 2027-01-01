// SPDX-License-Identifier: EUPL-1.2

//! Pre-play theme drills (#797). Five themes a strong player thinks in before
//! the first card: how high to bid ("Reizen nach Blattwert"), Hand or pickup,
//! Drücken, which game ("Null") and Kontra. Each drill is a short series of
//! real decisions answered like the coach: the learner names a bid limit,
//! Hand or the Skat, two discard cards, a game or Kontra; afterwards the
//! better answer, the deciding cards and one reason are shown.
//!
//! A position is a permitted view with the answer the shared pre-play analysis
//! preferred (`skat_analysis::hand_plan`, the discard ranking of `skat_coach`
//! and the Kontra split). Nothing here is a separate evaluator: the analysis
//! runs when a position is *generated* (offline table, [`scan_pre_deal`]) or
//! when the learner's own game is reviewed, never while the drill is shown, so
//! every answer appears instantly.
//!
//! The learner's own clear gaps of the post-game review (#760, #754) come
//! first; seeded generated positions fill the drill. Answers are stored as
//! [`MistakeEntry`] rows tagged with the theme and count what matched the
//! coach, never mastery.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use skat_ai::BaselineOpponent;
use skat_analysis::Budget;
use skat_analysis::discard_advice::DiscardReason;
use skat_analysis::hand_plan::{PlanStatus, evaluate_bidding};
use skat_coach::kontra::{self, KontraConfidence, KontraReason};
use skat_coach::{MARGIN_SE, WEAK_POINTS, advise};
use skat_core::{
    Action, Card, CardSet, Game, GameType, Phase, PlayerView, Rank, RuleConfig, Seat, Suit,
};

use super::{MistakeAction, MistakeEntry, TableRow};
use crate::learning::{AttemptId, AttemptKind, LearningError, LearningHistory};

/// Positions of one drill.
pub const PRE_DRILL_POSITIONS: usize = 6;
/// Most own moments in one drill; the rest is generated.
pub const MAX_OWN_PRE_POSITIONS: usize = 4;
/// Most stored own pre-play moments; the oldest are dropped first.
pub const MAX_STORED_PRE: usize = 40;
/// Analysis work of one generated position.
const BUDGET: Budget = Budget {
    samples: 32,
    nodes_per_task: 20_000_000,
};

/// In the Null theme a hand whose better game is a trump game still poses a
/// Null choice if Null wins at least this share (percent) of the trial deals,
/// or if the hand looks like Null ([`NULL_LOOK_LOW_CARDS`]).
pub const NULL_CANDIDATE_PERCENT: u8 = 30;
/// Sevens, eights and nines from which a ten-card hand looks like Null.
pub const NULL_LOOK_LOW_CARDS: usize = 5;
/// The bid values a limit is named in, lowest first: `0` ("pass") and every
/// Reizwert of the rules.
pub fn bid_ladder() -> &'static [u16] {
    static LADDER: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    LADDER.get_or_init(|| std::iter::once(0).chain(skat_core::reizwerte()).collect())
}

/// A pre-play theme in a strong player's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PreTheme {
    /// "Reizen nach Blattwert": how high does this hand bid?
    BidLimit,
    /// "Hand oder aufnehmen".
    HandOrSkat,
    /// "Drücken": which two cards go into the Skat?
    Discard,
    /// "Null": which game does this hand play (Null or a trump game)?
    Null,
    /// "Kontra": say it or not?
    Kontra,
}

impl PreTheme {
    /// All themes in catalogue order.
    pub const ALL: [PreTheme; 5] = [
        PreTheme::BidLimit,
        PreTheme::HandOrSkat,
        PreTheme::Discard,
        PreTheme::Null,
        PreTheme::Kontra,
    ];

    /// Stable lower-case id (translation keys, wire commands).
    pub const fn id(self) -> &'static str {
        match self {
            PreTheme::BidLimit => "bid-limit",
            PreTheme::HandOrSkat => "hand-or-skat",
            PreTheme::Discard => "discard",
            PreTheme::Null => "null",
            PreTheme::Kontra => "kontra",
        }
    }

    /// The theme with this id.
    pub fn of_id(id: &str) -> Option<PreTheme> {
        Self::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// An answer to a pre-play question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PreAnswer {
    /// The highest bid; `0` passes.
    Limit(u16),
    /// Hand (`true`) or pick up the Skat (`false`).
    Hand(bool),
    /// The two cards for the Skat.
    Discard(CardSet),
    /// The game.
    Game(GameType),
    /// Say Kontra (or Re).
    Kontra(bool),
}

impl PreAnswer {
    /// The answer fits the theme's question and, for a card pair, the cards.
    fn fits(self, theme: PreTheme, view: &PlayerView) -> bool {
        match (theme, self) {
            (PreTheme::BidLimit, PreAnswer::Limit(l)) => bid_ladder().contains(&l),
            (PreTheme::HandOrSkat, PreAnswer::Hand(_))
            | (PreTheme::Null, PreAnswer::Game(_))
            | (PreTheme::Kontra, PreAnswer::Kontra(_)) => true,
            (PreTheme::Discard, PreAnswer::Discard(pair)) => {
                pair.len() == 2 && (pair & view.hand) == pair
            }
            _ => false,
        }
    }
}

fn is_default(facts: &skat_coach::bidding::HandFacts) -> bool {
    *facts == Default::default()
}

/// Why the better answer is better, as plain data the frontend words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreReason {
    /// The hand reaches `limit` as `game` (Null cards and losers decide).
    Limit {
        /// The game the hand plays best.
        game: GameType,
        /// The advised highest bid (`0`: pass).
        limit: u16,
        /// Sampled win chance in percent.
        win_percent: u8,
        /// Pass: no game is worth bidding for.
        weak: bool,
        /// The own cards the reason counts.
        #[serde(default, skip_serializing_if = "is_default")]
        facts: skat_coach::bidding::HandFacts,
    },
    /// Hand or Skat: the win chances of the two modes.
    Hand {
        /// The game.
        game: GameType,
        /// Win chance in percent as Hand.
        hand_percent: u8,
        /// Win chance in percent with the Skat.
        pickup_percent: u8,
    },
    /// The pair's facts.
    Discard {
        /// The game announced after the pair.
        game: GameType,
        /// Exact features of the pair.
        reasons: Vec<DiscardReason>,
    },
    /// The game and its win chance, with the strongest other game.
    Game {
        /// The better game.
        game: GameType,
        /// Its sampled win chance in percent.
        win_percent: u8,
        /// The runner-up game and its win chance, if any.
        other: Option<(GameType, u8)>,
    },
    /// The Kontra reading.
    Kontra {
        /// Saying it is better.
        say: bool,
        /// The learner is the declarer (the call is Re).
        declarer: bool,
        /// Share of trial deals the declarer wins, in percent.
        declarer_percent: u8,
        /// How the share reads.
        reading: KontraReason,
    },
}

/// The theme a pre-play detector id belongs to; `None` for card detectors.
pub fn pre_theme_of_detector(detector: &str) -> Option<PreTheme> {
    use crate::pre_play::{
        DETECTOR_BID_OVER_LIMIT, DETECTOR_BID_PASSED, DETECTOR_DECLARATION_GAME,
        DETECTOR_HAND_MISSED, DETECTOR_HAND_UNNEEDED,
    };
    match detector {
        DETECTOR_BID_OVER_LIMIT | DETECTOR_BID_PASSED => Some(PreTheme::BidLimit),
        DETECTOR_HAND_MISSED | DETECTOR_HAND_UNNEEDED => Some(PreTheme::HandOrSkat),
        DETECTOR_DECLARATION_GAME => Some(PreTheme::Null),
        d if d.starts_with("discard-") => Some(PreTheme::Discard),
        _ => None,
    }
}

/// A stored or generated pre-play position with its coach answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreMoment {
    /// Deterministic fingerprint of theme, view and better answer.
    pub id: u64,
    /// The theme.
    pub theme: PreTheme,
    /// The decision-maker's permitted view.
    pub view: PlayerView,
    /// The learner's answer of the original game; none for generated ones.
    pub chosen: Option<PreAnswer>,
    /// The better answer.
    pub better: PreAnswer,
    /// Other answers the analysis rates as good as the better one.
    pub close: Vec<PreAnswer>,
    /// The cards the reason rests on, from the own hand.
    pub deciding: Vec<Card>,
    /// The reason.
    pub reason: PreReason,
}

fn fingerprint(theme: PreTheme, view: &PlayerView, better: PreAnswer) -> u64 {
    let bytes = serde_json::to_vec(&(theme, view, better)).unwrap_or_default();
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
    })
}

impl PreMoment {
    /// The moment, or `None` unless the answers fit the theme's question.
    pub fn new(
        theme: PreTheme,
        view: &PlayerView,
        chosen: Option<PreAnswer>,
        better: PreAnswer,
        close: Vec<PreAnswer>,
        deciding: Vec<Card>,
        reason: PreReason,
    ) -> Option<PreMoment> {
        let moment = PreMoment {
            id: fingerprint(theme, view, better),
            theme,
            view: view.clone(),
            chosen,
            better,
            close,
            deciding,
            reason,
        };
        moment.consistent().then_some(moment)
    }

    pub(crate) fn consistent(&self) -> bool {
        let fits = |a: PreAnswer| a.fits(self.theme, &self.view);
        let phase = match self.theme {
            PreTheme::BidLimit => self.view.phase == Phase::Reizen,
            PreTheme::HandOrSkat => self.view.phase == Phase::SkatAufnahme,
            PreTheme::Discard => self.view.phase == Phase::Druecken,
            PreTheme::Null => matches!(self.view.phase, Phase::Reizen | Phase::Ansage),
            PreTheme::Kontra => self.view.phase == Phase::Spiel,
        };
        phase
            && fits(self.better)
            && self.chosen.is_none_or(|c| fits(c) && c != self.better)
            && self.close.iter().all(|c| fits(*c) && *c != self.better)
            && self.deciding.iter().all(|c| self.view.hand.contains(*c))
            && self.id == fingerprint(self.theme, &self.view, self.better)
    }

    /// The answers the learner may choose from, in display order.
    pub fn options(&self) -> Vec<PreAnswer> {
        match self.theme {
            PreTheme::BidLimit => bid_ladder().iter().map(|&l| PreAnswer::Limit(l)).collect(),
            PreTheme::HandOrSkat => vec![PreAnswer::Hand(true), PreAnswer::Hand(false)],
            PreTheme::Discard => Vec::new(),
            PreTheme::Null => games().into_iter().map(PreAnswer::Game).collect(),
            PreTheme::Kontra => vec![PreAnswer::Kontra(true), PreAnswer::Kontra(false)],
        }
    }
}

/// The games a hand can play, in display order.
fn games() -> Vec<GameType> {
    let mut games: Vec<GameType> = Suit::ALL.iter().map(|&s| GameType::Farbe(s)).collect();
    games.push(GameType::Grand);
    games.push(GameType::Null);
    games
}

/// The ladder value at or below `limit` (anything under 18 passes).
fn snap(limit: u16) -> u16 {
    bid_ladder()
        .iter()
        .rev()
        .copied()
        .find(|&v| v <= limit)
        .unwrap_or(0)
}

fn ladder_index(limit: u16) -> usize {
    bid_ladder().iter().position(|&v| v == limit).unwrap_or(0)
}

/// Up to three cards of `set`, highest first.
fn some(set: CardSet) -> Vec<Card> {
    set.iter().take(3).collect()
}

fn clear(cost: f64, margin: f64) -> bool {
    cost >= WEAK_POINTS && cost > margin
}

fn margin(a: f64, b: f64) -> f64 {
    MARGIN_SE * (a * a + b * b).sqrt()
}

// ---------------------------------------------------------------------------
// Moments from the shared advice
// ---------------------------------------------------------------------------

/// The bid-limit moment of a bidding view, from its advice. `chosen` is the
/// learner's own limit, if this is their game.
pub(crate) fn limit_moment(
    view: &PlayerView,
    advice: &skat_coach::bidding::BiddingAdvice,
    chosen_limit: Option<u16>,
) -> Option<PreMoment> {
    let limit = advice.limit;
    let i = ladder_index(limit);
    let near = |j: Option<usize>| {
        j.and_then(|j| bid_ladder().get(j))
            .map(|&l| PreAnswer::Limit(l))
    };
    PreMoment::new(
        PreTheme::BidLimit,
        view,
        chosen_limit.map(|l| PreAnswer::Limit(snap(l))),
        PreAnswer::Limit(limit),
        [near(i.checked_sub(1)), near(Some(i + 1))]
            .into_iter()
            .flatten()
            .collect(),
        if advice.losers.is_empty() {
            some(advice.standing)
        } else {
            some(advice.losers)
        },
        PreReason::Limit {
            game: advice.game,
            limit,
            win_percent: advice.win_percent,
            weak: advice.weak,
            facts: advice.facts,
        },
    )
}

/// The Null-or-trump-game moment of a bidding view: only when the choice
/// involves Null (it is the better game, or a serious alternative that is
/// clearly worse) and the best game is clear.
fn null_moment(
    view: &PlayerView,
    advice: &skat_coach::bidding::BiddingAdvice,
    plan: &skat_analysis::hand_plan::HandPlan,
    rec: &skat_analysis::hand_plan::Recommendation,
) -> Option<PreMoment> {
    if rec.close || advice.weak {
        return None;
    }
    // The strongest other side of the choice: Null against the best trump game.
    let (other, estimate) = plan
        .ranked()
        .into_iter()
        .find(|(g, _)| (*g == GameType::Null) != (advice.game == GameType::Null))?;
    let other_percent = (estimate.win_chance * 100.0).round().clamp(0.0, 100.0) as u8;
    let low = view
        .hand
        .iter()
        .filter(|c| matches!(c.rank(), Rank::Sieben | Rank::Acht | Rank::Neun))
        .count();
    if advice.game != GameType::Null
        && other_percent < NULL_CANDIDATE_PERCENT
        && low < NULL_LOOK_LOW_CARDS
    {
        return None;
    }
    PreMoment::new(
        PreTheme::Null,
        view,
        None,
        PreAnswer::Game(advice.game),
        Vec::new(),
        if advice.losers.is_empty() {
            some(advice.standing)
        } else {
            some(advice.losers)
        },
        PreReason::Game {
            game: advice.game,
            win_percent: advice.win_percent,
            other: Some((other, other_percent)),
        },
    )
}

/// The Hand-or-Skat moment of a pickup decision view.
pub(crate) fn hand_moment(
    view: &PlayerView,
    advice: &skat_coach::bidding::BiddingAdvice,
    chosen_hand: Option<bool>,
) -> Option<PreMoment> {
    let other = advice.other_mode_percent.unwrap_or(advice.win_percent);
    let (hand_percent, pickup_percent) = if advice.hand {
        (advice.win_percent, other)
    } else {
        (other, advice.win_percent)
    };
    PreMoment::new(
        PreTheme::HandOrSkat,
        view,
        chosen_hand.map(PreAnswer::Hand),
        PreAnswer::Hand(advice.hand),
        Vec::new(),
        if advice.losers.is_empty() {
            some(advice.standing)
        } else {
            some(advice.losers)
        },
        PreReason::Hand {
            game: advice.game,
            hand_percent,
            pickup_percent,
        },
    )
}

/// The discard moment of a Drücken view from the finished discard advice.
/// `None` unless the best pair is clearly better than some pair and at most
/// three pairs are as good as it (otherwise the question is not clear).
pub(crate) fn discard_moment(
    view: &PlayerView,
    advice: &skat_coach::DiscardAdvice,
    chosen: Option<CardSet>,
) -> Option<PreMoment> {
    if advice.best.effective_samples < 20.0 {
        return None;
    }
    let best = advice.best.cards;
    let mut close = Vec::new();
    let mut worse = 0;
    for ((pair, mean), (_, pair_margin)) in advice.pairs.iter().zip(&advice.pair_margins) {
        if *pair == best {
            continue;
        }
        let cost = advice.best.mean - mean;
        match pair_margin {
            Some(m) if clear(cost, *m) => worse += 1,
            _ => close.push(PreAnswer::Discard(*pair)),
        }
    }
    if worse == 0 || close.len() > 3 {
        return None;
    }
    PreMoment::new(
        PreTheme::Discard,
        view,
        chosen.map(PreAnswer::Discard),
        PreAnswer::Discard(best),
        close,
        best.iter().collect(),
        PreReason::Discard {
            game: advice.best.game,
            reasons: advice.best.reasons.clone(),
        },
    )
}

/// The Kontra moment of a Kontra or Re decision from its advice; only a clear
/// advised call counts.
pub(crate) fn kontra_moment(
    view: &PlayerView,
    advice: &skat_coach::kontra::KontraAdvice,
    chosen: Option<bool>,
) -> Option<PreMoment> {
    if advice.confidence != KontraConfidence::Clear {
        return None;
    }
    let c = &advice.cards;
    let deciding: Vec<Card> = [&c.null, &c.trumpf, &c.heavy, &c.strongest]
        .into_iter()
        .find(|v| !v.is_empty())
        .map(|v| v.iter().copied().take(3).collect())
        .unwrap_or_default();
    PreMoment::new(
        PreTheme::Kontra,
        view,
        chosen.map(PreAnswer::Kontra),
        PreAnswer::Kontra(advice.say),
        Vec::new(),
        deciding,
        PreReason::Kontra {
            say: advice.say,
            declarer: advice.declarer,
            declarer_percent: advice.declarer_percent,
            reading: advice.reason,
        },
    )
}

/// The moment of a listed post-game bidding, Hand or declaration item (#760)
/// from the advice behind it and the view it was decided from.
pub(crate) fn post_game_moment(
    item: &crate::PostGameItem,
    advice: &crate::PrePlayAdvice,
    view: &PlayerView,
) -> Option<PreMoment> {
    let theme = pre_theme_of_detector(&item.detector)?;
    let action = item.context.action;
    match (theme, advice) {
        (PreTheme::BidLimit, crate::PrePlayAdvice::Bidding(a)) => {
            let reached = match action {
                Action::Bid(v) => v,
                Action::Hold | Action::Pass => item.context.bid,
                _ => return None,
            };
            limit_moment(view, a, Some(reached))
        }
        (PreTheme::HandOrSkat, crate::PrePlayAdvice::Bidding(a)) => {
            hand_moment(view, a, Some(action == Action::Hand))
        }
        (PreTheme::Null, crate::PrePlayAdvice::Declaration(d)) => {
            let Action::Announce(chosen) = action else {
                return None;
            };
            PreMoment::new(
                PreTheme::Null,
                view,
                Some(PreAnswer::Game(chosen.game)),
                PreAnswer::Game(d.announcement.game),
                Vec::new(),
                some(d.losers),
                PreReason::Game {
                    game: d.announcement.game,
                    win_percent: d.win_percent,
                    other: d.other.map(|o| (o.announcement.game, o.win_percent)),
                },
            )
        }
        _ => None,
    }
}

/// The moment of a Kontra or Re decision with a clear gap, from the debrief.
pub(crate) fn kontra_moment_of_debrief(
    view: &PlayerView,
    d: &skat_coach::kontra::KontraDebrief,
) -> Option<PreMoment> {
    let c = kontra::cards_of(view);
    let deciding: Vec<Card> = [&c.null, &c.trumpf, &c.heavy, &c.strongest]
        .into_iter()
        .find(|v| !v.is_empty())
        .map(|v| v.iter().copied().take(3).collect())
        .unwrap_or_default();
    PreMoment::new(
        PreTheme::Kontra,
        view,
        Some(PreAnswer::Kontra(!d.better_say)),
        PreAnswer::Kontra(d.better_say),
        Vec::new(),
        deciding,
        PreReason::Kontra {
            say: d.better_say,
            declarer: d.declarer,
            declarer_percent: d.declarer_percent,
            reading: d.reason,
        },
    )
}

// ---------------------------------------------------------------------------
// Generated positions (offline table)
// ---------------------------------------------------------------------------

/// The action of the deterministic playout (the baseline).
fn playout(view: &PlayerView) -> Option<Action> {
    BaselineOpponent.decide(view)
}

/// The playout of a table entry: the baseline, except that with `kontra_said`
/// a defender says Kontra as soon as it is legal (the baseline rarely does,
/// so Re decisions would hardly occur).
fn step_action(view: &PlayerView, kontra_said: bool) -> Option<Action> {
    if kontra_said && view.legal_actions.contains(&Action::Kontra) {
        Some(Action::Kontra)
    } else {
        playout(view)
    }
}

fn rules(theme: PreTheme) -> RuleConfig {
    RuleConfig {
        kontra_re: theme == PreTheme::Kontra,
    }
}

/// A generated position found offline: the view of the seat to move after
/// `step` playout actions of `deal`, with the answer of the shared analysis.
/// The table (`pre_theme_table.json`) is produced by
/// `cargo run --release -p skat-app --example pre_theme_table`; opening an
/// entry replays the deal and needs no analysis, and a test re-derives
/// sampled entries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreEntry {
    /// The theme.
    pub theme: PreTheme,
    /// The deal seed.
    pub deal: u64,
    /// Actions applied before the position.
    pub step: u16,
    /// A defender of the playout said Kontra (the position asks for Re).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kontra_said: bool,
    /// The seat the view is of (Reizen positions are offered per seat).
    pub seat: Seat,
    /// The better answer.
    pub better: PreAnswer,
    /// Other answers as good as the better one.
    pub close: Vec<PreAnswer>,
    /// The cards the reason rests on.
    pub deciding: Vec<Card>,
    /// The reason.
    pub reason: PreReason,
}

impl PreEntry {
    /// The entry's view, replayed from its deal; `None` if it no longer fits
    /// the rules or the baseline.
    pub fn view(&self) -> Option<PlayerView> {
        let mut game = Game::new(self.deal, rules(self.theme));
        for _ in 0..self.step {
            let view = game.view(game.current_seat()?);
            game.apply(step_action(&view, self.kontra_said)?).ok()?;
        }
        Some(game.view(self.seat))
    }

    /// The entry's position.
    pub fn open(&self) -> Option<PreMoment> {
        let view = self.view()?;
        PreMoment::new(
            self.theme,
            &view,
            None,
            self.better,
            self.close.clone(),
            self.deciding.clone(),
            self.reason.clone(),
        )
    }

    fn of(moment: PreMoment, deal: u64, step: u16, kontra_said: bool) -> PreEntry {
        PreEntry {
            theme: moment.theme,
            deal,
            step,
            kontra_said,
            seat: moment.view.seat,
            better: moment.better,
            close: moment.close,
            deciding: moment.deciding,
            reason: moment.reason,
        }
    }
}

/// The entries of `deal` for `themes`: every pre-play decision of every seat
/// is analysed with the shared analysis and kept when its answer is clear.
/// Slow (seconds to minutes); offline use.
pub fn scan_pre_deal(deal: u64, themes: &[PreTheme]) -> Vec<PreEntry> {
    let mut found = Vec::new();
    // (Kontra/Re on, a defender says Kontra).
    for (kontra, kontra_said) in [(false, false), (true, false), (true, true)] {
        let wanted: Vec<PreTheme> = themes
            .iter()
            .copied()
            .filter(|t| (*t == PreTheme::Kontra) == kontra)
            .collect();
        if wanted.is_empty() {
            continue;
        }
        let mut game = Game::new(deal, RuleConfig { kontra_re: kontra });
        let mut seen_reizen = HashSet::new();
        let mut step = 0u16;
        while let Some(seat) = game.current_seat() {
            let view = game.view(seat);
            for moment in moments_of(&view, deal, &wanted, &mut seen_reizen) {
                // The forced playout only adds the declarer's Re decisions.
                if !kontra_said || view.declarer == Some(view.seat) {
                    found.push(PreEntry::of(moment, deal, step, kontra_said));
                }
            }
            let Some(action) = step_action(&view, kontra_said) else {
                break;
            };
            if game.apply(action).is_err() {
                break;
            }
            step += 1;
        }
    }
    found
}

pub(crate) fn moments_of(
    view: &PlayerView,
    seed: u64,
    themes: &[PreTheme],
    seen_reizen: &mut HashSet<Seat>,
) -> Vec<PreMoment> {
    let mut found = Vec::new();
    match view.phase {
        Phase::Reizen if view.declarer.is_none() && seen_reizen.insert(view.seat) => {
            if !themes.contains(&PreTheme::BidLimit) && !themes.contains(&PreTheme::Null) {
                return found;
            }
            let Ok(plan) = evaluate_bidding(view, None) else {
                return found;
            };
            let Some(rec) = plan.recommendation() else {
                return found;
            };
            if plan.status != PlanStatus::Complete {
                return found;
            }
            let Some(advice) = skat_coach::bidding::advise(&plan) else {
                return found;
            };
            if themes.contains(&PreTheme::BidLimit) {
                found.extend(limit_moment(view, &advice, None));
            }
            if themes.contains(&PreTheme::Null) {
                found.extend(null_moment(view, &advice, &plan, &rec));
            }
        }
        Phase::SkatAufnahme
            if themes.contains(&PreTheme::HandOrSkat)
                && view.declarer == Some(view.seat)
                && view.hand.len() == 10 =>
        {
            let Ok(plan) = evaluate_bidding(view, None) else {
                return found;
            };
            if plan.status != PlanStatus::Complete {
                return found;
            }
            if let Some(advice) = skat_coach::bidding::advise_pickup(&plan, view.bid, None)
                && let Some(rec) = plan
                    .reached
                    .iter()
                    .find(|o| o.game == advice.game && o.hand == advice.hand)
                && let Some(own) = plan
                    .reached
                    .iter()
                    .filter(|o| o.hand != advice.hand)
                    .max_by(|a, b| a.expected_score.total_cmp(&b.expected_score))
                && clear(
                    rec.expected_score - own.expected_score,
                    margin(rec.std_error, own.std_error),
                )
            {
                found.extend(hand_moment(view, &advice, None));
            }
        }
        Phase::Druecken
            if themes.contains(&PreTheme::Discard) && view.declarer == Some(view.seat) =>
        {
            if let Some(e) = advise(view, BUDGET, seed, None)
                && let Some(advice) = &e.discard_advice
            {
                found.extend(discard_moment(view, advice, None));
            }
        }
        Phase::Spiel if themes.contains(&PreTheme::Kontra) && kontra::is_requestable(view) => {
            if let Some(e) = advise(view, BUDGET, seed, None)
                && let Some(advice) = kontra::advise(view, &e)
            {
                found.extend(kontra_moment(view, &advice, None));
            }
        }
        _ => {}
    }
    found
}

impl TableRow for PreEntry {
    fn place(&self) -> (&'static str, u64, u16) {
        (self.theme.id(), self.deal, self.step)
    }

    fn same_kind(&self, other: &Self) -> bool {
        // A bid limit above 60 stays one, so high limits remain asked.
        let high = |e: &PreEntry| matches!(e.better, PreAnswer::Limit(l) if l > 60);
        self.theme == other.theme
            && answer_class(self) == answer_class(other)
            && high(self) == high(other)
    }

    fn is_rare(&self) -> bool {
        false
    }

    fn rederived(&self) -> Option<Self> {
        // The same walk as `scan_pre_deal`, analysing only this row's step.
        let mut game = Game::new(self.deal, rules(self.theme));
        let mut seen_reizen = HashSet::new();
        for _ in 0..self.step {
            let view = game.view(game.current_seat()?);
            if view.phase == Phase::Reizen && view.declarer.is_none() {
                seen_reizen.insert(view.seat);
            }
            game.apply(step_action(&view, self.kontra_said)?).ok()?;
        }
        let view = game.view(game.current_seat()?);
        let moment = moments_of(&view, self.deal, &[self.theme], &mut seen_reizen)
            .into_iter()
            .next()?;
        (!self.kontra_said || view.declarer == Some(view.seat))
            .then(|| PreEntry::of(moment, self.deal, self.step, self.kontra_said))
    }

    fn scan(&self, deal: u64) -> Vec<Self> {
        scan_pre_deal(deal, &[self.theme])
    }
}

/// The shipped table of generated positions.
pub fn pre_theme_table() -> &'static [PreEntry] {
    static TABLE: std::sync::OnceLock<Vec<PreEntry>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("pre_theme_table.json"))
            .expect("pre-play theme table parses")
    })
}

/// The answer class a drill of the theme must mix, so that neither the theme
/// nor the role tells the answer: for Kontra each role with both answers,
/// for "Null" both Null and a trump game. Other themes have one class.
fn answer_class(e: &PreEntry) -> (bool, bool) {
    match (e.better, &e.reason) {
        (PreAnswer::Kontra(say), PreReason::Kontra { declarer, .. }) => (*declarer, say),
        (PreAnswer::Game(game), _) => (false, game == GameType::Null),
        _ => (false, false),
    }
}

/// Scrambles `n` for a seeded, reproducible order.
fn scramble(n: u64) -> u64 {
    let mut z = n.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Up to `count` generated positions of `theme` for `seed`, none of them in
/// `taken`: the answer classes take turns (so each has its share), and the
/// drill's order is then shuffled. Deterministic in its arguments.
fn generated(theme: PreTheme, seed: u64, count: usize, taken: &HashSet<u64>) -> Vec<PreMoment> {
    let mut classes: std::collections::BTreeMap<(bool, bool), Vec<&PreEntry>> = Default::default();
    for e in pre_theme_table().iter().filter(|e| e.theme == theme) {
        classes.entry(answer_class(e)).or_default().push(e);
    }
    let classes: Vec<Vec<&PreEntry>> = classes.into_values().collect();
    let mut found: Vec<PreMoment> = Vec::new();
    let total: usize = classes.iter().map(Vec::len).sum();
    if total == 0 {
        return found;
    }
    // Every class continues where the previous drill stopped.
    let per_class = count.div_ceil(classes.len());
    let mut next: Vec<usize> = classes
        .iter()
        .map(|c| (seed.wrapping_mul(per_class as u64) % c.len() as u64) as usize)
        .collect();
    let mut tried = 0;
    let mut turn = (seed % classes.len() as u64) as usize;
    while found.len() < count && tried < total * classes.len() {
        let class = &classes[turn % classes.len()];
        let at = &mut next[turn % classes.len()];
        if let Some(p) = class[*at % class.len()].open()
            && !taken.contains(&p.id)
            && found.iter().all(|f| f.id != p.id)
        {
            found.push(p);
        }
        *at += 1;
        turn += 1;
        tried += 1;
    }
    found.sort_by_key(|m| scramble(seed ^ m.id));
    found
}

// ---------------------------------------------------------------------------
// The drill
// ---------------------------------------------------------------------------

/// Why a pre-play drill command was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreThemeError {
    /// No position could be found for the theme.
    NoPositions,
    /// The answer does not belong to the position's question.
    IllegalAnswer,
    /// The position is already settled.
    Settled,
    /// Next is only possible after the position is settled.
    NotSettled,
    /// The history refused the entry.
    Learning(LearningError),
}

/// What a settled position reveals.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PreFeedback {
    /// The better answer.
    pub better: PreAnswer,
    /// The learner's answer; none after a skip.
    pub given: Option<PreAnswer>,
    /// `given` is `better`.
    pub correct: bool,
    /// The given answer is another one the analysis rates as good as the
    /// better one (for a bid limit: the neighbouring bid value).
    pub close: bool,
    /// The cards the reason rests on.
    pub deciding: Vec<Card>,
    /// The reason.
    pub reason: PreReason,
    /// The learner's own answer of the original game (own moments only).
    pub played: Option<PreAnswer>,
    /// What the live advice words speak about: the own cards.
    pub cards: AnswerCards,
}

/// The own cards behind the sentences of an answer, read from the position's
/// permitted view; nothing is sampled.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AnswerCards {
    /// Hand and game questions: the better answer's game as a club player
    /// counts the hand. `losers` is not counted here.
    pub facts: skat_coach::bidding::HandFacts,
    /// A Null game: the cards that could be forced to take a trick.
    pub null_risk: CardSet,
    /// Kontra and Re: the own cards that decide the call.
    pub kontra: kontra::KontraCards,
}

fn answer_cards(m: &PreMoment) -> AnswerCards {
    let view = &m.view;
    let game = match &m.reason {
        PreReason::Hand { game, .. } | PreReason::Game { game, .. } => *game,
        PreReason::Kontra { .. } => {
            return AnswerCards {
                kontra: kontra::cards_of(view),
                ..AnswerCards::default()
            };
        }
        PreReason::Limit { .. } | PreReason::Discard { .. } => return AnswerCards::default(),
    };
    let count = |rank| view.hand.iter().filter(|c| c.rank() == rank).count() as u8;
    let order = game.trump_order();
    let trumps = if game == GameType::Null {
        0
    } else {
        order.into_iter().filter(|c| view.hand.contains(*c)).count() as u8
    };
    AnswerCards {
        facts: skat_coach::bidding::HandFacts {
            trumps,
            jacks: count(Rank::Bube),
            aces: count(Rank::Ass),
            losers: 0,
            leads: view.seat == Seat::Vorhand,
        },
        null_risk: if game == GameType::Null {
            skat_analysis::hand::null_risk_cards(view.hand)
        } else {
            CardSet::EMPTY
        },
        kontra: kontra::KontraCards::default(),
    }
}

/// The drill as the frontend sees it; no hint before the answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PreView {
    /// The theme of this position.
    pub theme: PreTheme,
    /// The position's permitted view.
    pub position: PlayerView,
    /// The own cards in display order.
    pub hand: Vec<Card>,
    /// The answers to choose from; none for a discard (choose two cards of
    /// the hand).
    pub options: Vec<PreAnswer>,
    /// One-based position in the drill.
    pub number: usize,
    /// Positions in the drill.
    pub count: usize,
    /// The position is one of the learner's own moments.
    pub own: bool,
    /// Present once the position is settled.
    pub feedback: Option<PreFeedback>,
}

#[derive(Clone, Debug)]
struct PreItem {
    moment: PreMoment,
    own: bool,
}

/// A running pre-play drill: one theme, or the learner's own moments of all
/// themes ("Meine Fehler").
#[derive(Clone, Debug)]
pub struct PreSession {
    items: Vec<PreItem>,
    index: usize,
    attempt: AttemptId,
    presentations: u32,
    settled: Option<PreFeedback>,
}

impl PreSession {
    /// Number of the learner's own moments a drill of `theme` (or, for
    /// `None`, the own-mistake drill) would use.
    pub fn own_available(history: &LearningHistory, theme: Option<PreTheme>) -> usize {
        own_moments(history, theme).len()
    }

    /// The seed of the next drill of `theme`: its presentations so far.
    pub fn next_seed(history: &LearningHistory, theme: PreTheme) -> u64 {
        history
            .mistake_entries()
            .iter()
            .filter(|e| e.pre == Some(theme) && e.action == MistakeAction::Presented)
            .count() as u64
            + 1
    }

    fn build(history: &LearningHistory, theme: PreTheme, seed: u64) -> Vec<PreItem> {
        let own: Vec<PreMoment> = own_moments(history, Some(theme))
            .into_iter()
            .take(MAX_OWN_PRE_POSITIONS)
            .collect();
        let taken: HashSet<u64> = own.iter().map(|m| m.id).collect();
        let mut items: Vec<PreItem> = own
            .into_iter()
            .map(|moment| PreItem { moment, own: true })
            .collect();
        let missing = PRE_DRILL_POSITIONS.saturating_sub(items.len());
        items.extend(
            generated(theme, seed, missing, &taken)
                .into_iter()
                .map(|moment| PreItem { moment, own: false }),
        );
        items
    }

    fn begin(
        history: &mut LearningHistory,
        items: Vec<PreItem>,
    ) -> Result<PreSession, PreThemeError> {
        if items.is_empty() {
            return Err(PreThemeError::NoPositions);
        }
        let mut session = PreSession {
            items,
            index: 0,
            attempt: AttemptId(0),
            presentations: 0,
            settled: None,
        };
        session.present(history).map_err(PreThemeError::Learning)?;
        Ok(session)
    }

    /// Starts a drill of `theme` with generated positions of `seed` and
    /// records the first presentation. Nothing is recorded when no position
    /// is found.
    pub fn start(
        history: &mut LearningHistory,
        theme: PreTheme,
        seed: u64,
    ) -> Result<PreSession, PreThemeError> {
        let items = Self::build(history, theme, seed);
        Self::begin(history, items)
    }

    /// Starts the drill of the learner's own pre-play moments of every theme
    /// ("Meine Fehler"), most recent first.
    pub fn start_own(history: &mut LearningHistory) -> Result<PreSession, PreThemeError> {
        let items = own_moments(history, None)
            .into_iter()
            .take(PRE_DRILL_POSITIONS + MAX_OWN_PRE_POSITIONS)
            .map(|moment| PreItem { moment, own: true })
            .collect();
        Self::begin(history, items)
    }

    fn present(&mut self, history: &mut LearningHistory) -> Result<(), LearningError> {
        let attempt = history.begin_attempt(AttemptKind::Training {
            attempt: self.presentations + 1,
        })?;
        let m = &self.items[self.index].moment;
        history.record_mistake_entry(&MistakeEntry {
            attempt,
            moment: m.id,
            action: MistakeAction::Presented,
            theme: None,
            pre: Some(m.theme),
        })?;
        self.attempt = attempt;
        self.presentations += 1;
        self.settled = None;
        Ok(())
    }

    fn settle(
        &mut self,
        history: &mut LearningHistory,
        given: Option<PreAnswer>,
    ) -> Result<(), PreThemeError> {
        if self.settled.is_some() {
            return Err(PreThemeError::Settled);
        }
        let item = &self.items[self.index];
        let m = &item.moment;
        let correct = given == Some(m.better);
        let near = |g: PreAnswer| match (g, m.better) {
            (PreAnswer::Limit(a), PreAnswer::Limit(b)) => {
                ladder_index(a).abs_diff(ladder_index(b)) == 1
            }
            _ => m.close.contains(&g),
        };
        let action = match given {
            Some(_) => MistakeAction::PreAnswer { correct },
            None => MistakeAction::Skipped,
        };
        history
            .record_mistake_entry(&MistakeEntry {
                attempt: self.attempt,
                moment: m.id,
                action,
                theme: None,
                pre: Some(m.theme),
            })
            .map_err(PreThemeError::Learning)?;
        self.settled = Some(PreFeedback {
            better: m.better,
            given,
            correct,
            close: !correct && given.is_some_and(near),
            deciding: m.deciding.clone(),
            reason: m.reason.clone(),
            played: if item.own { m.chosen } else { None },
            cards: answer_cards(m),
        });
        Ok(())
    }

    /// Answers: stored, then compared and explained.
    pub fn answer(
        &mut self,
        history: &mut LearningHistory,
        answer: PreAnswer,
    ) -> Result<(), PreThemeError> {
        if self.settled.is_some() {
            return Err(PreThemeError::Settled);
        }
        let m = &self.items[self.index].moment;
        let allowed = answer.fits(m.theme, &m.view)
            && (m.theme == PreTheme::Discard || m.options().contains(&answer));
        if !allowed {
            return Err(PreThemeError::IllegalAnswer);
        }
        self.settle(history, Some(answer))
    }

    /// Reveals the better answer without an answer.
    pub fn skip(&mut self, history: &mut LearningHistory) -> Result<(), PreThemeError> {
        self.settle(history, None)
    }

    /// The next position (cycling).
    pub fn next(&mut self, history: &mut LearningHistory) -> Result<(), PreThemeError> {
        if self.settled.is_none() {
            return Err(PreThemeError::NotSettled);
        }
        self.index = (self.index + 1) % self.items.len();
        self.present(history).map_err(PreThemeError::Learning)
    }

    /// The current position.
    pub fn view(&self) -> PreView {
        let item = &self.items[self.index];
        PreView {
            theme: item.moment.theme,
            position: item.moment.view.clone(),
            hand: crate::sort::sort_hand(
                item.moment.view.hand,
                item.moment.view.contract.map(|c| c.game),
            ),
            options: item.moment.options(),
            number: self.index + 1,
            count: self.items.len(),
            own: item.own,
            feedback: self.settled.clone(),
        }
    }
}

fn about_null(m: &PreMoment) -> bool {
    let null = PreAnswer::Game(GameType::Null);
    m.better == null || m.chosen == Some(null)
}

/// The learner's stored pre-play moments (of `theme`, or all), most recent
/// first.
fn own_moments(history: &LearningHistory, theme: Option<PreTheme>) -> Vec<PreMoment> {
    history
        .pre_moments()
        .iter()
        .rev()
        .filter(|m| theme.is_none_or(|t| m.theme == t))
        // The Null drill takes only own games that were about Null.
        .filter(|m| theme != Some(PreTheme::Null) || about_null(m))
        .cloned()
        .collect()
}

impl LearningHistory {
    /// The stored pre-play moments, oldest first.
    pub fn pre_moments(&self) -> &[PreMoment] {
        &self.pre_moments
    }

    /// Stores one own pre-play moment; idempotent per [`PreMoment::id`].
    /// Beyond [`MAX_STORED_PRE`] the oldest is dropped. Returns whether
    /// anything changed.
    pub fn record_pre_moment(&mut self, moment: &PreMoment) -> Result<bool, LearningError> {
        if !moment.consistent() {
            return Err(LearningError::InvalidProvenance);
        }
        if self.pre_moments.iter().any(|m| m.id == moment.id) {
            return Ok(false);
        }
        if self.pre_moments.len() >= MAX_STORED_PRE {
            self.pre_moments.remove(0);
        }
        if self.total_stored() >= crate::MAX_LEARNING_EVENTS {
            self.refused = true;
            return Err(LearningError::Full);
        }
        self.pre_moments.push(moment.clone());
        Ok(true)
    }

    pub(crate) fn validate_pre_moments(&self) -> Result<(), LearningError> {
        if self.pre_moments.len() > MAX_STORED_PRE {
            return Err(LearningError::TooLarge);
        }
        let mut ids = HashSet::new();
        if self
            .pre_moments
            .iter()
            .any(|m| !m.consistent() || !ids.insert(m.id))
        {
            return Err(LearningError::InvalidProvenance);
        }
        Ok(())
    }

    /// The recent answers of every pre-play theme, in catalogue order.
    pub fn pre_recent(&self) -> Vec<PreRecent> {
        PreTheme::ALL
            .into_iter()
            .map(|theme| {
                let (mut answered, mut matched) = (0u32, 0u32);
                let mut latest_first = Vec::new();
                for e in self.mistake_entries().iter().rev() {
                    if answered as usize >= super::RECENT_ANSWERS {
                        break;
                    }
                    if e.pre != Some(theme) {
                        continue;
                    }
                    if let MistakeAction::PreAnswer { correct } = e.action {
                        answered += 1;
                        matched += u32::from(correct);
                        latest_first.push(correct);
                    }
                }
                PreRecent {
                    theme,
                    answered,
                    matched,
                    latest_first,
                }
            })
            .collect()
    }
}

/// Per pre-play theme: how many of the learner's recent answers matched the
/// coach. Counts only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PreRecent {
    /// The theme.
    pub theme: PreTheme,
    /// Recent answers (at most [`super::RECENT_ANSWERS`]); skips are not answers.
    pub answered: u32,
    /// Of those, the answers equal to the coach's.
    pub matched: u32,
    /// The same answers, latest first: `true` where the answer equalled the
    /// coach's.
    pub latest_first: Vec<bool>,
}
