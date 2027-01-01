# Strength run against `strong-rules` (#804)

Validation deals 12000-13199 (1,200). Binary of commit 52eee680 (bidding with the Null margin of 40), deals from index 12000,
number fixed before the run. Result: the lower bound of -1 point per
seat-game is met (+3.81).

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

## Engines

- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-points`: `strong-points` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-rules`: `strong-rules` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only

## Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | strong | +23.30 | [+22.15, +24.46] | 1 |
| 2 | strong-rules | +17.77 | [+16.40, +19.14] | 1 |

Not ranked (no complete deal): strong-points

## Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| strong | strong-rules | 1200 / 1200 | 0 | complete | +5.53 [+3.81, +7.25] |

Missing pairs: none.

## Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| strong | 3267 | 79.6 % | 55.2 | 7294 | 24.4 % | 9.8 |
| strong-rules | 3789 | 73.3 % | 34.0 | 6818 | 23.1 % | 9.2 |

## Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Null won | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| strong | 3267 | 6.2 % | 53.7 % | 39.8 % | 54.0 % | 16.7 % | 1.3 % | 0.6 % | 0.0 % | 0.0 % | 7533 (28.0 %) | 144 / 10800 |
| strong-rules | 3789 | 0.0 % | 0.0 % | 14.4 % | 85.6 % | 0.1 % | 0.0 % | 0.0 % | 0.0 % | 0.2 % | 7011 (23.9 %) | 144 / 10800 |

## Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| strong | 98 | 7294 | 1.3 % | 48 | 31.2 % | 4 | 8.3 % | 149.0 |
| strong-rules | 130 | 6818 | 1.9 % | 180 | 22.2 % | 20 | 11.1 % | 180.3 |

Timed-out deals in total: 0.
