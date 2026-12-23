// SPDX-License-Identifier: EUPL-1.2

//! Permitted series context and an exact first-place evaluator for reference
//! cases (`docs/series-objective.md`). The context is built only from public
//! score-sheet bookkeeping; it carries no deal, seed or card information.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::series::ScoreSheet;
use crate::session::{PlayerId, SeriesLength, Session};

/// Public state of a finite series from the stable players' point of view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesContext {
    /// Configured number of games, thrown-in deals included.
    pub length: u16,
    /// Settled games so far, thrown-in deals included.
    pub completed: u32,
    /// Games still to settle; the game in progress counts as remaining.
    pub remaining: u32,
    /// Public Seeger-Fabian totals per stable player (index: [`PlayerId`]).
    pub totals: [i32; 3],
    /// Points each player trails the best total (0 for every leader).
    pub gaps: [i32; 3],
    /// Rank per player, from 1; tied players share the better rank.
    pub position: [u8; 3],
    /// Dealer of the game in progress (or the next one).
    pub dealer: PlayerId,
    /// Player to act now; `None` between games or after the series.
    pub acting: Option<PlayerId>,
}

/// What the score sheet shows of the standing in a fixed-length series
/// (#796): the gap of each player to first place, the games left and, with
/// the coach on, the learner's chance of finishing first in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesStanding {
    /// Games left, the game in progress included (0 once the series is over).
    pub games_left: u32,
    /// Points each player trails the best total (index: [`PlayerId`]).
    pub gaps: [i32; 3],
    /// The learner's chance of finishing first; `None` with the coach off or
    /// once the series is over. Never a number.
    pub chance: Option<skat_analysis::series_odds::Chance>,
}

impl SeriesContext {
    /// The standing the score sheet shows; the chance only `with_chance`.
    pub fn sheet_standing(&self, with_chance: bool) -> SeriesStanding {
        SeriesStanding {
            games_left: self.remaining,
            gaps: self.gaps,
            chance: if with_chance {
                self.first_place_chance(PlayerId::HUMAN)
            } else {
                None
            },
        }
    }

    /// Context of a running series; `None` for Free play (no finite
    /// horizon) and for isolated practice attempts.
    pub fn from_session(session: &Session) -> Option<SeriesContext> {
        if session.is_practice() {
            return None;
        }
        let finished = session.series_result().is_some();
        let acting = session
            .game
            .current_seat()
            .map(|seat| PlayerId::on_seat(seat, session.dealer))
            .filter(|_| !finished);
        Self::new(
            session.config().series,
            session.sheet(),
            session.dealer,
            acting,
            finished,
        )
    }

    /// Context from the score sheet and the public rotation.
    pub fn new(
        series: SeriesLength,
        sheet: &ScoreSheet,
        dealer: PlayerId,
        acting: Option<PlayerId>,
        finished: bool,
    ) -> Option<SeriesContext> {
        let SeriesLength::Fixed(length) = series else {
            return None;
        };
        let completed = sheet.records.len() as u32;
        let totals = sheet.totals();
        let best = totals.into_iter().max().unwrap_or(0);
        Some(SeriesContext {
            length,
            completed,
            remaining: if finished {
                0
            } else {
                u32::from(length).saturating_sub(completed)
            },
            totals,
            gaps: totals.map(|t| best - t),
            position: totals.map(|t| 1 + totals.iter().filter(|&&o| o > t).count() as u8),
            dealer,
            acting,
        })
    }

    /// The standing seen from `own` for the series-aware advice (#778): the
    /// totals by seat of the game in progress and the games after it.
    /// `None` if no game is in progress.
    pub fn standing(&self, own: PlayerId) -> Option<skat_analysis::series_odds::Standing> {
        if self.remaining == 0 {
            return None;
        }
        let mut totals = [0; 3];
        for player in PlayerId::ALL {
            totals[player.seat(self.dealer).index()] = self.totals[player.0 as usize];
        }
        Some(skat_analysis::series_odds::Standing {
            totals,
            own: own.seat(self.dealer),
            after: self.remaining - 1,
        })
    }

    /// How good `own`'s chance of finishing first is, in words (#796), from
    /// the same later-game model as the series advice (#778) over every game
    /// still to settle (the game in progress included, nothing assumed about
    /// it). `None` once no game is left.
    pub fn first_place_chance(&self, own: PlayerId) -> Option<skat_analysis::series_odds::Chance> {
        if self.remaining == 0 {
            return None;
        }
        // The model's game in progress is a placeholder that changes nothing:
        // the dealer before this one deals it, so the games to settle follow
        // from the real dealer on.
        let placeholder = PlayerId(((u32::from(self.dealer.0) + 2) % 3) as u8);
        let mut totals = [0; 3];
        for player in PlayerId::ALL {
            totals[player.seat(placeholder).index()] = self.totals[player.0 as usize];
        }
        let standing = skat_analysis::series_odds::Standing {
            totals,
            own: own.seat(placeholder),
            after: self.remaining,
        };
        let nothing = [skat_analysis::series_odds::Change {
            weight: 1.0,
            points: [0; 3],
        }];
        let chances = skat_analysis::series_odds::first_place_chances(&standing, &[&nothing[..]]);
        Some(skat_analysis::series_odds::Chance::of(chances[0]))
    }

    /// Dealer of the `k`-th remaining game (0 = the game in progress).
    pub fn dealer_of(&self, k: u32) -> PlayerId {
        PlayerId(((u32::from(self.dealer.0) + k) % 3) as u8)
    }
}

/// One weighted joint change of the three players' totals in a single game.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// Probability of this change.
    pub probability: f64,
    /// Seeger-Fabian change per player (index: [`PlayerId`]); a thrown-in
    /// deal is `[0; 3]`.
    pub change: [i32; 3],
}

/// Invalid explicit outcome distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistributionError {
    /// The number of games differs from the remaining games.
    GameCount,
    /// A game's probabilities are negative or do not sum to 1.
    NotNormalised,
}

/// Exact probability of finishing first per player, given one explicit joint
/// distribution per remaining game (games independent of each other).
/// Players tied for first share it equally, so the result sums to 1.
/// For reference cases only; it is not a model.
pub fn first_place_probability(
    context: &SeriesContext,
    games: &[Vec<Outcome>],
) -> Result<[f64; 3], DistributionError> {
    if games.len() != context.remaining as usize {
        return Err(DistributionError::GameCount);
    }
    let mut states = BTreeMap::from([(context.totals, 1.0_f64)]);
    for game in games {
        let sum: f64 = game.iter().map(|o| o.probability).sum();
        if game.iter().any(|o| o.probability < 0.0) || (sum - 1.0).abs() > 1e-9 {
            return Err(DistributionError::NotNormalised);
        }
        let mut next = BTreeMap::new();
        for (totals, p) in &states {
            for o in game {
                let t = core::array::from_fn(|i| totals[i] + o.change[i]);
                *next.entry(t).or_insert(0.0) += p * o.probability;
            }
        }
        states = next;
    }
    let mut first = [0.0; 3];
    for (totals, p) in states {
        let best = totals.into_iter().max().unwrap_or(0);
        let leaders = totals.iter().filter(|&&t| t == best).count() as f64;
        for i in (0..3).filter(|&i| totals[i] == best) {
            first[i] += p / leaders;
        }
    }
    Ok(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::GameRecord;
    use crate::{Opponents, SessionConfig};

    fn ctx(totals: [i32; 3], remaining: u32) -> SeriesContext {
        let mut sheet = ScoreSheet::default();
        sheet.push(GameRecord {
            number: 1,
            dealer: PlayerId(2),
            declarer: None,
            contract: None,
            bid: 0,
            result: None,
            points: totals,
            totals: [0; 3],
        });
        let mut c = SeriesContext::new(
            SeriesLength::Fixed(1 + remaining as u16),
            &sheet,
            PlayerId(0),
            None,
            false,
        )
        .unwrap();
        c.completed = 1;
        c
    }

    fn game(outcomes: &[(f64, [i32; 3])]) -> Vec<Outcome> {
        outcomes
            .iter()
            .map(|&(probability, change)| Outcome {
                probability,
                change,
            })
            .collect()
    }

    fn mean(g: &[Outcome], player: usize) -> f64 {
        g.iter()
            .map(|o| o.probability * f64::from(o.change[player]))
            .sum()
    }

    #[test]
    fn early_series_is_open() {
        let c = ctx([0, 0, 0], 2);
        let g = game(&[(0.5, [10, -5, -5]), (0.5, [-5, 10, -5])]);
        let p = first_place_probability(&c, &[g.clone(), g]).unwrap();
        // Totals reach player 0: 20 (1/4), 5 (1/2: 10-5), -10 (1/4).
        assert_eq!(p[2], 0.0);
        assert_eq!(p[0], p[1]);
        assert_eq!(p[0] + p[1], 1.0);
        assert_eq!(p[0], 0.5);
    }

    #[test]
    fn deficit_late_prefers_risk_over_expected_points() {
        let c = ctx([-60, 40, 0], 1);
        assert_eq!(c.gaps, [100, 0, 40]);
        assert_eq!(c.position, [3, 1, 2]);
        let risky = game(&[(0.25, [150, 0, 0]), (0.75, [-50, 0, 0])]);
        // The safe option has the higher mean and still never wins.
        let safe = game(&[(1.0, [40, 0, 0])]);
        assert!(mean(&safe, 0) > mean(&risky, 0));
        let p_safe = first_place_probability(&c, &[safe]).unwrap()[0];
        let p_risky = first_place_probability(&c, &[risky]).unwrap()[0];
        assert_eq!(p_safe, 0.0);
        assert_eq!(p_risky, 0.25);
    }

    #[test]
    fn comfortable_lead_prefers_safe() {
        let c = ctx([100, 0, 0], 1);
        let safe = game(&[(1.0, [20, 0, 0])]);
        let risky = game(&[(0.5, [200, 0, 0]), (0.5, [-120, 0, 0])]);
        assert!(mean(&risky, 0) > mean(&safe, 0));
        assert_eq!(first_place_probability(&c, &[safe]).unwrap()[0], 1.0);
        assert_eq!(first_place_probability(&c, &[risky]).unwrap()[0], 0.5);
    }

    #[test]
    fn ties_share_first_place() {
        let c = ctx([10, 10, 0], 1);
        assert_eq!(c.position, [1, 1, 3]);
        let p = first_place_probability(&c, &[game(&[(1.0, [0, 0, 0])])]).unwrap();
        assert_eq!(p, [0.5, 0.5, 0.0]);
        let p = first_place_probability(&c, &[game(&[(1.0, [-10, -10, -10])])]).unwrap();
        assert_eq!(p, [0.5, 0.5, 0.0]);
        let c = ctx([0, 0, 0], 1);
        let p = first_place_probability(&c, &[game(&[(1.0, [0, 0, 0])])]).unwrap();
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn last_game_and_finished_series() {
        let c = ctx([5, 0, 0], 1);
        let p =
            first_place_probability(&c, &[game(&[(0.5, [-10, 0, 0]), (0.5, [0, 0, 0])])]).unwrap();
        assert_eq!(p, [0.5, 0.25, 0.25]);
        let mut done = c.clone();
        done.remaining = 0;
        assert_eq!(
            first_place_probability(&done, &[]).unwrap(),
            [1.0, 0.0, 0.0]
        );
        assert_eq!(
            first_place_probability(&done, &[game(&[(1.0, [0; 3])])]),
            Err(DistributionError::GameCount)
        );
        assert_eq!(
            first_place_probability(&c, &[game(&[(0.5, [0; 3])])]),
            Err(DistributionError::NotNormalised)
        );
    }

    #[test]
    fn einpassen_counts_as_a_game_without_points() {
        let mut sheet = ScoreSheet::default();
        sheet.push(GameRecord {
            number: 1,
            dealer: PlayerId(2),
            declarer: None,
            contract: None,
            bid: 0,
            result: None,
            points: [0; 3],
            totals: [0; 3],
        });
        let c =
            SeriesContext::new(SeriesLength::Fixed(3), &sheet, PlayerId(0), None, false).unwrap();
        assert_eq!((c.completed, c.remaining, c.totals), (1, 2, [0; 3]));
        assert_eq!(c.position, [1, 1, 1]);
        // A thrown-in deal is an explicit zero outcome.
        let thrown = game(&[(1.0, [0; 3])]);
        let p = first_place_probability(&c, &[thrown.clone(), thrown]).unwrap();
        assert!((p[0] - 1.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn dealer_rotates_through_remaining_games() {
        let c = ctx([0; 3], 3);
        assert_eq!(
            (0..4).map(|k| c.dealer_of(k).0).collect::<Vec<_>>(),
            [0, 1, 2, 0]
        );
    }

    fn session(seed: u64, series: SeriesLength) -> Session {
        Session::new(SessionConfig {
            seed,
            series,
            opponents: Opponents::Levels([crate::Level::Easy; 2]),
            ..SessionConfig::default()
        })
    }

    fn at_human_decision(mut s: Session) -> Session {
        for _ in 0..40 {
            s.run_opponents();
            let view = s.view();
            if view.phase == crate::Phase::Reizen && !view.legal_actions.is_empty() {
                return s;
            }
            while !s.view().legal_actions.is_empty() || s.view().opponent_to_move {
                let view = s.view();
                if view.legal_actions.is_empty() {
                    s.run_opponents();
                } else {
                    s.execute(crate::Command::Act(view.legal_actions[0]))
                        .unwrap();
                }
            }
            s.execute(crate::Command::NextGame).unwrap();
        }
        panic!("no human Reizen decision");
    }

    #[test]
    fn series_standing_is_by_seat_of_the_game_in_progress() {
        let mut c = ctx([-60, 40, 0], 3);
        c.dealer = PlayerId(1);
        // Dealer 1: player 2 is Vorhand, player 0 Mittelhand, player 1 Hinterhand.
        let s = c.standing(PlayerId(0)).unwrap();
        assert_eq!(s.totals, [0, -60, 40]);
        assert_eq!(s.own, skat_core::Seat::Mittelhand);
        assert_eq!(s.after, 2);
        // No game in progress, no standing.
        c.remaining = 0;
        assert_eq!(c.standing(PlayerId(0)), None);
    }

    #[test]
    fn series_advice_job_carries_the_standing_only_in_a_fixed_series() {
        let ask = |series| {
            let mut s = at_human_decision(session(1, series));
            s.execute(crate::Command::RequestBiddingAdvice).unwrap();
            let standing = s.bidding_advice_job().expect("due").standing();
            (standing, s.sheet().records.len() as u32)
        };
        let (fixed, done) = ask(SeriesLength::Fixed(4));
        let fixed = fixed.expect("a fixed series has a standing");
        assert_eq!(fixed.after, 3 - done);
        assert_eq!(ask(SeriesLength::Free).0, None);
    }

    #[test]
    fn free_play_has_no_context() {
        assert_eq!(
            SeriesContext::from_session(&session(1, SeriesLength::Free)),
            None
        );
    }

    #[test]
    fn hidden_deal_substitution_leaves_context_unchanged() {
        let a = session(1, SeriesLength::Fixed(6));
        let b = session(2, SeriesLength::Fixed(6));
        assert_ne!(a.view().hand, b.view().hand);
        let (ca, cb) = (
            SeriesContext::from_session(&a).unwrap(),
            SeriesContext::from_session(&b).unwrap(),
        );
        assert_eq!(ca, cb);
        assert_eq!((ca.length, ca.completed, ca.remaining), (6, 0, 6));
        assert_eq!(ca.dealer, PlayerId(2));
        // Mittelhand opens the bidding.
        assert_eq!(ca.acting, Some(PlayerId(1)));
        let json = serde_json::to_string(&ca).unwrap();
        assert_eq!(serde_json::from_str::<SeriesContext>(&json).unwrap(), ca);
    }

    fn coach(level: crate::CoachLevel) -> crate::Command {
        crate::Command::SetCoach(crate::CoachSettings {
            level,
            warnings: false,
            show_figures: true,
            focus: None,
        })
    }

    #[test]
    fn score_sheet_standing_shows_gaps_and_games_left_in_a_fixed_series_only() {
        let mut s = session(3, SeriesLength::Fixed(4));
        let standing = s.series_standing().expect("a fixed series has a standing");
        assert_eq!((standing.games_left, standing.gaps), (4, [0; 3]));
        // Free play and practice show no series context.
        assert_eq!(session(3, SeriesLength::Free).series_standing(), None);
        let recording = s.export_current_recording_privileged().unwrap();
        assert_eq!(
            s.start_practice(&recording).unwrap().series_standing(),
            None
        );
        // After a game the gaps follow the totals and the games left shrink.
        s = at_human_decision(s);
        let done = s.sheet().records.len() as u32;
        let standing = s.series_standing().unwrap();
        assert_eq!(standing.games_left, 4 - done);
        let totals = s.sheet().totals();
        let best = totals.into_iter().max().unwrap();
        assert_eq!(standing.gaps, totals.map(|t| best - t));
    }

    #[test]
    fn the_first_place_chance_is_words_and_only_with_the_coach_on() {
        let mut s = session(3, SeriesLength::Fixed(4));
        s.execute(coach(crate::CoachLevel::Off)).unwrap();
        assert_eq!(s.series_standing().unwrap().chance, None);
        s.execute(coach(crate::CoachLevel::OnRequest)).unwrap();
        // Level at the start: no player has the advantage.
        assert_eq!(
            s.series_standing().unwrap().chance,
            Some(skat_analysis::series_odds::Chance::Open)
        );
        // The wire form carries a word, never a number.
        let json = serde_json::to_value(s.series_standing().unwrap()).unwrap();
        assert_eq!(json["chance"], "Open");
    }

    #[test]
    fn the_chance_follows_the_lead_and_the_games_left() {
        let words = |totals: [i32; 3], remaining: u32| {
            let mut c = ctx(totals, remaining);
            c.dealer = PlayerId(0);
            c.first_place_chance(PlayerId(0))
        };
        use skat_analysis::series_odds::Chance;
        assert_eq!(words([300, 0, 0], 2), Some(Chance::Good));
        assert_eq!(words([-300, 0, 0], 1), Some(Chance::Low));
        assert_eq!(words([0, 0, 0], 0), None, "nothing left to play");
    }
}
