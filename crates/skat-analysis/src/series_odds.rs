// SPDX-License-Identifier: EUPL-1.2

//! Probability of finishing first in a fixed-length series (#778,
//! `docs/series-objective.md`): ranks the options of the game in progress by
//! the chance that the learner ends the series first instead of by the single
//! game's expected points.
//!
//! The game in progress is modelled by the sampled outcomes of each option
//! ([`Change`]); the games after it by the per-seat score table of
//! `series_model_data`, the same table and the same drawn paths for
//! every option so that options differ only in the game in progress. Only the
//! public standings enter; no hidden card does.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use skat_core::Seat;

use crate::series_model_data::{DEALS, DECLARER_GAMES, THROWN_IN};

/// Later games drawn per evaluation. With no later game the result is exact.
pub const PATHS: usize = 2048;
/// A series option must beat the single-game choice by at least this much
/// first-place probability to replace it.
pub const MIN_GAIN: f64 = 0.01;
/// From this first-place probability on the chance is called good.
pub const GOOD_CHANCE: f64 = 0.5;
/// From this first-place probability on (below [`GOOD_CHANCE`]) it is open.
pub const OPEN_CHANCE: f64 = 0.2;
/// Seed of the later-game paths (they depend on nothing else).
const PATH_SEED: u64 = 0x5e71_e5a0_d575;

/// One weighted joint score change of the game in progress, by seat.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Change {
    /// Weight of the sampled distribution (not normalised).
    pub weight: f64,
    /// Seeger-Fabian points per seat of the game in progress.
    pub points: [i32; 3],
}

/// Public standing of the series, seen from the advised seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Standing {
    /// Series totals per seat of the game in progress (`Seat::index`).
    pub totals: [i32; 3],
    /// The advised player's seat.
    pub own: Seat,
    /// Games after the one in progress.
    pub after: u32,
}

/// How good the chance of finishing first is, in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Chance {
    /// At least [`GOOD_CHANCE`].
    Good,
    /// At least [`OPEN_CHANCE`].
    Open,
    /// Below [`OPEN_CHANCE`].
    Low,
}

impl Chance {
    /// The words for a first-place probability.
    pub fn of(probability: f64) -> Chance {
        if probability >= GOOD_CHANCE {
            Chance::Good
        } else if probability >= OPEN_CHANCE {
            Chance::Open
        } else {
            Chance::Low
        }
    }
}

/// How the advised player stands in the series.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Gap {
    /// Points behind the best other player.
    Behind(u32),
    /// Points ahead of the best other player.
    Ahead(u32),
    /// Level with the best other player.
    Level,
}

impl Standing {
    /// The gap to first place (behind) or to the runner-up (ahead).
    pub fn gap(&self) -> Gap {
        let own = self.totals[self.own.index()];
        let best_other = (0..3)
            .filter(|&i| i != self.own.index())
            .map(|i| self.totals[i])
            .max()
            .unwrap_or(own);
        match own.cmp(&best_other) {
            std::cmp::Ordering::Less => Gap::Behind((best_other - own) as u32),
            std::cmp::Ordering::Greater => Gap::Ahead((own - best_other) as u32),
            std::cmp::Ordering::Equal => Gap::Level,
        }
    }
}

/// Score changes of the games after the game in progress, summed per seat of
/// the game in progress, one row per drawn path. Seats rotate: in the `k`-th
/// later game the player on seat `s` of the game in progress sits on seat
/// `s - k` (the dealer moves on by one place).
fn later_paths(after: u32) -> Vec<[i32; 3]> {
    if after == 0 {
        return vec![[0; 3]];
    }
    let games: u32 = DECLARER_GAMES
        .iter()
        .map(|g| g.iter().map(|&(_, n)| n).sum::<u32>())
        .sum();
    debug_assert_eq!(games + THROWN_IN, DEALS);
    let total = games + THROWN_IN;
    let mut rng = ChaCha8Rng::seed_from_u64(PATH_SEED ^ u64::from(after));
    (0..PATHS)
        .map(|_| {
            let mut sum = [0i32; 3];
            for k in 1..=after as usize {
                let mut pick = (rng.next_u64() % u64::from(total)) as u32;
                if pick < THROWN_IN {
                    continue;
                }
                pick -= THROWN_IN;
                'seat: for (position, table) in DECLARER_GAMES.iter().enumerate() {
                    for &(points, n) in *table {
                        if pick < n {
                            let declarer = (position + k) % 3;
                            for (seat, total) in sum.iter_mut().enumerate() {
                                if seat == declarer {
                                    *total += points;
                                } else if points < 0 {
                                    *total += 40;
                                }
                            }
                            break 'seat;
                        }
                        pick -= n;
                    }
                }
            }
            sum
        })
        .collect()
}

/// Probability of the advised player finishing first, per option (each a
/// weighted set of outcomes of the game in progress); players tied for first
/// share it equally. Options without outcomes get 0.
pub fn first_place_chances(standing: &Standing, options: &[&[Change]]) -> Vec<f64> {
    let paths = later_paths(standing.after);
    let own = standing.own.index();
    options
        .iter()
        .map(|changes| {
            let total: f64 = changes.iter().map(|c| c.weight).sum();
            if changes.is_empty() || total <= 0.0 {
                return 0.0;
            }
            let mut chance = 0.0;
            for change in *changes {
                let mut sum = 0.0;
                for path in &paths {
                    let totals: [i32; 3] =
                        core::array::from_fn(|i| standing.totals[i] + change.points[i] + path[i]);
                    let best = totals.into_iter().max().unwrap_or(0);
                    if totals[own] == best {
                        sum += 1.0 / totals.iter().filter(|&&t| t == best).count() as f64;
                    }
                }
                chance += change.weight * sum / paths.len() as f64;
            }
            chance / total
        })
        .collect()
}

/// The option with the highest first-place probability, or `base` (the
/// single-game choice) unless another option beats it by [`MIN_GAIN`].
/// Returns the chosen index and every option's probability.
pub fn pick(standing: &Standing, options: &[&[Change]], base: usize) -> (usize, Vec<f64>) {
    let chances = first_place_chances(standing, options);
    let best = (0..chances.len()).fold(
        base,
        |best, i| if chances[i] > chances[best] { i } else { best },
    );
    let chosen = if chances[best] - chances[base] >= MIN_GAIN {
        best
    } else {
        base
    };
    (chosen, chances)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing(totals: [i32; 3], after: u32) -> Standing {
        Standing {
            totals,
            own: Seat::Vorhand,
            after,
        }
    }

    fn sure(points: i32) -> Vec<Change> {
        vec![Change {
            weight: 1.0,
            points: [points, 0, 0],
        }]
    }

    fn gamble(win: f64, up: i32, down: i32) -> Vec<Change> {
        vec![
            Change {
                weight: win,
                points: [up, 0, 0],
            },
            Change {
                weight: 1.0 - win,
                points: [down, 0, 0],
            },
        ]
    }

    #[test]
    fn last_game_is_exact_and_ties_share() {
        let s = standing([-60, 40, 0], 0);
        let safe = sure(40);
        let risky = gamble(0.25, 150, -50);
        let c = first_place_chances(&s, &[&safe, &risky]);
        assert_eq!(c, vec![0.0, 0.25]);
        let tie = first_place_chances(&standing([0, 10, 0], 0), &[&sure(10)]);
        assert_eq!(tie, vec![0.5]);
    }

    #[test]
    fn far_behind_prefers_risk_and_a_lead_prefers_safety() {
        let safe = sure(40);
        let risky = gamble(0.25, 150, -50);
        let (pick_behind, _) = pick(&standing([-60, 40, 0], 0), &[&safe, &risky], 0);
        assert_eq!(pick_behind, 1);
        let safe = sure(20);
        let risky = gamble(0.5, 200, -120);
        let (pick_ahead, _) = pick(&standing([100, 0, 0], 0), &[&safe, &risky], 1);
        assert_eq!(pick_ahead, 0);
    }

    #[test]
    fn later_games_are_deterministic_and_common_to_all_options() {
        let s = standing([0, 0, 0], 3);
        let a = sure(40);
        let b = sure(40);
        let c = first_place_chances(&s, &[&a, &b]);
        assert_eq!(c[0], c[1]);
        assert_eq!(c, first_place_chances(&s, &[&a, &b]));
        assert!(c[0] > 0.0 && c[0] < 1.0);
    }

    #[test]
    fn gap_and_words() {
        assert_eq!(standing([-60, 40, 0], 1).gap(), Gap::Behind(100));
        assert_eq!(standing([90, 0, 0], 1).gap(), Gap::Ahead(90));
        assert_eq!(standing([0, 0, 0], 1).gap(), Gap::Level);
        assert_eq!(Chance::of(0.6), Chance::Good);
        assert_eq!(Chance::of(0.3), Chance::Open);
        assert_eq!(Chance::of(0.05), Chance::Low);
    }
}
