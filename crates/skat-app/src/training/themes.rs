// SPDX-License-Identifier: EUPL-1.2

//! Card-play theme drills (#776). The learner picks a theme in a strong
//! player's words and answers a short drill of real card decisions. Each
//! position asks for a card; after the answer the coach names the better
//! card, the deciding cards and one reason.
//!
//! A position is a [`StoredMistake`]: the permitted view, a weaker legal card
//! and the better legal card the shared debrief preferred, with the detector
//! reason ([`skat_analysis::debrief::Reason`]). The learner's own stored
//! moments of the theme's detectors come first; seeded generated deals fill
//! the drill up. A generated position uses exactly the shared analysis and
//! debrief of a live game (`advise`, `card_debrief`, paired continuations),
//! and its better card is the card the requested advice names (#881):
//! it is kept only if the gap is clear and the supported reason belongs to
//! the theme. Nothing here is a separate evaluator.
//!
//! Answers are stored as [`MistakeEntry`] rows tagged with the theme. They
//! count what matched the coach's card, never mastery.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use skat_ai::BaselineOpponent;
use skat_analysis::Budget;
use skat_analysis::debrief::{Reason, sampled_divergences};
use skat_analysis::hand::null_risk_cards;
use skat_analysis::play::{self, PlayPlan};
use skat_analysis::policy;
use skat_coach::play::refine;
use skat_coach::{
    Explanation, Judgement, Status, Verdict, advise, decision_seed, lead_with_null_defence,
};
use skat_core::{Action, Card, CardSet, Game, GameType, Phase, PlayerView, Rank, RuleConfig, Seat};

use super::{Continuation, MistakeAction, MistakeEntry, StoredMistake, TableRow, continuation};
use crate::learning::{AttemptId, AttemptKind, LearningError, LearningHistory};
use crate::replay_coach::REPLAY_COACH_SEED;
use crate::sort::sort_hand;

/// Positions of one drill.
pub const DRILL_POSITIONS: usize = 6;
/// Most own moments in one drill; the rest is generated.
pub const MAX_OWN_POSITIONS: usize = 4;
/// Answers a theme's recent count looks at.
pub const RECENT_ANSWERS: usize = 10;
/// Analysis work of one candidate position.
const BUDGET: Budget = Budget {
    samples: 24,
    nodes_per_task: 20_000_000,
};
/// Trace work of the paired continuations, as in the live debrief.
const TRACE_NODES: u64 = 200_000;

/// A card-play theme in a strong player's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CardTheme {
    /// "Trumpf ziehen oder nicht" (detectors draw-trump, save-trump).
    DrawTrumpf,
    /// "Schmieren" (feed-partner).
    Schmieren,
    /// "Durch den Alleinspieler spielen" (lead-through, short-way).
    PlayThrough,
    /// "Zehn blank / Stopper halten" (guard-ten, save-ace).
    GuardTen,
    /// "Bis 61 und 90 zählen" (count-points).
    CountPoints,
    /// "Null spielen", as declarer and as defender (#832; the Null
    /// detectors).
    NullPlay,
}

impl CardTheme {
    /// All themes in catalogue order.
    pub const ALL: [CardTheme; 6] = [
        CardTheme::DrawTrumpf,
        CardTheme::Schmieren,
        CardTheme::PlayThrough,
        CardTheme::GuardTen,
        CardTheme::CountPoints,
        CardTheme::NullPlay,
    ];

    /// A cheap test before a decision is analysed: could the better card
    /// carry this theme's reason? Only used to save analysis work.
    fn plausible(self, view: &PlayerView) -> bool {
        let plans = || {
            view.legal_actions.iter().filter_map(|a| match a {
                Action::Play(c) => play::facts(view, *c).and_then(|f| f.plan),
                _ => None,
            })
        };
        match self {
            CardTheme::DrawTrumpf => view
                .contract
                .is_some_and(|c| view.hand.iter().any(|card| c.game.is_trump(card))),
            CardTheme::Schmieren => plans().any(|p| p == PlayPlan::FeedPartner),
            CardTheme::PlayThrough => {
                plans().any(|p| matches!(p, PlayPlan::LeadThrough | PlayPlan::LeadToPartner))
            }
            CardTheme::GuardTen => {
                plans().any(|p| p == PlayPlan::GuardTen)
                    || view.contract.is_some_and(|c| {
                        view.hand
                            .iter()
                            .any(|card| card.rank() == Rank::Ass && !c.game.is_trump(card))
                    })
            }
            CardTheme::CountPoints => view.tricks.len() >= 4,
            CardTheme::NullPlay => is_null(view),
        }
    }

    /// The detector ids whose reasons carry this theme.
    pub const fn detectors(self) -> &'static [&'static str] {
        match self {
            CardTheme::DrawTrumpf => &["draw-trump", "save-trump"],
            CardTheme::Schmieren => &["feed-partner"],
            CardTheme::PlayThrough => &["lead-through", "short-way"],
            CardTheme::GuardTen => &["guard-ten", "save-ace"],
            CardTheme::CountPoints => &["count-points"],
            CardTheme::NullPlay => &[
                "null-stay-under",
                "null-keep-guard",
                "null-shed-high",
                "null-partner",
                "null-lead-short",
                "null-avoid-trick",
                "null-force-trick",
            ],
        }
    }

    /// The theme a debrief reason belongs to, if any.
    pub fn of_reason(reason: &Reason) -> Option<CardTheme> {
        Self::ALL
            .into_iter()
            .find(|t| t.detectors().contains(&reason.detector_id()))
    }

    /// Stable lower-case id (translation keys, wire commands).
    pub const fn id(self) -> &'static str {
        match self {
            CardTheme::DrawTrumpf => "draw-trumpf",
            CardTheme::Schmieren => "schmieren",
            CardTheme::PlayThrough => "play-through",
            CardTheme::GuardTen => "guard-ten",
            CardTheme::CountPoints => "count-points",
            CardTheme::NullPlay => "null-play",
        }
    }
}

fn is_null(view: &PlayerView) -> bool {
    view.contract.is_some_and(|c| c.game == GameType::Null)
}

/// An own card decision a drill can ask: a Farbspiel or Grand
/// ([`play::is_requestable`]) or a Null, each with at least two legal cards.
fn requestable(view: &PlayerView) -> bool {
    play::is_requestable(view)
        || (is_null(view)
            && view.phase == Phase::Spiel
            && view.current_seat == Some(view.seat)
            && view
                .legal_actions
                .iter()
                .filter(|a| matches!(a, Action::Play(_)))
                .count()
                >= 2)
}

/// Declarer or defender, Null or Null Ouvert: the four kinds a Null drill
/// mixes.
fn null_class(view: &PlayerView) -> (bool, bool) {
    (
        view.declarer == Some(view.seat),
        view.contract.is_some_and(|c| c.ouvert),
    )
}

/// One position of a drill.
#[derive(Clone, Debug)]
pub struct ThemePosition {
    moment: StoredMistake,
    own: bool,
    /// Legal cards the analysis rates as good as the better card.
    close: Vec<Card>,
    /// The cards the reason rests on.
    deciding: Vec<Card>,
}

impl ThemePosition {
    /// The reason of the position's theme (always present).
    fn reason(&self) -> Reason {
        self.moment.reason.expect("theme positions carry a reason")
    }
}

/// What a Null position's answer says (#832): the reason of the debrief,
/// made concrete with the permitted view. About the declarer's hidden cards it
/// says only what holds for every hand the view allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum NullLine {
    /// Declarer: the card stays under the card winning the trick.
    StayUnder {
        /// The card to play.
        card: Card,
        /// The card winning the trick so far.
        higher: Card,
    },
    /// Declarer: a higher card goes, a lower one stays.
    ShedHigh {
        /// The card to play.
        card: Card,
        /// The lower card kept.
        low: Card,
    },
    /// Declarer: a lower card stays as cover for a higher one.
    KeepGuard {
        /// The cover.
        guard: Card,
        /// The covered card.
        high: Card,
    },
    /// Declarer: the card cannot follow suit and is thrown away.
    ThrowOff {
        /// The card to play.
        card: Card,
    },
    /// Declarer, otherwise: the card avoids a later trick.
    Avoid {
        /// The card to play.
        card: Card,
    },
    /// Defender: the partner keeps the trick.
    LeaveToPartner {
        /// The card to play.
        card: Card,
    },
    /// Defender: the declarer is winning the trick, the card stays under.
    LeaveToDeclarer {
        /// The card to play.
        card: Card,
    },
    /// Defender's lead: the declarer can be forced to go over it.
    Lead {
        /// The card to lead.
        card: Card,
        /// Every card of the suit the declarer may still hold under it; with
        /// none of them, following suit means going over.
        below: CardSet,
    },
    /// Defender: a lower card of the suit stays, to force the declarer later.
    KeepLow {
        /// The card to play.
        card: Card,
        /// The lower card kept.
        keep: Card,
        /// Every card of the suit the declarer may still hold under `keep`.
        below: CardSet,
    },
    /// Defender, otherwise: no single fact of the view explains the card (own
    /// moments only; a table position needs one of the lines above).
    Force {
        /// The card to play.
        card: Card,
    },
}

/// The card winning the running trick, if one lies on the table, and whether
/// the declarer played it.
fn winning_card(view: &PlayerView) -> Option<(Card, bool)> {
    let trick = &view.current_trick;
    let led = trick.led()?;
    let mut winner: Option<(Card, bool)> = None;
    for (i, card) in trick.cards.iter().enumerate() {
        let Some(card) = *card else { continue };
        let beats = winner.is_none_or(|(w, _)| GameType::Null.beats(card, w, led));
        if beats {
            winner = Some((
                card,
                trick.leader.map(|l| Seat::from_index(l.index() + i)) == view.declarer,
            ));
        }
    }
    winner
}

/// The declarer's open cards in Ouvert, else every card not yet seen.
fn declarer_may_hold(view: &PlayerView) -> CardSet {
    view.declarer_cards.unwrap_or_else(|| {
        let played: CardSet = view
            .tricks
            .iter()
            .flat_map(|t| t.cards)
            .chain(view.current_trick.cards.iter().flatten().copied())
            .collect();
        !(view.hand | played)
    })
}

/// Most cards under a lead the sentence names: with more, the declarer is
/// hardly forced.
const NULL_MAX_BELOW: usize = 2;

/// If the declarer can be forced to go over `card` when it is led: every card
/// of its suit they may hold under it. Their open cards in Ouvert, else the
/// unseen ones. `None` if nothing they may hold is higher, if the open hand has
/// a card under it, or if too many cards may lie under it.
fn forcing(view: &PlayerView, card: Card) -> Option<CardSet> {
    let declarer = view.declarer?;
    let suit = card.suit().cards();
    if !(view.proven_voids()[declarer.index()] & suit).is_empty() {
        return None;
    }
    let held = declarer_may_hold(view) & suit;
    let below: CardSet = held
        .iter()
        .filter(|&c| GameType::Null.beats(card, c, card))
        .collect();
    let allowed = if view.declarer_cards.is_some() {
        0
    } else {
        NULL_MAX_BELOW
    };
    (below.len() < held.len() && below.len() <= allowed).then_some(below)
}

fn null_line(view: &PlayerView, card: Card, weaker: Card, reason: &Reason) -> NullLine {
    let led = view.current_trick.led();
    let follows = led.is_some_and(|l| l.suit() == card.suit());
    let winner = winning_card(view);
    let beats = |c: Card, w: Card| led.is_some_and(|l| GameType::Null.beats(c, w, l));
    let under = winner.filter(|&(w, _)| !beats(card, w));
    if view.declarer == Some(view.seat) {
        return match *reason {
            Reason::NullShedHigh { low } => NullLine::ShedHigh { card, low },
            Reason::NullKeepGuard { guard, high } => NullLine::KeepGuard { guard, high },
            _ => match under {
                Some((higher, _)) if follows => NullLine::StayUnder { card, higher },
                _ if led.is_some() && !follows => NullLine::ThrowOff { card },
                _ => NullLine::Avoid { card },
            },
        };
    }
    // The partner keeps the trick only if the weaker card would take it.
    if *reason == Reason::NullPartner
        && winner.is_some_and(|(w, declarer)| !declarer && beats(weaker, w) && !beats(card, w))
    {
        return NullLine::LeaveToPartner { card };
    }
    // Last to play, so staying under leaves the declarer the trick, and the
    // weaker card would take it from them.
    if follows
        && view.current_trick.cards.iter().flatten().count() == 2
        && under.is_some_and(|(w, declarer)| declarer && beats(weaker, w))
    {
        return NullLine::LeaveToDeclarer { card };
    }
    if led.is_none()
        && let Some(below) = forcing(view, card)
    {
        return NullLine::Lead { card, below };
    }
    if card.suit() == weaker.suit()
        && GameType::Null.beats(card, weaker, weaker)
        && let Some(below) = forcing(view, weaker)
    {
        return NullLine::KeepLow {
            card,
            keep: weaker,
            below,
        };
    }
    NullLine::Force { card }
}

/// Whether a table position has a sentence that tells its cards apart.
fn explains(view: &PlayerView, weaker: Card, better: Card, reason: &Reason) -> bool {
    !matches!(
        null_line(view, better, weaker, reason),
        NullLine::Force { .. }
    )
}

/// The cards a forced-to-go-over sentence rests on: the card to play, the card
/// kept, and the declarer's possible cards under it, else those above it.
fn line_cards(view: &PlayerView, line: NullLine) -> Option<Vec<Card>> {
    let (mut cards, led, below) = match line {
        NullLine::Lead { card, below } => (vec![card], card, below),
        NullLine::KeepLow { card, keep, below } => (vec![card, keep], keep, below),
        _ => return None,
    };
    if below.is_empty() {
        let held = declarer_may_hold(view) & led.suit().cards();
        let above: Vec<Card> = held.iter().filter(|c| !cards.contains(c)).collect();
        cards.extend(above);
    } else {
        cards.extend(below.iter());
    }
    Some(cards)
}

/// Most cards as good as the better one a Null position may have: with more,
/// the question has no real answer.
const NULL_MAX_CLOSE: usize = 2;

/// The cards a reason rests on, the better card first. Only cards of the
/// permitted view: the own hand, the table and the unseen cards.
fn deciding_cards(view: &PlayerView, better: Card, reason: &Reason) -> Vec<Card> {
    let mut cards = vec![better];
    let facts = play::facts(view, better);
    match *reason {
        Reason::LeadThrough { top, .. } | Reason::ShortWay { top, .. } => cards.push(top),
        Reason::SaveAce { ace } => cards.push(ace),
        Reason::GuardTen { ten } => {
            cards.push(ten);
            if let Some(f) = facts {
                let ass = Card::new(ten.suit(), Rank::Ass);
                if f.suit_outside.contains(ass) {
                    cards.push(ass);
                }
            }
        }
        Reason::FeedPartner => cards.extend(facts.and_then(|f| f.table_card)),
        // The card winning the trick, as the answer sentence names it.
        Reason::NullStayUnder { higher } => {
            cards.push(winning_card(view).map_or(higher, |(w, _)| w));
        }
        Reason::NullKeepGuard { guard, high } => cards.extend([guard, high]),
        Reason::NullShedHigh { low } => cards.push(low),
        // Every other Null reason rests on the card and what lies on the
        // table.
        Reason::NullPartner
        | Reason::NullLeadShort { .. }
        | Reason::NullAvoidTrick { .. }
        | Reason::NullForceTrick { .. } => {
            cards.extend(view.current_trick.cards.iter().flatten().copied());
        }
        Reason::DrawTrump | Reason::SaveTrump => {
            if let Some(f) = facts {
                let game = view.contract.map(|c| c.game);
                let mut missing: Vec<Card> = game
                    .map(|g| {
                        g.trump_order()
                            .into_iter()
                            .filter(|c| f.trumpf.unseen.contains(*c))
                            .collect()
                    })
                    .unwrap_or_default();
                missing.truncate(3);
                cards.extend(missing);
            }
        }
        _ => cards.extend(facts.and_then(|f| f.table_card)),
    }
    let mut seen = HashSet::new();
    cards.retain(|c| seen.insert(*c));
    cards
}

/// The cards the analysis rates as good as `better` (other than it).
fn close_cards(e: &Explanation, better: Card) -> Vec<Card> {
    if !matches!(e.status, Status::Complete | Status::BudgetExhausted) {
        return Vec::new();
    }
    e.options
        .iter()
        .filter(|o| matches!(o.judgement, Judgement::Best | Judgement::Equivalent))
        .filter_map(|o| match o.action {
            Action::Play(c) if c != better => Some(c),
            _ => None,
        })
        .collect()
}

/// The explanation the live coach gives for `view` with its default budget
/// and seed: its best card is the one the requested advice names (#881).
fn advised(view: &PlayerView) -> Option<Explanation> {
    let (budget, seed) = (Budget::INTERACTIVE, decision_seed(REPLAY_COACH_SEED, view));
    let mut e = advise(view, budget, seed, None)?;
    if !is_null(view) {
        refine(view, &mut e, None, budget, seed, None);
    } else if view.declarer != Some(view.seat) {
        lead_with_null_defence(view, &mut e, None, budget, seed, None);
    }
    Some(e)
}

/// A stored moment as a position, with the closeness analysed once.
fn position_of(moment: &StoredMistake, own: bool) -> ThemePosition {
    let reason = moment.reason.expect("themed moments carry a reason");
    let close = advised(&moment.view)
        .map(|e| close_cards(&e, moment.better))
        .unwrap_or_default();
    ThemePosition {
        deciding: deciding_cards(&moment.view, moment.better, &reason),
        moment: moment.clone(),
        own,
        close,
    }
}

/// The table entries of `view`, at most one per theme. The gap must be
/// clear, the analysis complete and the supported reason of the theme.
fn evaluate(view: &PlayerView, seed: u64, themes: &[CardTheme]) -> Vec<TableEntry> {
    let mut found: Vec<TableEntry> = Vec::new();
    if !themes.iter().any(|t| t.plausible(view)) {
        return found;
    }
    let Some(e) = advise(view, BUDGET, seed, None) else {
        return found;
    };
    // A clear best card; cards the analysis rates as good as it stay valid
    // answers (`close`) and are never the weaker card of a position.
    if e.status != Status::Complete || !matches!(e.verdict, Verdict::Clear | Verdict::Close { .. })
    {
        return found;
    }
    let Some(Action::Play(better)) = e.best().map(|o| o.action) else {
        return found;
    };
    let trace = Budget {
        nodes_per_task: BUDGET.nodes_per_task.min(TRACE_NODES),
        ..BUDGET
    };
    for option in &e.options {
        let Action::Play(weaker) = option.action else {
            continue;
        };
        // The better card must beat this one beyond the noise margin.
        if !matches!(option.judgement, Judgement::Worse | Judgement::Weak)
            || option.gap <= option.margin
        {
            continue;
        }
        let Some(reason) = sampled_divergences(view, weaker, better, trace, seed, None)
            .ok()
            .and_then(|p| p.supported_pattern())
        else {
            continue;
        };
        let Some(theme) = CardTheme::of_reason(&reason) else {
            continue;
        };
        if !themes.contains(&theme) || !theme.plausible(view) {
            continue;
        }
        if theme == CardTheme::NullPlay
            && (!explains(view, weaker, better, &reason)
                || close_cards(&e, better).len() > NULL_MAX_CLOSE)
        {
            continue;
        }
        // One entry per theme; a specific Null pattern replaces a general one.
        if let Some(at) = found.iter().position(|f| f.theme == theme) {
            if theme != CardTheme::NullPlay || !found[at].reason.is_general() || reason.is_general()
            {
                continue;
            }
            found.remove(at);
        }
        found.push(TableEntry {
            theme,
            deal: 0,
            step: 0,
            weaker,
            better,
            close: close_cards(&e, better),
            reason,
        });
    }
    // The requested recommendation's plan for the best card (#744) carries a
    // theme too: the same cards and templates, without a paired comparison.
    // Only for a clear best card; the weaker card is the analysis' last.
    if e.verdict == Verdict::Clear
        && let Some(reason) = plan_reason(view, better)
        && let Some(Action::Play(weaker)) = e.options.last().map(|o| o.action)
        && weaker != better
        && let Some(theme) = CardTheme::of_reason(&reason)
        && themes.contains(&theme)
        && !found.iter().any(|f| f.theme == theme)
    {
        found.push(TableEntry {
            theme,
            deal: 0,
            step: 0,
            weaker,
            better,
            close: Vec::new(),
            reason,
        });
    }
    name_advised(view, &e, seed, found)
}

/// The entries with the card the requested advice names as their better card
/// (#881). Where that is another card than the screen's, the screen must rate
/// it as good and the reason must hold for it too; otherwise the position
/// asks no clear question and the entry goes.
fn name_advised(
    view: &PlayerView,
    screen: &Explanation,
    seed: u64,
    found: Vec<TableEntry>,
) -> Vec<TableEntry> {
    if found.is_empty() {
        return found;
    }
    let Some(Action::Play(card)) = advised(view).and_then(|e| e.best().map(|o| o.action)) else {
        return Vec::new();
    };
    let trace = Budget {
        nodes_per_task: BUDGET.nodes_per_task.min(TRACE_NODES),
        ..BUDGET
    };
    found
        .into_iter()
        .filter_map(|mut entry| {
            if entry.better == card {
                return Some(entry);
            }
            let close = close_cards(screen, card);
            if !close.contains(&entry.better) || entry.weaker == card {
                return None;
            }
            let paired = sampled_divergences(view, entry.weaker, card, trace, seed, None).ok()?;
            let reason = paired
                .supported_pattern()
                .filter(|r| CardTheme::of_reason(r) == Some(entry.theme))?;
            if entry.theme == CardTheme::NullPlay
                && (!explains(view, entry.weaker, card, &reason) || close.len() > NULL_MAX_CLOSE)
            {
                return None;
            }
            entry.better = card;
            entry.close = close;
            entry.reason = reason;
            Some(entry)
        })
        .collect()
}

/// The reason the recommendation's plan for `card` gives (#744): the plan
/// of [`play::facts`] as the debrief reason of the same name.
fn plan_reason(view: &PlayerView, card: Card) -> Option<Reason> {
    let facts = play::facts(view, card)?;
    match facts.plan? {
        PlayPlan::DrawTrumpf => Some(Reason::DrawTrump),
        PlayPlan::FeedPartner => Some(Reason::FeedPartner),
        PlayPlan::GuardTen => Some(Reason::GuardTen { ten: facts.ten? }),
        PlayPlan::LeadThrough => Some(Reason::LeadThrough {
            card,
            top: facts.top_unseen?,
        }),
        PlayPlan::LeadToPartner => Some(Reason::ShortWay {
            card,
            top: facts.top_unseen?,
        }),
        _ => None,
    }
}

/// A generated position found offline: a seeded deal played by the
/// deterministic playout (baseline, varied from [`VARIED_FROM`]) until `step` actions were applied, where the seat
/// to move has a clear better card whose debrief reason belongs to the
/// theme. The table (`theme_table.json`) is produced by
/// `cargo run --release -p skat-app --example theme_table` with the shared
/// analysis; opening an entry replays the deal and needs no analysis, and a
/// test re-derives sampled entries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableEntry {
    /// The theme.
    pub theme: CardTheme,
    /// The deal seed.
    pub deal: u64,
    /// Actions applied before the position.
    pub step: u16,
    /// A clearly weaker legal card.
    pub weaker: Card,
    /// The clearly better legal card.
    pub better: Card,
    /// Other legal cards as good as the better one.
    pub close: Vec<Card>,
    /// The debrief reason of the theme.
    pub reason: Reason,
}

/// First deal seed whose card play is varied: from there on, every fourth
/// card (by a hash of deal and step) is a legal card chosen by that hash
/// instead of the baseline's, so the drills see positions the baseline never
/// reaches. Lower seeds are plain baseline play.
const VARIED_FROM: u64 = 1_000_000;

/// First deal seed of the Null deals (#832): the baseline opponent hardly
/// ever plays Null, so from here on the seat with a Null hand bids, picks up
/// (or plays Hand, every fourth deal) and announces Null, Ouvert on even
/// seeds. The card play is the varied playout.
const NULL_FROM: u64 = 2_000_000;

/// Cards that could be forced to take a trick ([`null_risk_cards`]) up to
/// which a seat of a Null deal bids Null: the two it presses can go.
const NULL_BID_RISKS: usize = 3;

/// The two cards a Null deal puts away: cards at risk first, then the
/// highest.
fn null_discard(cards: CardSet) -> CardSet {
    let risky = null_risk_cards(cards);
    let mut ranked: Vec<Card> = policy::discard_for(GameType::Null, cards).iter().collect();
    let mut at_risk: Vec<Card> = risky.iter().collect();
    // Within one suit the higher card is later in the set.
    at_risk.reverse();
    at_risk.append(&mut ranked);
    let mut put = CardSet::default();
    for card in at_risk {
        if put.len() < 2 {
            put |= CardSet::single(card);
        }
    }
    put
}

/// The bidding and declaring actions of a Null deal; none in the card play.
fn null_deal_action(view: &PlayerView, deal: u64) -> Option<Action> {
    let legal = &view.legal_actions;
    let hand_game = deal % 4 == 1;
    match view.phase {
        Phase::Reizen => {
            let wants = null_risk_cards(view.hand).len() <= NULL_BID_RISKS;
            let limit = if wants { 23 } else { 0 };
            Some(policy::bid(limit, view.bid, legal))
        }
        Phase::SkatAufnahme => legal
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Hand) == hand_game),
        Phase::Druecken => Some(Action::Discard(null_discard(view.hand))),
        Phase::Ansage => legal.iter().copied().find(|a| {
            matches!(a, Action::Announce(x) if x.game == GameType::Null && x.ouvert == deal.is_multiple_of(2))
        }),
        _ => None,
    }
}

/// The action of the deterministic playout of `deal` at `step`.
fn playout(view: &PlayerView, deal: u64, step: u16) -> Option<Action> {
    if deal >= NULL_FROM && view.phase != Phase::Spiel {
        return null_deal_action(view, deal);
    }
    if deal >= VARIED_FROM && view.phase == Phase::Spiel {
        let h = (deal ^ u64::from(step).wrapping_mul(0x9e37_79b9_7f4a_7c15))
            .wrapping_mul(0xff51_afd7_ed55_8ccd);
        let h = h ^ (h >> 33);
        if h.is_multiple_of(4) {
            let n = view.legal_actions.len();
            return view
                .legal_actions
                .get((h >> 8) as usize % n.max(1))
                .copied();
        }
    }
    BaselineOpponent.decide(view)
}

/// The view of `deal` after `step` playout actions.
fn replay(deal: u64, step: u16) -> Option<PlayerView> {
    let mut game = Game::new(deal, RuleConfig { kontra_re: false });
    for i in 0..step {
        let view = game.view(game.current_seat()?);
        game.apply(playout(&view, deal, i)?).ok()?;
    }
    Some(game.view(game.current_seat()?))
}

impl TableEntry {
    /// The entry's position, replayed from its deal; `None` if the entry no
    /// longer fits the rules or the baseline.
    pub fn open(&self) -> Option<StoredMistake> {
        let view = replay(self.deal, self.step)?;
        let moment = StoredMistake::new(&view, self.weaker, self.better, Some(self.reason))?;
        requestable(&view).then_some(moment)
    }

    /// The answer sentence of a Null row.
    pub fn null_line(&self) -> Option<NullLine> {
        let view = replay(self.deal, self.step)?;
        is_null(&view).then(|| null_line(&view, self.better, self.weaker, &self.reason))
    }

    fn position(&self) -> Option<ThemePosition> {
        let moment = self.open()?;
        Some(ThemePosition {
            deciding: deciding_cards(&moment.view, moment.better, &self.reason),
            moment,
            own: false,
            close: self.close.clone(),
        })
    }
}

/// The entries of `deal` for `themes`: every card decision of every seat that
/// could carry one is analysed and kept when it does. Slow (seconds to minutes); offline use.
pub fn scan_deal(deal: u64, themes: &[CardTheme]) -> Vec<TableEntry> {
    let mut game = Game::new(deal, RuleConfig { kontra_re: false });
    let mut step = 0u16;
    let mut found = Vec::new();
    while let Some(seat) = game.current_seat() {
        let view = game.view(seat);
        if view.phase == Phase::Spiel && requestable(&view) {
            for mut entry in evaluate(&view, deal, themes) {
                entry.deal = deal;
                entry.step = step;
                found.push(entry);
            }
        }
        let Some(action) = playout(&view, deal, step) else {
            break;
        };
        if game.apply(action).is_err() {
            break;
        }
        step += 1;
    }
    found
}

impl TableRow for TableEntry {
    fn place(&self) -> (&'static str, u64, u16) {
        (self.theme.id(), self.deal, self.step)
    }

    fn same_kind(&self, other: &Self) -> bool {
        let class = |e: &Self| replay(e.deal, e.step).map(|v| null_class(&v));
        self.theme == other.theme
            && (self.theme != CardTheme::NullPlay || class(self) == class(other))
    }

    fn is_rare(&self) -> bool {
        matches!(self.theme, CardTheme::GuardTen | CardTheme::PlayThrough)
    }

    fn rederived(&self) -> Option<Self> {
        let view = replay(self.deal, self.step)?;
        if view.phase != Phase::Spiel || !requestable(&view) {
            return None;
        }
        let mut entry = evaluate(&view, self.deal, &[self.theme]).pop()?;
        entry.deal = self.deal;
        entry.step = self.step;
        Some(entry)
    }

    fn scan(&self, deal: u64) -> Vec<Self> {
        scan_deal(deal, &[self.theme])
    }
}

/// The shipped table of generated positions.
pub fn theme_table() -> &'static [TableEntry] {
    static TABLE: std::sync::OnceLock<Vec<TableEntry>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("theme_table.json")).expect("theme table parses")
    })
}

/// Up to `count` generated positions of `theme` for `seed` from the table,
/// none of them in `taken`. A Null drill takes the kind ([`null_class`]) the
/// drill has fewest of so far, counting `own`, so roles and Ouvert are mixed.
/// Deterministic in its arguments.
fn generated(
    theme: CardTheme,
    seed: u64,
    count: usize,
    taken: &HashSet<u64>,
    own: &[ThemePosition],
) -> Vec<ThemePosition> {
    let entries: Vec<&TableEntry> = theme_table().iter().filter(|e| e.theme == theme).collect();
    let mut found: Vec<ThemePosition> = Vec::new();
    if entries.is_empty() {
        return found;
    }
    let start = (seed.wrapping_mul(count.max(1) as u64)) as usize % entries.len();
    let mut pool = (0..entries.len())
        .filter_map(|i| entries[(start + i) % entries.len()].position())
        .filter(|p| !taken.contains(&p.moment.id));
    if theme != CardTheme::NullPlay {
        for p in pool {
            if found.len() >= count {
                break;
            }
            if found.iter().all(|f| f.moment.id != p.moment.id) {
                found.push(p);
            }
        }
        return found;
    }
    let mut pool: Vec<ThemePosition> = pool.by_ref().collect();
    while found.len() < count && !pool.is_empty() {
        let used = |class: (bool, bool)| {
            let same = |p: &&ThemePosition| null_class(&p.moment.view) == class;
            let role = |p: &&ThemePosition| null_class(&p.moment.view).0 == class.0;
            let drill = || own.iter().chain(&found);
            (drill().filter(role).count(), drill().filter(same).count())
        };
        let next = (0..pool.len())
            .min_by_key(|&i| used(null_class(&pool[i].moment.view)))
            .expect("pool is not empty");
        let p = pool.remove(next);
        if found.iter().all(|f| f.moment.id != p.moment.id) {
            found.push(p);
        }
    }
    found
}

/// Why a theme drill command was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeError {
    /// No position could be found for the theme.
    NoPositions,
    /// The card is not a legal card of the position.
    IllegalCard,
    /// The position is already settled.
    Settled,
    /// Next is only possible after the position is settled.
    NotSettled,
    /// The history refused the entry.
    Learning(LearningError),
}

/// What a settled position reveals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ThemeFeedback {
    /// The better card.
    pub better: Card,
    /// The learner's card; none after a skip.
    pub given: Option<Card>,
    /// `given` is `better`.
    pub correct: bool,
    /// The given card is another card the analysis rates as good as the
    /// better one: a close call.
    pub close: bool,
    /// The cards the reason rests on, the better card first.
    pub deciding: Vec<Card>,
    /// The reason of the theme.
    pub reason: Reason,
    /// The learner's own card of the original game (own moments only).
    pub played: Option<Card>,
    /// The Null drill's answer sentence.
    pub null: Option<NullLine>,
    /// The running trick played to its end, as an example.
    pub continuation: Option<Continuation>,
}

/// The drill as the frontend sees it; no hint before the answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ThemeView {
    /// The theme.
    pub theme: CardTheme,
    /// The position's permitted view.
    pub position: PlayerView,
    /// The legal cards to answer with.
    pub legal: Vec<Card>,
    /// The own hand in the order it is held at the table.
    pub hand: Vec<Card>,
    /// One-based position in the drill.
    pub number: usize,
    /// Positions in the drill.
    pub count: usize,
    /// The position is one of the learner's own moments.
    pub own: bool,
    /// Present once the position is settled.
    pub feedback: Option<ThemeFeedback>,
}

/// A running theme drill.
#[derive(Clone, Debug)]
pub struct ThemeSession {
    theme: CardTheme,
    items: Vec<ThemePosition>,
    index: usize,
    attempt: AttemptId,
    presentations: u32,
    settled: Option<ThemeFeedback>,
}

impl ThemeSession {
    /// Number of the learner's own moments a drill of `theme` would use.
    pub fn own_available(history: &LearningHistory, theme: CardTheme) -> usize {
        own_moments(history, theme).len()
    }

    /// The seed of the next drill of `theme`: its presentations so far, so a
    /// repeat brings other deals and the same history gives the same drill.
    pub fn next_seed(history: &LearningHistory, theme: CardTheme) -> u64 {
        history
            .mistake_entries()
            .iter()
            .filter(|e| e.theme == Some(theme) && e.action == MistakeAction::Presented)
            .count() as u64
            + 1
    }

    /// The drill's positions: own moments first (most recent first), then
    /// generated ones up to [`DRILL_POSITIONS`].
    fn build(history: &LearningHistory, theme: CardTheme, seed: u64) -> Vec<ThemePosition> {
        let own: Vec<StoredMistake> = own_moments(history, theme)
            .into_iter()
            .take(MAX_OWN_POSITIONS)
            .collect();
        let taken: HashSet<u64> = own.iter().map(|m| m.id).collect();
        let mut items: Vec<ThemePosition> = own.iter().map(|m| position_of(m, true)).collect();
        let missing = DRILL_POSITIONS.saturating_sub(items.len());
        let more = generated(theme, seed, missing, &taken, &items);
        items.extend(more);
        items
    }

    /// Starts a drill of `theme` with generated positions of `seed` and
    /// records the first presentation. Nothing is recorded when no position
    /// is found.
    pub fn start(
        history: &mut LearningHistory,
        theme: CardTheme,
        seed: u64,
    ) -> Result<ThemeSession, ThemeError> {
        let items = Self::build(history, theme, seed);
        if items.is_empty() {
            return Err(ThemeError::NoPositions);
        }
        let mut session = ThemeSession {
            theme,
            items,
            index: 0,
            attempt: AttemptId(0),
            presentations: 0,
            settled: None,
        };
        session.present(history).map_err(ThemeError::Learning)?;
        Ok(session)
    }

    fn present(&mut self, history: &mut LearningHistory) -> Result<(), LearningError> {
        let attempt = history.begin_attempt(AttemptKind::Training {
            attempt: self.presentations + 1,
        })?;
        history.record_mistake_entry(&MistakeEntry {
            attempt,
            moment: self.items[self.index].moment.id,
            action: MistakeAction::Presented,
            theme: Some(self.theme),
            pre: None,
        })?;
        self.attempt = attempt;
        self.presentations += 1;
        self.settled = None;
        Ok(())
    }

    fn settle(
        &mut self,
        history: &mut LearningHistory,
        given: Option<Card>,
    ) -> Result<(), ThemeError> {
        if self.settled.is_some() {
            return Err(ThemeError::Settled);
        }
        let item = &self.items[self.index];
        let m = &item.moment;
        let null = is_null(&m.view).then(|| null_line(&m.view, m.better, m.chosen, &item.reason()));
        let correct = given == Some(m.better);
        let action = match given {
            Some(given) => MistakeAction::Answer {
                given,
                better: m.better,
                correct,
            },
            None => MistakeAction::Skipped,
        };
        history
            .record_mistake_entry(&MistakeEntry {
                attempt: self.attempt,
                moment: m.id,
                action,
                theme: Some(self.theme),
                pre: None,
            })
            .map_err(ThemeError::Learning)?;
        self.settled = Some(ThemeFeedback {
            better: m.better,
            given,
            correct,
            close: given.is_some_and(|g| item.close.contains(&g)),
            deciding: null
                .and_then(|line| line_cards(&m.view, line))
                .unwrap_or_else(|| item.deciding.clone()),
            reason: item.reason(),
            played: item.own.then_some(m.chosen),
            null,
            continuation: continuation(&m.view, m.better, given, m.id),
        });
        Ok(())
    }

    /// Answers with `card`: stored, then compared and explained.
    pub fn answer(&mut self, history: &mut LearningHistory, card: Card) -> Result<(), ThemeError> {
        if self.settled.is_some() {
            return Err(ThemeError::Settled);
        }
        if !self.items[self.index].moment.legal_cards().contains(&card) {
            return Err(ThemeError::IllegalCard);
        }
        self.settle(history, Some(card))
    }

    /// Reveals the better card without an answer.
    pub fn skip(&mut self, history: &mut LearningHistory) -> Result<(), ThemeError> {
        self.settle(history, None)
    }

    /// The next position (cycling).
    pub fn next(&mut self, history: &mut LearningHistory) -> Result<(), ThemeError> {
        if self.settled.is_none() {
            return Err(ThemeError::NotSettled);
        }
        self.index = (self.index + 1) % self.items.len();
        self.present(history).map_err(ThemeError::Learning)
    }

    /// The current position.
    pub fn view(&self) -> ThemeView {
        let item = &self.items[self.index];
        ThemeView {
            theme: self.theme,
            position: item.moment.view.clone(),
            legal: item.moment.legal_cards(),
            hand: sort_hand(
                item.moment.view.hand,
                item.moment.view.contract.map(|c| c.game),
            ),
            number: self.index + 1,
            count: self.items.len(),
            own: item.own,
            feedback: self.settled.clone(),
        }
    }
}

/// The learner's stored moments whose detector belongs to `theme`, most
/// recent first.
fn own_moments(history: &LearningHistory, theme: CardTheme) -> Vec<StoredMistake> {
    history
        .mistakes()
        .iter()
        .rev()
        .filter(|m| m.reason.as_ref().and_then(CardTheme::of_reason) == Some(theme))
        .cloned()
        .collect()
}

/// Per theme: how many of the learner's recent answers matched the coach's
/// card. Counts only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ThemeRecent {
    /// The theme.
    pub theme: CardTheme,
    /// Recent answers (at most [`RECENT_ANSWERS`]); skips are not answers.
    pub answered: u32,
    /// Of those, the answers equal to the coach's card.
    pub matched: u32,
    /// The same answers, latest first: `true` where the answer equalled the
    /// coach's card.
    pub latest_first: Vec<bool>,
}

impl LearningHistory {
    /// The recent answers of every card-play theme, latest first, in
    /// catalogue order. A theme without answers has zero counts.
    pub fn theme_recent(&self) -> Vec<ThemeRecent> {
        CardTheme::ALL
            .into_iter()
            .map(|theme| {
                let mut answered = 0;
                let mut matched = 0;
                let mut latest_first = Vec::new();
                for e in self.mistake_entries().iter().rev() {
                    if answered as usize >= RECENT_ANSWERS {
                        break;
                    }
                    if e.theme != Some(theme) {
                        continue;
                    }
                    if let MistakeAction::Answer { correct, .. } = e.action {
                        answered += 1;
                        matched += u32::from(correct);
                        latest_first.push(correct);
                    }
                }
                ThemeRecent {
                    theme,
                    answered,
                    matched,
                    latest_first,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TrainingFixture;
    use skat_core::Suit;

    #[test]
    fn a_lead_is_not_called_forcing_where_the_declarer_stays_under() {
        // The rows the review of #858 refuted: an open card under the lead,
        // nothing above it, or too many cards that may lie under it.
        for (deal, step, suit, rank) in [
            (2_000_082, 25, Suit::Herz, Rank::Zehn),
            (2_000_380, 27, Suit::Pik, Rank::Zehn),
            (2_000_187, 27, Suit::Pik, Rank::Koenig),
            (2_000_550, 21, Suit::Kreuz, Rank::Dame),
            (2_000_057, 20, Suit::Herz, Rank::Dame),
        ] {
            let view = replay(deal, step).unwrap();
            let card = Card::new(suit, rank);
            assert!(view.legal_actions.contains(&Action::Play(card)), "{deal}");
            assert_eq!(forcing(&view, card), None, "{deal}");
        }
    }

    #[test]
    fn a_card_as_good_as_the_better_one_is_said_to_be_close() {
        let view = TrainingFixture::TrumpfDeclarerFarbspiel.view().unwrap();
        let legal: Vec<Card> = view
            .legal_actions
            .iter()
            .filter_map(|a| match a {
                Action::Play(c) => Some(*c),
                _ => None,
            })
            .collect();
        let moment =
            StoredMistake::new(&view, legal[0], legal[2], Some(Reason::FeedPartner)).unwrap();
        let mut history = LearningHistory::new();
        let mut session = ThemeSession {
            theme: CardTheme::Schmieren,
            items: vec![ThemePosition {
                deciding: deciding_cards(&view, legal[2], &Reason::FeedPartner),
                moment,
                own: true,
                close: vec![legal[1]],
            }],
            index: 0,
            attempt: AttemptId(0),
            presentations: 0,
            settled: None,
        };
        session.present(&mut history).unwrap();
        session.answer(&mut history, legal[1]).unwrap();
        let feedback = session.view().feedback.unwrap();
        assert!(feedback.close && !feedback.correct);
        session.next(&mut history).unwrap();
        session.answer(&mut history, legal[0]).unwrap();
        assert!(!session.view().feedback.unwrap().close);
    }
}
