# Strength run (#804)

Validation deals 10000-11199 (1,200 per pair, fixed before the run), bidding code of
commit 54a88665, before the card-play change of #809. Result: Strong against `strong-rules` meets the lower
bound of -1 point per seat-game, against `strong-points` it misses it (-1.16).

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

## Engines

- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-points`: `strong-points` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-rules`: `strong-rules` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only

## Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | strong | +22.42 | [+21.55, +23.30] | 2 |
| 2 | strong-points | +21.84 | [+20.62, +23.06] | 1 |
| 3 | strong-rules | +20.39 | [+19.18, +21.59] | 1 |

## Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| strong | strong-points | 1200 / 1200 | 0 | complete | +0.51 [-1.16, +2.19] |
| strong | strong-rules | 1200 / 1200 | 0 | complete | +2.10 [+0.41, +3.80] |

Missing pairs: none.

## Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| strong | 6968 | 78.3 % | 52.0 | 14158 | 21.5 % | 8.6 |
| strong-points | 3570 | 78.5 % | 48.8 | 7029 | 21.9 % | 8.8 |
| strong-rules | 3570 | 77.9 % | 44.3 | 7029 | 22.1 % | 8.8 |

## Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|---|
| strong | 6968 | 9.6 % | 40.6 % | 49.8 % | 15.2 % | 1.7 % | 0.3 % | 0.0 % | 0.0 % | 14632 (24.0 %) | 292 / 21600 |
| strong-points | 3570 | 1.1 % | 20.2 % | 78.7 % | 5.0 % | 1.1 % | 0.4 % | 0.0 % | 0.3 % | 7230 (23.3 %) | 146 / 10800 |
| strong-rules | 3570 | 0.1 % | 14.0 % | 85.9 % | 0.4 % | 0.0 % | 0.0 % | 0.0 % | 0.2 % | 7230 (23.3 %) | 146 / 10800 |

## Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| strong | 199 | 14158 | 1.4 % | 110 | 41.8 % | 26 | 23.6 % | 173.3 |
| strong-points | 129 | 7029 | 1.8 % | 176 | 34.7 % | 24 | 13.6 % | 179.4 |
| strong-rules | 125 | 7029 | 1.8 % | 167 | 34.7 % | 26 | 15.6 % | 183.8 |

Timed-out deals in total: 0.
