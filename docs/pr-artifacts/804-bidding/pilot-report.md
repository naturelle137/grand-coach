# Strength ladder

Validation deals 20000-20099 (100 per pair), commit 970f007b.

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

## Engines

- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `medium`: `medium` – 6 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `easy`: `easy` – rules of thumb

## Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | strong | +25.91 | [+21.92, +29.90] | 1 |
| 2 | medium | +24.59 | [+21.63, +27.55] | 2 |
| 3 | easy | +15.37 | [+9.88, +20.86] | 1 |

## Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| strong | medium | 100 / 100 | 0 | complete | +5.45 [+0.92, +9.98] |
| medium | easy | 100 / 100 | 0 | complete | +13.35 [+7.94, +18.76] |

Missing pairs: none.

## Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| strong | 284 | 81.7 % | 62.7 | 588 | 23.5 % | 9.4 |
| medium | 565 | 78.8 % | 56.9 | 1197 | 25.3 % | 10.1 |
| easy | 327 | 64.5 % | 25.8 | 567 | 23.8 % | 9.5 |

## Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|---|
| strong | 284 | 6.7 % | 38.0 % | 55.3 % | 14.1 % | 1.1 % | 0.0 % | 0.0 % | 0.0 % | 616 (26.9 %) | 18 / 900 |
| medium | 565 | 5.0 % | 40.4 % | 54.7 % | 14.7 % | 0.9 % | 0.0 % | 0.0 % | 0.2 % | 1235 (23.6 %) | 24 / 1800 |
| easy | 327 | 9.2 % | 39.8 % | 51.1 % | 16.8 % | 1.5 % | 0.0 % | 0.0 % | 0.6 % | 573 (17.0 %) | 6 / 900 |

## Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| strong | 7 | 588 | 1.2 % | 4 | 50.0 % | 3 | 75.0 % | 218.0 |
| medium | 13 | 1197 | 1.1 % | 12 | 58.3 % | 8 | 66.7 % | 226.7 |
| easy | 4 | 567 | 0.7 % | 8 | 37.5 % | 0 | 0.0 % | 165.0 |

Timed-out deals in total: 0.
