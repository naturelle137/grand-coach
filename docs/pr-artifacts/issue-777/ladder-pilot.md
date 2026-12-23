<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Classic pre-play from the hand evaluation: ladder pilot (#777)

Command (CPU only, 4 deal threads, release build, 20-core machine):

```sh
cargo run --locked --release -p skat-ai --example ladder -- run --run r777 \
  --deals 50 --pair-deals strong,strong-rules=100 --suite validation --no-classic \
  --engine easy=easy --engine medium=medium --engine strong=strong \
  --engine easy-rules=easy-rules --engine medium-rules=medium-rules \
  --engine strong-rules=strong-rules --only-pair strong,strong-rules \
  --only-pair medium,medium-rules --only-pair easy,easy-rules \
  --only-pair easy,medium --only-pair medium,strong --no-pilot
```

50 deals are 300 whole games per pair (six seatings); Strong against the
rules-of-thumb Strong ran 100 deals (600 games). The `*-rules` engines are the
levels before #777.

Runtime: about 80 min wall for the whole run (chunks of 10 deals: Strong pair
about 1,150 s per chunk with four chunks in parallel, Medium pair about 590 s,
Easy pair about 160 s). Estimate for 1,000 games per pair (167 deals): Strong
pair about 80 min, Medium pairs about 40 min each, Easy pair about 15 min.

Per-decision latency (`latency` example, 10 positions per kind), seconds
median / p90 / max: pickup Easy 0.51/0.65/1.9, Medium 0.57/0.89/2.1, Strong
1.18/1.69/2.5; announcement Strong 0.94/1.36/1.5; Strong card play trick 1
0.42/0.76/2.2.

## Ladder report

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

## Engines

- `easy`: `easy` – rules of thumb
- `medium`: `medium` – 6 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `easy-rules`: `easy-rules` – rules of thumb
- `medium-rules`: `medium-rules` – 6 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong-rules`: `strong-rules` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only

## Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | medium | +20.87 | [+17.70, +24.04] | 3 |
| 2 | strong | +20.81 | [+17.29, +24.33] | 2 |
| 3 | strong-rules | +18.58 | [+14.19, +22.98] | 1 |
| 4 | medium-rules | +18.16 | [+12.70, +23.61] | 1 |
| 5 | easy | +13.38 | [+8.71, +18.05] | 2 |
| 6 | easy-rules | +9.31 | [+1.37, +17.24] | 1 |

## Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| easy | medium | 50 / 50 | 0 | complete | -11.94 [-20.53, -3.34] |
| easy | easy-rules | 50 / 50 | 0 | complete | +6.15 [-1.76, +14.05] |
| medium | strong | 50 / 50 | 0 | complete | -2.72 [-8.78, +3.34] |
| medium | medium-rules | 50 / 50 | 0 | complete | +2.20 [-4.16, +8.56] |
| strong | strong-rules | 100 / 100 | 0 | complete | +1.31 [-2.72, +5.35] |

Missing pairs: none.

## Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| easy | 300 | 64.7 % | 13.6 | 600 | 33.2 % | 13.3 |
| medium | 450 | 76.9 % | 42.3 | 900 | 25.3 % | 10.1 |
| strong | 444 | 78.8 % | 43.4 | 888 | 23.6 % | 9.5 |
| easy-rules | 150 | 60.0 % | -0.9 | 300 | 36.0 % | 14.4 |
| medium-rules | 150 | 76.0 % | 35.8 | 300 | 23.3 % | 9.3 |
| strong-rules | 294 | 75.9 % | 39.6 | 588 | 21.6 % | 8.6 |

## Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|---|
| easy | 300 | 1.3 % | 12.7 % | 86.0 % | 6.0 % | 1.3 % | 0.0 % | 0.0 % | 0.0 % | 600 (28.4 %) | 0 / 900 |
| medium | 450 | 0.9 % | 9.3 % | 89.8 % | 3.8 % | 0.9 % | 0.0 % | 0.0 % | 0.2 % | 900 (28.4 %) | 0 / 1350 |
| strong | 444 | 0.9 % | 9.9 % | 89.2 % | 3.4 % | 0.9 % | 0.2 % | 0.0 % | 0.0 % | 906 (27.5 %) | 12 / 1350 |
| easy-rules | 150 | 0.0 % | 6.0 % | 94.0 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % | 300 (28.4 %) | 0 / 450 |
| medium-rules | 150 | 0.0 % | 6.0 % | 94.0 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % | 300 (28.4 %) | 0 / 450 |
| strong-rules | 294 | 0.0 % | 12.2 % | 87.8 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % | 606 (27.0 %) | 12 / 900 |

## Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| easy | 29 | 600 | 4.8 % | 28 | 35.7 % | 0 | 0.0 % | 160.5 |
| medium | 41 | 900 | 4.6 % | 45 | 53.3 % | 5 | 11.1 % | 141.4 |
| strong | 39 | 888 | 4.4 % | 48 | 43.8 % | 4 | 8.3 % | 154.5 |
| easy-rules | 13 | 300 | 4.3 % | 12 | 25.0 % | 0 | 0.0 % | 152.0 |
| medium-rules | 15 | 300 | 5.0 % | 12 | 58.3 % | 3 | 25.0 % | 143.3 |
| strong-rules | 29 | 588 | 4.9 % | 21 | 38.1 % | 2 | 9.5 % | 154.0 |

Timed-out deals in total: 0.
