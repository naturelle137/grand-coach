# Strength run against `strong-points` (#804)

Validation deals 12000-14999 (3,000). Binary of commit 52eee680 (bidding with the Null margin of 40), deals from index 12000,
number fixed before the run. Result: the lower bound of -1 point per
seat-game is met (+2.28).

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

## Engines

- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-points`: `strong-points` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-rules`: `strong-rules` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only

## Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | strong | +22.89 | [+22.13, +23.65] | 1 |
| 2 | strong-points | +19.53 | [+18.66, +20.39] | 1 |

Not ranked (no complete deal): strong-rules

## Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| strong | strong-points | 3000 / 3000 | 1 | complete | +3.37 [+2.28, +4.45] |

Missing pairs: none.

## Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| strong | 8296 | 78.9 % | 53.8 | 18083 | 23.7 % | 9.5 |
| strong-points | 9327 | 74.6 % | 39.5 | 17163 | 23.1 % | 9.2 |

## Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Null won | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| strong | 8296 | 6.3 % | 54.8 % | 41.6 % | 52.1 % | 16.0 % | 1.6 % | 0.4 % | 0.0 % | 0.0 % | 18695 (27.6 %) | 371 / 26991 |
| strong-points | 9327 | 0.7 % | 91.8 % | 20.9 % | 78.5 % | 5.0 % | 0.6 % | 0.3 % | 0.0 % | 0.5 % | 17664 (23.7 %) | 371 / 26991 |

## Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| strong | 265 | 18083 | 1.5 % | 136 | 34.6 % | 10 | 7.4 % | 160.3 |
| strong-points | 380 | 17163 | 2.2 % | 509 | 15.5 % | 29 | 5.7 % | 190.0 |

Timed-out deals in total: 1.

Each was retried once and timed out again; excluded from the statistics.

| Pair | Deal | Seed |
|---|---|---|
| strong--strong-points | 2748 | 6091896584594630600 |
