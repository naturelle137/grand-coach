# 100 seeded hands: old and new bidding answer (#859)

Deals 0–99, the first Reizen decision of one seat (V: answers 18, M: opens, H:
after Mittelhand passed), fixed before the run. Printed by
`cargo test --release -p skat-app --lib bidding_agreement -- --include-ignored --nocapture`,
which also checks that live advice, drill, move rating and review agree.

| | Passe | bids |
|---|---|---|
| Old advice (main) | 0 % | 100 % |
| New advice | 75 % | 25 % |
| Rules-of-thumb player (`policy::choose_game`) | 31 % | 69 % |

**The new advice is much more timid than the rules of thumb.** It follows the
coach's own estimate as the issue asks. That estimate solves card play with
open hands, which #804 found to underrate trump games; the corrected estimate
is #861.

"Rules" is the limit the rules-of-thumb player would bid (0: passes). Old and
new win chances come from different samples.

| Deal | Seat | Ten cards | Old (win) | New (win) | Rules |
|---|---|---|---|---|---|
| 0 | V | Kreuz-Acht Kreuz-Bube Kreuz-Koenig Pik-Acht Pik-Dame Pik-Koenig Herz-Sieben Herz-Bube Herz-Dame Karo-Acht | 22 Pik (8 %) | Passe (4 %) | 0 |
| 1 | M | Kreuz-Acht Kreuz-Neun Kreuz-Zehn Pik-Acht Pik-Neun Pik-Zehn Herz-Koenig Herz-Ass Karo-Acht Karo-Dame | 23 Null (0 %) | Passe (0 %) | 0 |
| 2 | H | Kreuz-Neun Kreuz-Dame Pik-Zehn Pik-Bube Pik-Koenig Herz-Bube Herz-Dame Herz-Ass Karo-Acht Karo-Zehn | 18 Karo (30 %) | Passe (17 %) | 18 |
| 3 | V | Kreuz-Neun Kreuz-Dame Kreuz-Ass Pik-Neun Pik-Bube Pik-Koenig Pik-Ass Herz-Dame Herz-Ass Karo-Ass | 48 Grand (76 %) | 48 Grand (65 %) | 22 |
| 4 | M | Kreuz-Acht Kreuz-Ass Pik-Sieben Pik-Bube Karo-Sieben Karo-Acht Karo-Neun Karo-Zehn Karo-Bube Karo-Dame | 18 Karo (73 %) | 27 Karo Hand (88 %) | 18 |
| 5 | H | Kreuz-Sieben Kreuz-Neun Kreuz-Dame Pik-Ass Herz-Acht Herz-Zehn Herz-Bube Karo-Neun Karo-Zehn Karo-Bube | 36 Kreuz (24 %) | Passe (29 %) | 36 |
| 6 | V | Kreuz-Acht Kreuz-Dame Kreuz-Ass Pik-Bube Pik-Dame Herz-Neun Herz-Zehn Karo-Zehn Karo-Bube Karo-Koenig | 20 Herz (21 %) | Passe (24 %) | 18 |
| 7 | M | Kreuz-Koenig Kreuz-Ass Pik-Acht Pik-Zehn Pik-Bube Pik-Dame Herz-Sieben Karo-Sieben Karo-Acht Karo-Bube | 22 Pik (21 %) | Passe (38 %) | 22 |
| 8 | H | Kreuz-Sieben Kreuz-Bube Kreuz-Dame Kreuz-Koenig Pik-Ass Herz-Acht Herz-Bube Herz-Koenig Karo-Neun Karo-Koenig | 24 Kreuz (36 %) | 24 Kreuz (63 %) | 24 |
| 9 | V | Kreuz-Neun Kreuz-Zehn Kreuz-Dame Kreuz-Koenig Pik-Acht Pik-Ass Herz-Acht Herz-Neun Herz-Ass Karo-Koenig | 23 Null (0 %) | Passe (0 %) | 0 |
| 10 | M | Kreuz-Acht Kreuz-Zehn Kreuz-Bube Pik-Acht Pik-Bube Herz-Sieben Herz-Koenig Karo-Neun Karo-Zehn Karo-Koenig | 27 Karo (27 %) | Passe (19 %) | 27 |
| 11 | H | Kreuz-Acht Kreuz-Neun Kreuz-Koenig Kreuz-Ass Pik-Sieben Herz-Neun Karo-Sieben Karo-Neun Karo-Bube Karo-Dame | 23 Null (16 %) | Passe (5 %) | 0 |
| 12 | V | Kreuz-Acht Kreuz-Koenig Pik-Sieben Pik-Bube Pik-Dame Pik-Koenig Herz-Acht Herz-Zehn Herz-Dame Herz-Ass | 20 Herz (43 %) | Passe (26 %) | 22 |
| 13 | M | Kreuz-Acht Kreuz-Koenig Pik-Sieben Pik-Koenig Herz-Dame Herz-Koenig Karo-Acht Karo-Neun Karo-Bube Karo-Koenig | 23 Null (6 %) | Passe (0 %) | 0 |
| 14 | H | Kreuz-Sieben Kreuz-Bube Pik-Koenig Herz-Neun Herz-Bube Herz-Koenig Herz-Ass Karo-Sieben Karo-Zehn Karo-Dame | 18 Karo (65 %) | 18 Karo (75 %) | 18 |
| 15 | V | Kreuz-Zehn Kreuz-Ass Pik-Sieben Pik-Bube Pik-Dame Herz-Sieben Herz-Neun Herz-Koenig Karo-Sieben Karo-Ass | 20 Herz (42 %) | Passe (25 %) | 20 |
| 16 | M | Kreuz-Sieben Kreuz-Zehn Kreuz-Koenig Kreuz-Ass Pik-Bube Herz-Bube Karo-Sieben Karo-Acht Karo-Neun Karo-Koenig | 27 Karo Hand (100 %) | 27 Karo Hand (94 %) | 18 |
| 17 | H | Kreuz-Bube Kreuz-Koenig Pik-Sieben Pik-Acht Pik-Dame Herz-Ass Karo-Sieben Karo-Acht Karo-Zehn Karo-Ass | 18 Karo (65 %) | Passe (50 %) | 22 |
| 18 | V | Kreuz-Sieben Kreuz-Zehn Pik-Zehn Pik-Bube Pik-Koenig Herz-Sieben Herz-Bube Karo-Zehn Karo-Dame Karo-Koenig | 18 Karo (5 %) | Passe (26 %) | 18 |
| 19 | M | Kreuz-Sieben Kreuz-Acht Kreuz-Zehn Pik-Acht Pik-Bube Pik-Dame Herz-Sieben Herz-Acht Herz-Zehn Herz-Koenig | 23 Null (13 %) | Passe (19 %) | 20 |
| 20 | H | Kreuz-Sieben Kreuz-Neun Kreuz-Ass Pik-Acht Pik-Koenig Herz-Neun Herz-Zehn Karo-Acht Karo-Zehn Karo-Ass | 23 Null (0 %) | Passe (0 %) | 0 |
| 21 | V | Kreuz-Sieben Kreuz-Ass Pik-Zehn Pik-Dame Pik-Ass Karo-Sieben Karo-Acht Karo-Neun Karo-Koenig Karo-Ass | 36 Karo (63 %) | 27 Karo Hand (78 %) | 45 |
| 22 | M | Kreuz-Bube Kreuz-Dame Herz-Sieben Herz-Acht Herz-Bube Herz-Koenig Herz-Ass Karo-Acht Karo-Zehn Karo-Ass | 48 Grand (80 %) | 48 Herz (100 %) | 20 |
| 23 | H | Kreuz-Sieben Kreuz-Zehn Kreuz-Ass Pik-Sieben Pik-Zehn Herz-Sieben Herz-Neun Herz-Dame Karo-Neun Karo-Bube | 23 Null (14 %) | Passe (18 %) | 0 |
| 24 | V | Kreuz-Sieben Kreuz-Zehn Pik-Bube Pik-Koenig Herz-Acht Herz-Zehn Herz-Bube Karo-Sieben Karo-Bube Karo-Koenig | 18 Karo (55 %) | Passe (30 %) | 20 |
| 25 | M | Kreuz-Bube Kreuz-Koenig Pik-Acht Pik-Bube Pik-Ass Herz-Sieben Herz-Neun Herz-Zehn Herz-Koenig Karo-Bube | 72 Grand (93 %) | 96 Grand (88 %) | 30 |
| 26 | H | Kreuz-Zehn Kreuz-Bube Kreuz-Ass Pik-Zehn Pik-Koenig Pik-Ass Herz-Neun Herz-Koenig Karo-Sieben Karo-Bube | 22 Pik (85 %) | 48 Pik (81 %) | 20 |
| 27 | V | Kreuz-Acht Kreuz-Neun Kreuz-Zehn Pik-Acht Pik-Zehn Pik-Bube Herz-Sieben Herz-Acht Herz-Ass Karo-Koenig | 24 Kreuz (24 %) | Passe (16 %) | 0 |
| 28 | M | Kreuz-Neun Kreuz-Koenig Pik-Sieben Pik-Zehn Pik-Bube Pik-Koenig Herz-Neun Karo-Sieben Karo-Neun Karo-Koenig | 23 Null (13 %) | Passe (0 %) | 0 |
| 29 | H | Kreuz-Sieben Kreuz-Koenig Pik-Sieben Pik-Dame Herz-Neun Herz-Zehn Herz-Bube Herz-Dame Karo-Zehn Karo-Ass | 23 Null (0 %) | Passe (33 %) | 30 |
| 30 | V | Kreuz-Dame Pik-Acht Pik-Neun Pik-Koenig Pik-Ass Herz-Zehn Herz-Bube Herz-Koenig Karo-Acht Karo-Dame | 27 Karo (10 %) | Passe (0 %) | 0 |
| 31 | M | Kreuz-Zehn Kreuz-Bube Kreuz-Koenig Pik-Acht Pik-Neun Pik-Zehn Pik-Dame Herz-Sieben Herz-Neun Herz-Zehn | 22 Pik (56 %) | Passe (19 %) | 22 |
| 32 | H | Kreuz-Sieben Kreuz-Acht Kreuz-Neun Pik-Zehn Herz-Acht Herz-Neun Herz-Dame Herz-Koenig Karo-Bube Karo-Ass | 23 Null (0 %) | Passe (0 %) | 40 |
| 33 | V | Kreuz-Zehn Kreuz-Dame Kreuz-Koenig Kreuz-Ass Pik-Neun Pik-Dame Pik-Koenig Karo-Sieben Karo-Acht Karo-Neun | 23 Null (0 %) | Passe (0 %) | 0 |
| 34 | M | Kreuz-Neun Kreuz-Zehn Kreuz-Dame Pik-Zehn Pik-Koenig Pik-Ass Herz-Neun Herz-Ass Karo-Sieben Karo-Zehn | 23 Null (0 %) | Passe (0 %) | 0 |
| 35 | H | Kreuz-Sieben Kreuz-Neun Kreuz-Koenig Kreuz-Ass Herz-Sieben Herz-Neun Herz-Ass Karo-Bube Karo-Koenig Karo-Ass | 24 Kreuz (65 %) | Passe (55 %) | 48 |
| 36 | V | Kreuz-Koenig Pik-Zehn Pik-Dame Pik-Koenig Pik-Ass Herz-Dame Herz-Ass Karo-Bube Karo-Koenig Karo-Ass | 22 Pik (100 %) | 33 Pik (78 %) | 44 |
| 37 | M | Kreuz-Sieben Pik-Sieben Pik-Acht Pik-Neun Pik-Bube Herz-Acht Herz-Zehn Herz-Dame Karo-Sieben Karo-Acht | 23 Null (38 %) | Passe (56 %) | 23 |
| 38 | H | Kreuz-Sieben Kreuz-Zehn Kreuz-Koenig Pik-Sieben Pik-Bube Herz-Zehn Herz-Bube Karo-Acht Karo-Neun Karo-Dame | 24 Kreuz (14 %) | Passe (16 %) | 18 |
| 39 | V | Kreuz-Sieben Kreuz-Acht Kreuz-Dame Pik-Zehn Herz-Acht Herz-Neun Herz-Ass Karo-Dame Karo-Koenig Karo-Ass | 23 Null (0 %) | Passe (0 %) | 0 |
| 40 | M | Kreuz-Acht Kreuz-Zehn Kreuz-Bube Kreuz-Dame Pik-Sieben Herz-Sieben Herz-Neun Herz-Koenig Karo-Neun Karo-Bube | 20 Herz (9 %) | Passe (6 %) | 20 |
| 41 | H | Kreuz-Sieben Kreuz-Zehn Pik-Bube Herz-Sieben Herz-Acht Herz-Neun Herz-Koenig Karo-Zehn Karo-Koenig Karo-Ass | 20 Herz (57 %) | Passe (45 %) | 20 |
| 42 | V | Kreuz-Sieben Kreuz-Koenig Pik-Sieben Pik-Zehn Herz-Zehn Herz-Bube Herz-Dame Herz-Koenig Karo-Neun Karo-Koenig | 23 Null (0 %) | Passe (0 %) | 0 |
| 43 | M | Kreuz-Neun Kreuz-Zehn Pik-Sieben Pik-Neun Pik-Dame Pik-Koenig Herz-Sieben Herz-Koenig Karo-Acht Karo-Zehn | 23 Null (0 %) | Passe (6 %) | 0 |
| 44 | H | Kreuz-Acht Pik-Sieben Pik-Neun Pik-Zehn Herz-Acht Herz-Ass Karo-Sieben Karo-Neun Karo-Koenig Karo-Ass | 23 Null (26 %) | Passe (25 %) | 0 |
| 45 | V | Kreuz-Sieben Kreuz-Bube Kreuz-Koenig Herz-Acht Herz-Bube Herz-Koenig Karo-Sieben Karo-Neun Karo-Zehn Karo-Dame | 18 Karo (52 %) | Passe (44 %) | 18 |
| 46 | M | Kreuz-Acht Kreuz-Dame Kreuz-Koenig Herz-Sieben Herz-Neun Herz-Zehn Herz-Dame Herz-Ass Karo-Sieben Karo-Neun | 23 Null (7 %) | Passe (13 %) | 23 |
| 47 | H | Kreuz-Acht Kreuz-Bube Pik-Zehn Pik-Dame Pik-Ass Herz-Sieben Herz-Ass Karo-Sieben Karo-Dame Karo-Koenig | 18 Karo (65 %) | Passe (30 %) | 18 |
| 48 | V | Kreuz-Bube Pik-Neun Herz-Sieben Herz-Neun Herz-Bube Herz-Dame Herz-Ass Karo-Neun Karo-Zehn Karo-Bube | 20 Herz (100 %) | 48 Herz (100 %) | 20 |
| 49 | M | Kreuz-Neun Kreuz-Bube Kreuz-Dame Herz-Acht Herz-Zehn Herz-Bube Herz-Koenig Herz-Ass Karo-Zehn Karo-Koenig | 20 Herz (60 %) | 20 Herz (69 %) | 20 |
| 50 | H | Kreuz-Sieben Kreuz-Bube Pik-Sieben Pik-Neun Herz-Zehn Herz-Bube Herz-Koenig Karo-Zehn Karo-Bube Karo-Dame | 20 Herz (35 %) | Passe (50 %) | 18 |
| 51 | V | Kreuz-Neun Kreuz-Zehn Kreuz-Koenig Pik-Acht Pik-Zehn Herz-Zehn Herz-Koenig Herz-Ass Karo-Acht Karo-Ass | 23 Null (0 %) | Passe (0 %) | 0 |
| 52 | M | Pik-Neun Pik-Zehn Pik-Koenig Pik-Ass Herz-Dame Karo-Neun Karo-Zehn Karo-Bube Karo-Dame Karo-Koenig | 36 Karo (36 %) | 27 Karo (69 %) | 36 |
| 53 | H | Pik-Neun Pik-Dame Pik-Koenig Pik-Ass Herz-Neun Herz-Bube Herz-Dame Herz-Ass Karo-Acht Karo-Neun | 30 Herz (14 %) | Passe (17 %) | 33 |
| 54 | V | Kreuz-Bube Pik-Koenig Pik-Ass Herz-Sieben Herz-Neun Herz-Zehn Herz-Bube Herz-Dame Karo-Zehn Karo-Ass | 48 Grand (97 %) | 72 Grand (90 %) | 20 |
| 55 | M | Kreuz-Acht Kreuz-Zehn Pik-Acht Pik-Bube Pik-Dame Pik-Ass Herz-Acht Herz-Neun Herz-Koenig Karo-Neun | 20 Herz (7 %) | Passe (0 %) | 0 |
| 56 | H | Kreuz-Sieben Kreuz-Acht Kreuz-Dame Kreuz-Koenig Pik-Koenig Herz-Sieben Herz-Dame Herz-Koenig Karo-Sieben Karo-Acht | 23 Null (6 %) | Passe (0 %) | 0 |
| 57 | V | Kreuz-Acht Kreuz-Zehn Kreuz-Dame Kreuz-Koenig Pik-Sieben Pik-Acht Herz-Zehn Herz-Dame Herz-Ass Karo-Zehn | 23 Null (0 %) | Passe (0 %) | 0 |
| 58 | M | Kreuz-Sieben Kreuz-Neun Kreuz-Zehn Herz-Sieben Herz-Bube Herz-Koenig Herz-Ass Karo-Sieben Karo-Acht Karo-Ass | 23 Null (15 %) | Passe (38 %) | 36 |
| 59 | H | Kreuz-Neun Kreuz-Koenig Pik-Sieben Pik-Acht Herz-Sieben Herz-Acht Herz-Bube Herz-Koenig Karo-Bube Karo-Ass | 30 Herz (28 %) | Passe (26 %) | 30 |
| 60 | V | Kreuz-Acht Kreuz-Neun Kreuz-Dame Pik-Neun Herz-Zehn Herz-Dame Karo-Acht Karo-Zehn Karo-Dame Karo-Koenig | 23 Null (0 %) | Passe (0 %) | 0 |
| 61 | M | Kreuz-Sieben Kreuz-Acht Kreuz-Neun Kreuz-Koenig Pik-Sieben Pik-Zehn Pik-Koenig Herz-Zehn Karo-Zehn Karo-Ass | 23 Null (0 %) | Passe (0 %) | 0 |
| 62 | H | Kreuz-Sieben Kreuz-Acht Pik-Bube Pik-Ass Herz-Sieben Herz-Zehn Karo-Sieben Karo-Acht Karo-Zehn Karo-Ass | 18 Karo (26 %) | 18 Karo (72 %) | 18 |
| 63 | V | Kreuz-Neun Kreuz-Dame Pik-Sieben Pik-Acht Pik-Neun Pik-Zehn Pik-Bube Pik-Dame Karo-Acht Karo-Ass | 22 Pik (48 %) | Passe (36 %) | 22 |
| 64 | M | Kreuz-Sieben Kreuz-Acht Kreuz-Bube Pik-Sieben Pik-Neun Pik-Zehn Pik-Bube Pik-Dame Karo-Bube Karo-Ass | 44 Pik Hand (100 %) | 96 Pik Hand (88 %) | 33 |
| 65 | H | Kreuz-Dame Kreuz-Koenig Kreuz-Ass Pik-Acht Pik-Koenig Herz-Sieben Herz-Acht Herz-Bube Karo-Sieben Karo-Dame | 23 Null (0 %) | Passe (0 %) | 0 |
| 66 | V | Kreuz-Sieben Kreuz-Acht Pik-Bube Herz-Acht Herz-Dame Herz-Koenig Karo-Acht Karo-Neun Karo-Zehn Karo-Koenig | 18 Karo (42 %) | Passe (24 %) | 0 |
| 67 | M | Kreuz-Sieben Kreuz-Koenig Pik-Acht Pik-Neun Pik-Ass Herz-Neun Herz-Bube Herz-Koenig Karo-Zehn Karo-Bube | 36 Kreuz (19 %) | Passe (0 %) | 0 |
| 68 | H | Kreuz-Acht Kreuz-Neun Kreuz-Dame Pik-Sieben Pik-Acht Pik-Zehn Karo-Acht Karo-Zehn Karo-Koenig Karo-Ass | 23 Null (6 %) | Passe (0 %) | 0 |
| 69 | V | Kreuz-Bube Pik-Acht Herz-Neun Herz-Koenig Herz-Ass Karo-Sieben Karo-Zehn Karo-Dame Karo-Koenig Karo-Ass | 27 Karo Hand (100 %) | 27 Karo (93 %) | 18 |
| 70 | M | Kreuz-Neun Kreuz-Dame Kreuz-Ass Herz-Sieben Herz-Neun Herz-Koenig Karo-Acht Karo-Neun Karo-Zehn Karo-Bube | 23 Null (0 %) | Passe (6 %) | 40 |
| 71 | H | Kreuz-Sieben Kreuz-Acht Kreuz-Zehn Kreuz-Ass Pik-Neun Pik-Bube Herz-Bube Herz-Koenig Herz-Ass Karo-Acht | 24 Kreuz (95 %) | 24 Kreuz (82 %) | 24 |
| 72 | V | Pik-Sieben Pik-Neun Pik-Ass Herz-Sieben Herz-Neun Herz-Bube Herz-Dame Karo-Acht Karo-Dame Karo-Ass | 23 Null (18 %) | Passe (28 %) | 30 |
| 73 | M | Kreuz-Neun Kreuz-Zehn Kreuz-Dame Kreuz-Koenig Pik-Sieben Pik-Acht Pik-Neun Pik-Zehn Pik-Dame Herz-Bube | 33 Pik (50 %) | Passe (56 %) | 33 |
| 74 | H | Kreuz-Ass Pik-Zehn Pik-Ass Herz-Sieben Herz-Acht Herz-Zehn Herz-Ass Karo-Neun Karo-Zehn Karo-Bube | 40 Herz (76 %) | 72 Herz (100 %) | 40 |
| 75 | V | Kreuz-Bube Pik-Acht Pik-Koenig Herz-Neun Herz-Zehn Herz-Koenig Karo-Sieben Karo-Zehn Karo-Koenig Karo-Ass | 18 Karo (45 %) | Passe (37 %) | 18 |
| 76 | M | Kreuz-Acht Kreuz-Koenig Kreuz-Ass Pik-Bube Pik-Ass Herz-Acht Herz-Dame Karo-Acht Karo-Bube Karo-Dame | 24 Kreuz (38 %) | Passe (50 %) | 24 |
| 77 | H | Kreuz-Sieben Kreuz-Zehn Kreuz-Bube Kreuz-Koenig Pik-Acht Pik-Ass Herz-Dame Karo-Neun Karo-Zehn Karo-Dame | 18 Karo (29 %) | Passe (24 %) | 18 |
| 78 | V | Kreuz-Acht Kreuz-Neun Kreuz-Bube Kreuz-Koenig Pik-Neun Herz-Acht Herz-Neun Herz-Dame Herz-Koenig Karo-Zehn | 20 Herz (11 %) | Passe (13 %) | 0 |
| 79 | M | Kreuz-Zehn Kreuz-Bube Kreuz-Koenig Pik-Acht Pik-Bube Herz-Acht Herz-Neun Herz-Koenig Herz-Ass Karo-Zehn | 30 Herz (81 %) | 30 Herz (63 %) | 30 |
| 80 | H | Kreuz-Neun Kreuz-Dame Kreuz-Ass Pik-Sieben Pik-Zehn Herz-Acht Herz-Bube Karo-Sieben Karo-Acht Karo-Zehn | 23 Null (12 %) | Passe (10 %) | 0 |
| 81 | V | Kreuz-Acht Kreuz-Bube Pik-Sieben Pik-Zehn Herz-Bube Herz-Dame Karo-Neun Karo-Zehn Karo-Bube Karo-Koenig | 22 Pik (73 %) | 18 Karo (63 %) | 18 |
| 82 | M | Kreuz-Zehn Kreuz-Dame Herz-Sieben Herz-Acht Herz-Neun Herz-Ass Karo-Bube Karo-Dame Karo-Koenig Karo-Ass | 40 Herz (44 %) | Passe (38 %) | 40 |
| 83 | H | Kreuz-Sieben Kreuz-Acht Kreuz-Neun Kreuz-Bube Kreuz-Koenig Pik-Koenig Herz-Acht Herz-Neun Herz-Zehn Karo-Bube | 24 Kreuz (53 %) | Passe (54 %) | 24 |
| 84 | V | Kreuz-Ass Pik-Acht Pik-Zehn Herz-Bube Herz-Dame Herz-Ass Karo-Sieben Karo-Acht Karo-Neun Karo-Ass | 27 Karo (35 %) | 18 Karo (54 %) | 27 |
| 85 | M | Kreuz-Dame Kreuz-Ass Pik-Acht Pik-Bube Pik-Ass Herz-Zehn Herz-Koenig Herz-Ass Karo-Zehn Karo-Dame | 18 Karo (47 %) | Passe (44 %) | 18 |
| 86 | H | Kreuz-Neun Kreuz-Dame Kreuz-Koenig Pik-Zehn Pik-Ass Herz-Acht Herz-Zehn Herz-Dame Karo-Acht Karo-Bube | 23 Null (0 %) | Passe (0 %) | 48 |
| 87 | V | Kreuz-Bube Pik-Acht Pik-Neun Pik-Zehn Herz-Sieben Herz-Zehn Herz-Dame Herz-Ass Karo-Sieben Karo-Acht | 22 Pik (50 %) | Passe (35 %) | 20 |
| 88 | M | Kreuz-Sieben Kreuz-Bube Kreuz-Koenig Kreuz-Ass Herz-Bube Herz-Koenig Karo-Acht Karo-Neun Karo-Koenig Karo-Ass | 18 Karo (100 %) | 48 Kreuz (88 %) | 18 |
| 89 | H | Kreuz-Koenig Pik-Sieben Pik-Neun Pik-Dame Herz-Neun Herz-Bube Herz-Dame Karo-Sieben Karo-Bube Karo-Ass | 22 Pik (17 %) | Passe (13 %) | 33 |
| 90 | V | Kreuz-Koenig Kreuz-Ass Pik-Zehn Herz-Sieben Herz-Acht Herz-Bube Herz-Koenig Karo-Dame Karo-Koenig Karo-Ass | 30 Herz (16 %) | Passe (23 %) | 30 |
| 91 | M | Kreuz-Zehn Pik-Ass Herz-Neun Herz-Zehn Herz-Bube Herz-Koenig Karo-Sieben Karo-Neun Karo-Koenig Karo-Ass | 27 Karo (53 %) | 18 Karo (50 %) | 27 |
| 92 | H | Kreuz-Sieben Kreuz-Bube Pik-Acht Pik-Neun Pik-Bube Pik-Dame Pik-Koenig Herz-Neun Herz-Zehn Karo-Sieben | 33 Pik (53 %) | Passe (29 %) | 33 |
| 93 | V | Kreuz-Zehn Pik-Koenig Herz-Acht Herz-Neun Herz-Zehn Herz-Dame Herz-Ass Karo-Sieben Karo-Neun Karo-Koenig | 23 Null (0 %) | Passe (0 %) | 0 |
| 94 | M | Kreuz-Neun Kreuz-Zehn Kreuz-Ass Pik-Sieben Pik-Ass Herz-Acht Herz-Zehn Herz-Ass Karo-Dame Karo-Ass | 72 Grand (56 %) | Passe (56 %) | 50 |
| 95 | H | Kreuz-Dame Pik-Acht Pik-Zehn Pik-Bube Pik-Dame Herz-Neun Herz-Zehn Herz-Dame Karo-Acht Karo-Bube | 20 Herz (33 %) | Passe (9 %) | 20 |
| 96 | V | Kreuz-Acht Kreuz-Koenig Pik-Dame Herz-Sieben Herz-Zehn Herz-Koenig Karo-Sieben Karo-Acht Karo-Koenig Karo-Ass | 23 Null (0 %) | Passe (0 %) | 0 |
| 97 | M | Kreuz-Sieben Kreuz-Dame Pik-Sieben Pik-Dame Pik-Koenig Herz-Neun Herz-Bube Herz-Koenig Karo-Acht Karo-Bube | 23 Null (0 %) | Passe (0 %) | 0 |
| 98 | H | Kreuz-Bube Pik-Sieben Pik-Neun Pik-Zehn Pik-Dame Pik-Koenig Herz-Acht Herz-Neun Karo-Bube Karo-Koenig | 22 Pik (92 %) | 22 Pik (70 %) | 22 |
| 99 | V | Pik-Sieben Pik-Neun Pik-Bube Pik-Dame Herz-Zehn Herz-Koenig Karo-Sieben Karo-Neun Karo-Bube Karo-Dame | 23 Null (17 %) | Passe (37 %) | 23 |
