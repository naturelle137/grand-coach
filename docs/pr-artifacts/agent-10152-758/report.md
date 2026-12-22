# Strength ladder

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

## Engines

- `rookie`: `rookie` – rules of thumb with mistakes Mistakes { bid: 0.35, game: 0.4, discard: 0.2, kontra: 0.15, card: 0.12 }
- `easy`: `easy` – rules of thumb
- `medium`: `medium` – 6 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `goldfish`: `goldfish` – 24 samples, 100000000 nodes/task, temperature 0, forget 0.5, analysis in card play and Re only
- `neural`: `nn:assets/models/card-play.gcnn@strong` – learned model 6eeb33593eb1e0a8fc91eb2774488a3e9729fb28a45e76b8812e37bf569def75, encoder 2, greedy-policy-1, 4 hidden layers of width 384, choice Policy, fallback 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `neural-strong`: `nn-strong:assets/models/card-play.gcnn` – learned model 6eeb33593eb1e0a8fc91eb2774488a3e9729fb28a45e76b8812e37bf569def75, encoder 2, temperature-policy-1, temperature 0, 4 hidden layers of width 384, choice Level(Strong), fallback 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `hybrid`: `hybrid:assets/models/card-play.gcnn` – experimental hybrid proposals top-2 + rule, model 6eeb33593eb1e0a8fc91eb2774488a3e9729fb28a45e76b8812e37bf569def75, encoder 2, Strong budget/fallback

## Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | neural | +22.88 | [+19.83, +25.93] | 1 |
| 2 | hybrid | +20.25 | [+17.93, +22.58] | 2 |
| 3 | strong | +20.09 | [+17.87, +22.30] | 2 |
| 4 | medium | +15.48 | [+11.89, +19.07] | 1 |
| 5 | goldfish | +11.82 | [+9.12, +14.52] | 2 |

Not ranked (no complete deal): rookie, easy, neural-strong

## Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| medium | hybrid | 200 / 200 | 0 | complete | -5.15 [-8.58, -1.72] |
| strong | goldfish | 200 / 200 | 0 | complete | +9.32 [+5.70, +12.93] |
| strong | hybrid | 200 / 200 | 0 | complete | -1.61 [-3.94, +0.73] |
| goldfish | neural | 200 / 200 | 0 | complete | -11.83 [-15.29, -8.37] |

Missing pairs: none.

## Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| medium | 588 | 72.3 % | 28.4 | 1176 | 23.7 % | 9.5 |
| strong | 1176 | 77.4 % | 41.2 | 2352 | 25.3 % | 10.1 |
| goldfish | 1176 | 67.8 % | 17.1 | 2352 | 23.9 % | 9.6 |
| neural | 588 | 80.6 % | 47.0 | 1176 | 28.8 % | 11.5 |
| hybrid | 1176 | 77.9 % | 42.0 | 2352 | 25.0 % | 10.0 |

## Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|
| medium | 588 | 0.0 % | 11.2 % | 88.8 % | 0.5 % | 0.0 % | 0.0 % | 0.0 % | 1212 (24.4 %) | 24 / 1800 |
| strong | 1176 | 0.0 % | 11.2 % | 88.8 % | 0.5 % | 0.0 % | 0.0 % | 0.0 % | 2424 (24.4 %) | 48 / 3600 |
| goldfish | 1176 | 0.0 % | 11.2 % | 88.8 % | 0.5 % | 0.0 % | 0.0 % | 0.0 % | 2424 (24.4 %) | 48 / 3600 |
| neural | 588 | 0.0 % | 11.2 % | 88.8 % | 0.5 % | 0.0 % | 0.0 % | 0.0 % | 1212 (24.4 %) | 24 / 1800 |
| hybrid | 1176 | 0.0 % | 11.2 % | 88.8 % | 0.5 % | 0.0 % | 0.0 % | 0.0 % | 2424 (24.4 %) | 48 / 3600 |

## Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| medium | 54 | 1176 | 4.6 % | 54 | 31.5 % | 6 | 11.1 % | 183.3 |
| strong | 108 | 2352 | 4.6 % | 108 | 49.1 % | 18 | 16.7 % | 174.7 |
| goldfish | 108 | 2352 | 4.6 % | 108 | 26.9 % | 19 | 17.6 % | 193.9 |
| neural | 54 | 1176 | 4.6 % | 54 | 38.9 % | 3 | 5.6 % | 179.6 |
| hybrid | 108 | 2352 | 4.6 % | 108 | 46.3 % | 20 | 18.5 % | 179.9 |

Timed-out deals in total: 0.
