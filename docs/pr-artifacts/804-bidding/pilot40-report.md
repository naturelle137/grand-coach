# Pilot with the Null margin of 40 (#804)

Validation deals 20000-20099, Strong against Medium, binary of commit 52eee680.

## Strength ladder

Suite `validation`, whole games (Reizen to the last trick), Kontra/Re on, 6 games per deal (every seat rotation, paired deals). Points are Seeger-Fabian points per seat-game.

### Engines

- `strong`: `strong` – 24 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only
- `medium`: `medium` – 6 samples, 100000000 nodes/task, temperature 0, forget 0, analysis in card play and Re only

### Ranking

Points per seat-game, equally weighted over the engine's opponents (so it depends on the field); the 95 % interval combines the per-pair standard errors of paired deals. Head-to-head evidence is in the pair table.

| Rank | Engine | Points/seat-game | 95 % interval | Opponents |
|---|---|---|---|---|
| 1 | strong | +27.56 | [+23.75, +31.37] | 1 |
| 2 | medium | +20.80 | [+16.31, +25.30] | 1 |

### Pairs

Difference = A minus B in points per seat-game, mean of per-deal differences. Deals done include timed-out deals (retried once), which have no outcome and are excluded from the statistics; they are listed with their seeds below.

| A | B | Deals done / declared | Timeouts | Status | A − B [95 %] |
|---|---|---|---|---|---|
| strong | medium | 100 / 100 | 0 | complete | +6.76 [+1.89, +11.63] |

Missing pairs: none.

### Declarer and defender

Pooled over all pairs of the engine.

| Engine | Declarer games | Won | Points/declarer game | Defender games | Won | Points/defender game |
|---|---|---|---|---|---|---|
| strong | 275 | 86.5 % | 72.9 | 586 | 20.3 % | 8.1 |
| medium | 299 | 76.9 % | 50.2 | 562 | 16.5 % | 6.6 |

### Contract mix and passes

Contract rates over declarer games; Schneider/Schwarz mean announced, not achieved; Hand and Ouvert overlap the contract bins; Überreizt = declarer games lost by overbidding. Pass rate over all Reizen actions.

| Engine | Declarer games | Null | Null won | Grand | Suit | Hand | Ouvert | Schneider | Schwarz | Überreizt | Passes | Thrown in |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| strong | 275 | 3.6 % | 70.0 % | 37.5 % | 58.9 % | 14.9 % | 0.7 % | 0.0 % | 0.0 % | 0.0 % | 625 (32.1 %) | 26 / 900 |
| medium | 299 | 5.4 % | 50.0 % | 35.5 % | 59.2 % | 14.7 % | 1.3 % | 0.0 % | 0.0 % | 0.0 % | 601 (29.1 %) | 26 / 900 |

### Kontra and Re

Pooled over all pairs of the engine. Kontra rate = Kontra said per defender game; Kontra faced = declarer games in which a defender said Kontra; declarer win rate and swing (mean absolute points) over the declarer games that faced Kontra; Re rate = Re said per Kontra faced.

| Engine | Kontra said | Defender games | Kontra rate | Kontra faced | Declarer won after Kontra | Re said | Re rate | Swing of games with Kontra |
|---|---|---|---|---|---|---|---|---|
| strong | 6 | 586 | 1.0 % | 1 | 100.0 % | 0 | 0.0 % | 122.0 |
| medium | 0 | 562 | 0.0 % | 5 | 20.0 % | 1 | 20.0 % | 197.2 |

Timed-out deals in total: 0.
