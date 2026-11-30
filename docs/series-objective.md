# Series objective and permitted series context (#92 A)

Reference for the series-aware work of epic #92. It fixes what a series-aware
engine would optimise and which public inputs it may see. It contains no
model, training or integration; code lives in
`crates/skat-app/src/series_context.rs`.

## Objective

The objective is the **probability of finishing first** in a finite series.
Expected final Seeger-Fabian points and expected rank are supporting metrics
only; they never replace or tie-break the objective. A risky line may beat a
safe line with more expected points when the deficit is large, and the safe
line wins with a comfortable lead (both pinned by unit tests).

- **Ties.** Players with equal totals share first place. Each of `k` tied
  players is credited `1/k`, so the three probabilities sum to 1. Ranks use
  competition ranking (`position`: tied players share the better rank).
- **Horizon.** `remaining` counts the game in progress. After the last game
  settles, or once the series is finished, `remaining` is 0. Thrown-in deals
  (Einpassen) count as games with a zero score change, in `completed` and
  `remaining` alike.
- **Players and seats.** Scores belong to the stable players (`PlayerId`).
  Seats rotate with the dealer: the dealer of the `k`-th remaining game is
  the current dealer advanced `k` places, and
  `PlayerId::seat`/`on_seat` map between players and seats.
- **Free series.** Without a finite horizon there is no series context
  (`SeriesContext::from_session` returns `None`); behaviour stays that of a
  single game. Isolated practice attempts also return `None`.

## Permitted series context

`SeriesContext` is built only from `ScoreSheet` bookkeeping and the public
rotation: series length, completed and remaining games, cumulative totals per
stable player, gaps to the best total, position, acting player and dealer.

Excluded inputs: future deals, seeds, concealed cards and future outcomes.
A test substitutes the concealed deal (different seed) and requires an
identical context.

## Exact evaluator for reference cases

`first_place_probability(context, games)` takes one explicit joint
three-player score-change distribution per remaining game (games independent)
and enumerates all combinations exactly. It validates the game count and that
each distribution is normalised. It is a reference tool for tests, not a
model or an estimator for real play.
