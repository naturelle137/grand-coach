# Declaration advice agreement (#741)

Advice: 16 sampled distributions, seed 1000+n. Reference: 64 distributions, seed 9000+n, same double-dummy engine. Counting: `policy::choose_game` on the ten cards played.

| Hand | Advice | Win % | Value | Overbid % | Reference | Counting | Agrees |
|---|---|---|---|---|---|---|---|
| seed 0 Hand | Null | 0 | 35-35 vs 18 | 0 | Null | Karo | yes |
| seed 1 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Karo | yes |
| seed 2 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Pik | yes |
| seed 3 Hand | Null | 3 | 35-35 vs 18 | 0 | Null | Kreuz | yes |
| seed 4 pickup | Karo | 76 | 18-18 vs 18 | 0 | Karo | Karo | yes |
| seed 5 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Herz | yes |
| seed 6 Hand | Null | 11 | 35-35 vs 18 | 0 | Null | Pik | yes |
| seed 7 pickup | Pik | 50 | 22-33 vs 18 | 0 | Pik | Pik | yes |
| seed 8 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Pik | yes |
| seed 9 Hand | Herz | 8 | 30-40 vs 18 | 0 | Karo | Karo | no |
| seed 10 pickup | Null | 4 | 23-23 vs 18 | 0 | Null | Karo | yes |
| seed 11 pickup | Pik | 100 | 33-33 vs 18 | 0 | Pik | Pik | yes |
| seed 12 Hand | Karo | 0 | 27-36 vs 18 | 0 | Null | Karo | no (close) |
| seed 13 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Karo | yes |
| seed 14 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Kreuz | yes |
| seed 15 Hand | Null | 0 | 35-35 vs 18 | 0 | Null | Kreuz | yes |
| seed 16 pickup | Karo | 94 | 18-27 vs 18 | 0 | Karo | Karo | yes |
| seed 17 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Herz | yes |
| seed 18 Hand | Karo | 5 | 27-36 vs 18 | 0 | Karo | Pik | yes |
| seed 19 pickup | Null | 12 | 23-23 vs 18 | 0 | Null | Herz | yes |
| seed 20 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Karo | yes |
| seed 21 Hand | Null | 0 | 35-35 vs 18 | 0 | Null | Pik | yes |
| seed 22 pickup | Grand | 90 | 48-72 vs 18 | 0 | Herz | Herz | no |
| seed 23 pickup | Karo | 91 | 18-18 vs 18 | 0 | Karo | Karo | yes |
| seed 24 Hand | Pik | 48 | 33-44 vs 18 | 0 | Pik | Pik | yes |
| seed 25 pickup | Grand | 100 | 72-96 vs 18 | 0 | Grand | Grand | yes |
| seed 26 pickup | Null | 0 | 23-23 vs 18 | 0 | Null | Herz | yes |
| seed 27 Hand | Null | 0 | 35-35 vs 18 | 0 | Karo | Herz | no (close) |
| seed 28 pickup | Null | 31 | 23-23 vs 18 | 0 | Null | Pik | yes |
| seed 29 pickup | Karo | 0 | 18-27 vs 18 | 0 | Karo | Karo | yes |
| Grand hand Hand | Grand Schneider | 100 | 192-192 vs 18 | 0 | Grand Schneider | Grand | yes |
| Null hand Hand | Null Ouvert | 100 | 59-59 vs 18 | 0 | Null Ouvert | Null | yes |
| Grand hand pickup | Grand | 100 | 168-168 vs 18 | 0 | Grand | Grand | yes |
| Null hand pickup | Null Ouvert | 100 | 46-46 vs 18 | 0 | Null Ouvert | Null | yes |

Agreement with the reference run: 30 of 34. Same game as the counting rule: 13 of 34.

## Disagreements with the reference run

- seed 9 Hand: advice Herz (-118.4 points in the reference run: clearly weaker), reference best Karo (-107.2)
- seed 12 Hand: advice Karo (-120.0 points in the reference run: close), reference best Null (-120.0)
- seed 22 pickup: advice Grand (71.6 points in the reference run: clearly weaker), reference best Herz (76.8)
- seed 27 Hand: advice Null (-120.0 points in the reference run: close), reference best Karo (-115.2)
