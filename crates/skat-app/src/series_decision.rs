// SPDX-License-Identifier: EUPL-1.2

//! Series decisions (#796): an own bid, Hand or pickup and declaration choice
//! that was clearly wrong for the standings of a fixed-length series. It is
//! found in the post-game comparison of #760 with the same ranking by the
//! probability of finishing first as the advice of #778
//! (`docs/series-objective.md`): the chosen option trails the best one by at
//! least [`CLEAR_GAIN`]. Chances stay words; nothing here claims a cause.

use serde::{Deserialize, Serialize};
use skat_analysis::declaration_plan::DeclarationPlan;
use skat_analysis::hand_plan::HandPlan;
use skat_analysis::series_odds::{Chance, Change, Gap, Standing, first_place_chances};
use skat_coach::bidding::series_bid;
use skat_coach::series::{SeriesReason, reason};
use skat_core::Action;

/// How much first-place probability the better option must add before the
/// choice counts as clearly wrong for the standings.
pub const CLEAR_GAIN: f64 = 0.05;

/// Which decision it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeriesDecisionKind {
    /// A bid, hold or pass in the bidding.
    Bid,
    /// Hand or Skat pickup.
    Hand,
    /// The game or announcement at the Ansage.
    Declaration,
}

/// One clearly wrong decision, as stored with the finished game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesDecision {
    /// Actions applied before the decision: the position in the recording.
    pub actions: u32,
    /// The decision.
    pub kind: SeriesDecisionKind,
    /// Why the other option was better for first place.
    pub reason: SeriesReason,
    /// The learner's gap then: behind first place or ahead of the runner-up.
    pub gap: Gap,
    /// Games left then, the game in progress included.
    pub games_left: u32,
    /// Chance of finishing first with the own choice, in words; `None` for a
    /// pass, whose game the learner did not play and no model estimates.
    pub own: Option<Chance>,
    /// Chance of finishing first with the better option, in words.
    pub better: Chance,
}

/// A decision before its position in the recording is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Found {
    kind: SeriesDecisionKind,
    reason: SeriesReason,
    gap: Gap,
    games_left: u32,
    own: Option<Chance>,
    better: Chance,
}

impl Found {
    pub(crate) fn at(self, actions: u32) -> SeriesDecision {
        SeriesDecision {
            actions,
            kind: self.kind,
            reason: self.reason,
            gap: self.gap,
            games_left: self.games_left,
            own: self.own,
            better: self.better,
        }
    }

    fn new(
        kind: SeriesDecisionKind,
        standing: &Standing,
        own: f64,
        better: f64,
        own_win: f64,
        better_win: f64,
    ) -> Option<Found> {
        (better - own >= CLEAR_GAIN).then(|| Found {
            kind,
            reason: reason(
                standing.gap(),
                (better_win * 100.0).round() as u8,
                (own_win * 100.0).round() as u8,
            ),
            gap: standing.gap(),
            games_left: standing.after + 1,
            own: Some(Chance::of(own)),
            better: Chance::of(better),
        })
    }
}

/// The announcement `chosen` against the best one for first place.
pub(crate) fn declaration(
    standing: &Standing,
    plan: &DeclarationPlan,
    chosen: skat_core::Announcement,
) -> Option<Found> {
    let own = plan.options.iter().position(|o| o.announcement == chosen)?;
    let options: Vec<&[Change]> = plan.options.iter().map(|o| o.changes.as_slice()).collect();
    let chances = first_place_chances(standing, &options);
    let best = argmax(&chances);
    Found::new(
        SeriesDecisionKind::Declaration,
        standing,
        chances[own],
        chances[best],
        plan.options[own].win_chance,
        plan.options[best].win_chance,
    )
}

/// Hand or pickup: the best option of the chosen mode against the best one,
/// settled against the bid reached like the advice at that decision (#860).
pub(crate) fn hand(standing: &Standing, plan: &HandPlan, chose_hand: bool) -> Option<Found> {
    let options: Vec<&[Change]> = plan.reached.iter().map(|o| o.changes.as_slice()).collect();
    if options.is_empty() {
        return None;
    }
    let chances = first_place_chances(standing, &options);
    let best = argmax(&chances);
    let own = (0..plan.reached.len())
        .filter(|&i| plan.reached[i].hand == chose_hand)
        .max_by(|&a, &b| chances[a].total_cmp(&chances[b]))?;
    Found::new(
        SeriesDecisionKind::Hand,
        standing,
        chances[own],
        chances[best],
        plan.reached[own].win_chance,
        plan.reached[best].win_chance,
    )
}

/// A bid, hold or pass where the standings call for another answer than the
/// single game (`reached` is the bid so far): bidding on beyond what the
/// standing allows while the single game would still bid, or passing where
/// only the standing says to go on.
pub(crate) fn bid(
    standing: &Standing,
    plan: &HandPlan,
    reached: u16,
    action: Action,
) -> Option<Found> {
    let series = series_bid(plan, standing)?;
    let single = plan.recommendation()?;
    let single_limit = plan.bid_limit();
    let series_limit = series.chosen.map_or(0, |r| r.limit);
    let wrong = match action {
        Action::Bid(v) => v > series_limit && v <= single_limit,
        Action::Hold => reached > series_limit && reached <= single_limit,
        Action::Pass => reached < series_limit && single_limit <= reached,
        _ => false,
    };
    let found = wrong
        .then(|| {
            Found::new(
                SeriesDecisionKind::Bid,
                standing,
                series.single_chance,
                series.chosen_chance,
                single.estimate.win_chance,
                series.chosen.map_or(0.0, |r| r.estimate.win_chance),
            )
        })
        .flatten()?;
    // A pass is too cautious whichever option the standing prefers.
    Some(match action {
        Action::Pass => Found {
            reason: SeriesReason::Risk,
            own: None,
            ..found
        },
        // Bidding on where the standing says to pass puts the lead at stake.
        _ if series.chosen.is_none() => Found {
            reason: SeriesReason::Safety,
            ..found
        },
        _ => found,
    })
}

#[cfg(test)]
impl Found {
    pub(crate) fn example() -> Found {
        let standing = Standing {
            totals: [0, 100, 0],
            own: skat_core::Seat::Vorhand,
            after: 0,
        };
        Found::new(SeriesDecisionKind::Hand, &standing, 0.1, 0.9, 0.1, 0.9).expect("a clear gain")
    }
}

fn argmax(chances: &[f64]) -> usize {
    (0..chances.len()).fold(0, |b, i| if chances[i] > chances[b] { i } else { b })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skat_analysis::declaration_plan::DeclarationOption;
    use skat_analysis::hand_plan::{
        BidOption, Candidate, HandPlan, ModeEstimate, PlanStatus, ReachedOption, RuleChoice,
    };
    use skat_analysis::preplay::Range;
    use skat_core::{Announcement, CardSet, GameType, Seat, Suit};

    fn standing(totals: [i32; 3], after: u32) -> Standing {
        Standing {
            totals,
            own: Seat::Vorhand,
            after,
        }
    }

    fn outcomes(rows: &[(f64, i32)]) -> Vec<Change> {
        rows.iter()
            .map(|&(weight, own)| Change {
                weight,
                points: [own, 0, 0],
            })
            .collect()
    }

    fn win(changes: &[Change]) -> f64 {
        changes
            .iter()
            .filter(|c| c.points[0] > 0)
            .map(|c| c.weight)
            .sum()
    }

    fn mean(changes: &[Change]) -> f64 {
        changes
            .iter()
            .map(|c| c.weight * f64::from(c.points[0]))
            .sum()
    }

    fn estimate(hand: bool, limit: u16, changes: &[Change]) -> ModeEstimate {
        ModeEstimate {
            hand,
            limit,
            value: Range { low: 18, high: 18 },
            win_chance: win(changes),
            expected_score: mean(changes),
            std_error: 0.0,
            samples: 8,
        }
    }

    fn candidate(game: GameType, hand: bool, limit: u16, changes: Vec<Change>) -> Candidate {
        let e = estimate(hand, limit, &changes);
        Candidate {
            game,
            spitzen: None,
            trumpf: CardSet::EMPTY,
            standing: CardSet::EMPTY,
            losers: CardSet::EMPTY,
            pickup: (!hand).then_some(e),
            hand: hand.then_some(e),
            pickup_changes: if hand { Vec::new() } else { changes.clone() },
            hand_changes: if hand { changes } else { Vec::new() },
        }
    }

    /// A safe Kreuz game (higher mean) and a risky Grand Hand.
    fn bidding_plan(
        safe: Vec<Change>,
        risky: Vec<Change>,
        safe_limit: u16,
        risky_limit: u16,
    ) -> HandPlan {
        // At every bid: the better of the two games that still reach it.
        let bids = skat_core::reizwerte()
            .into_iter()
            .filter_map(|bid| {
                [
                    (GameType::Farbe(Suit::Kreuz), false, safe_limit, &safe),
                    (GameType::Grand, true, risky_limit, &risky),
                ]
                .into_iter()
                .filter(|&(_, _, limit, _)| bid <= limit)
                .max_by(|a, b| mean(a.3).total_cmp(&mean(b.3)))
                .map(|(game, hand, _, changes)| BidOption {
                    bid,
                    game,
                    hand,
                    win_chance: win(changes),
                    expected_score: mean(changes),
                    std_error: 0.0,
                })
            })
            .collect();
        let reached = [
            (GameType::Farbe(Suit::Kreuz), false, &safe),
            (GameType::Grand, true, &risky),
        ]
        .into_iter()
        .map(|(game, hand, changes)| ReachedOption {
            game,
            hand,
            win_chance: win(changes),
            expected_score: mean(changes),
            std_error: 0.0,
            overbid_chance: 0.0,
            changes: changes.clone(),
        })
        .collect();
        HandPlan {
            reached,
            bids,
            seat: Seat::Vorhand,
            status: PlanStatus::Complete,
            planned: 8,
            finished: 8,
            seed: 1,
            candidates: vec![
                candidate(GameType::Farbe(Suit::Kreuz), false, safe_limit, safe),
                candidate(GameType::Grand, true, risky_limit, risky),
            ],
            rule: RuleChoice {
                game: GameType::Farbe(Suit::Kreuz),
                limit: safe_limit,
                hand: false,
            },
        }
    }

    fn declaration_plan(safe: Vec<Change>, risky: Vec<Change>) -> DeclarationPlan {
        let option = |game, changes: Vec<Change>| {
            let e = estimate(false, 18, &changes);
            DeclarationOption {
                announcement: Announcement::plain(game),
                spitzen: None,
                win_chance: e.win_chance,
                overbid_chance: 0.0,
                value: e.value,
                expected_score: e.expected_score,
                std_error: 0.0,
                samples: 8,
                changes,
            }
        };
        let mut options = vec![
            option(GameType::Farbe(Suit::Kreuz), safe),
            option(GameType::Grand, risky),
        ];
        options.sort_by(|a, b| b.expected_score.total_cmp(&a.expected_score));
        DeclarationPlan {
            seat: Seat::Vorhand,
            hand_game: false,
            bid: 18,
            status: PlanStatus::Complete,
            planned: 8,
            finished: 8,
            options,
        }
    }

    // Far behind in the last game: the safe game has the higher mean and never
    // wins the series; the risky one wins it a quarter of the time.
    fn behind() -> (Vec<Change>, Vec<Change>) {
        (
            outcomes(&[(1.0, 40)]),
            outcomes(&[(0.25, 150), (0.75, -50)]),
        )
    }

    // A comfortable lead: the risky game has the higher mean but puts the
    // lead at stake.
    fn ahead() -> (Vec<Change>, Vec<Change>) {
        (
            outcomes(&[(1.0, 20)]),
            outcomes(&[(0.45, 200), (0.55, -120)]),
        )
    }

    #[test]
    fn the_safe_announcement_is_wrong_far_behind_and_the_risky_one_with_the_lead() {
        let kreuz = Announcement::plain(GameType::Farbe(Suit::Kreuz));
        let grand = Announcement::plain(GameType::Grand);
        let (safe, risky) = behind();
        let plan = declaration_plan(safe, risky);
        let s = standing([0, 100, 100], 0);
        let found = declaration(&s, &plan, kreuz).expect("the safe game cannot catch up");
        assert_eq!(found.kind, SeriesDecisionKind::Declaration);
        assert_eq!(found.reason, SeriesReason::Risk);
        assert_eq!((found.gap, found.games_left), (Gap::Behind(100), 1));
        assert_eq!((found.own, found.better), (Some(Chance::Low), Chance::Open));
        assert_eq!(declaration(&s, &plan, grand), None);

        let (safe, risky) = ahead();
        let plan = declaration_plan(safe, risky);
        let s = standing([100, 0, 0], 0);
        let found = declaration(&s, &plan, grand).expect("the lead is put at stake");
        assert_eq!(found.reason, SeriesReason::Safety);
        assert_eq!(found.gap, Gap::Ahead(100));
        assert_eq!(
            (found.own, found.better),
            (Some(Chance::Open), Chance::Good)
        );
        assert_eq!(declaration(&s, &plan, kreuz), None);
    }

    #[test]
    fn a_choice_that_loses_too_little_is_not_clear() {
        let (safe, _) = behind();
        let same = outcomes(&[(1.0, 40)]);
        let plan = declaration_plan(safe, same);
        let s = standing([0, 100, 100], 0);
        let grand = Announcement::plain(GameType::Grand);
        assert_eq!(declaration(&s, &plan, grand), None);
    }

    #[test]
    fn hand_against_pickup_is_judged_by_the_best_option_of_the_mode() {
        let (safe, risky) = behind();
        let plan = bidding_plan(safe, risky, 18, 18);
        let s = standing([0, 100, 100], 0);
        // The safe pickup game cannot catch up; Grand Hand can.
        let found = hand(&s, &plan, false).expect("pickup is wrong far behind");
        assert_eq!(found.kind, SeriesDecisionKind::Hand);
        assert_eq!(found.reason, SeriesReason::Risk);
        assert_eq!(hand(&s, &plan, true), None);
    }

    #[test]
    fn a_bid_is_wrong_beyond_the_series_limit_or_a_pass_below_it() {
        // With the lead the safe game (limit 24) beats the risky Hand game
        // (limit 40) although the single game would take the risk.
        let (safe, risky) = ahead();
        // Make the risky game the single-game choice: it has the higher mean.
        let plan = bidding_plan(safe, risky, 24, 40);
        let s = standing([100, 0, 0], 0);
        let found = bid(&s, &plan, 30, Action::Hold).expect("30 is beyond the series limit");
        assert_eq!(found.kind, SeriesDecisionKind::Bid);
        assert_eq!(found.reason, SeriesReason::Safety);
        assert!(bid(&s, &plan, 20, Action::Bid(36)).is_some());
        assert_eq!(
            bid(&s, &plan, 20, Action::Bid(22)),
            None,
            "within both limits"
        );
        assert_eq!(bid(&s, &plan, 30, Action::Pass), None);
        // Far behind the risky Hand game (limit 40) is the series choice and the
        // single game stops at 18: passing above 18 is the wrong side.
        let (safe, risky) = behind();
        let plan = bidding_plan(safe, risky, 18, 40);
        let s = standing([0, 100, 100], 0);
        let found = bid(&s, &plan, 20, Action::Pass).expect("passing forgoes the chance");
        assert_eq!(found.reason, SeriesReason::Risk);
        assert_eq!(bid(&s, &plan, 20, Action::Bid(22)), None);
        assert_eq!(bid(&s, &plan, 44, Action::Pass), None, "beyond both limits");
    }

    #[test]
    fn a_pass_is_never_too_risky_and_has_no_chance_as_played() {
        // Far behind, the gamble is worth nothing in the single game (pass),
        // and only it can still win the series.
        let safe = outcomes(&[(1.0, 40)]);
        let risky = outcomes(&[(0.25, 150), (0.75, -60)]);
        let plan = bidding_plan(safe, risky, 0, 40);
        let s = standing([0, 100, 100], 0);
        let found = bid(&s, &plan, 20, Action::Pass).expect("only the gamble was left");
        assert_eq!(found.reason, SeriesReason::Risk);
        assert_eq!((found.own, found.better), (None, Chance::Open));
    }

    #[test]
    fn passing_on_is_not_advised_where_the_safe_game_keeps_the_lead_too() {
        let (safe, risky) = ahead();
        let plan = bidding_plan(safe, risky, 24, 40);
        let s = standing([100, 0, 0], 0);
        assert_eq!(bid(&s, &plan, 20, Action::Pass), None);
    }
}
