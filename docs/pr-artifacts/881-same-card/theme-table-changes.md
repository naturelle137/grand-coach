# Theme table rows changed by #881

Re-derived with `cargo run --release -p skat-app --example theme_tables`: 21 of 100 card-theme rows were stale, all replaced; `pre_theme_table.json` has no stale row.

| Row | Theme | Before (deal/step, better) | After (deal/step, better) | Replacement |
| --- | --- | --- | --- | --- |
| 2 | CountPoints | 46/28, Kreuz Zehn | 46/31, Pik König | SameDeal |
| 3 | CountPoints | 46/31, Kreuz Zehn | 30071/34, Karo Zehn | NewDeal |
| 8 | CountPoints | 10026/30, Karo Zehn | 30091/20, Kreuz Ass | NewDeal |
| 11 | CountPoints | 20010/47, Kreuz Ass | 30091/27, Herz Ass | NewDeal |
| 13 | CountPoints | 30035/24, Pik Ass | 30035/24, Herz Zehn | SamePosition |
| 18 | CountPoints | 30059/18, Pik Zehn | 30095/32, Pik 9 | NewDeal |
| 22 | DrawTrumpf | 53/32, Kreuz Bube | 53/32, Pik Bube | SamePosition |
| 24 | DrawTrumpf | 10003/15, Herz Zehn | 1020127/38, Karo 9 | NewDeal |
| 26 | DrawTrumpf | 10022/9, Kreuz Bube | 10022/9, Pik Bube | SamePosition |
| 27 | DrawTrumpf | 10022/12, Herz Zehn | 1020128/28, Herz Zehn | NewDeal |
| 28 | DrawTrumpf | 10022/15, Herz Zehn | 1020129/34, Pik Bube | NewDeal |
| 29 | DrawTrumpf | 10022/18, Herz Zehn | 1020132/15, Karo Bube | NewDeal |
| 30 | DrawTrumpf | 10022/21, Herz König | 1020137/33, Pik 9 | NewDeal |
| 31 | DrawTrumpf | 10026/21, Herz Bube | 10026/21, Karo Bube | SamePosition |
| 33 | DrawTrumpf | 10032/18, Herz Bube | 10032/18, Karo Bube | SamePosition |
| 34 | DrawTrumpf | 1020125/16, Herz Bube | 1020125/16, Karo Bube | SamePosition |
| 35 | DrawTrumpf | 10045/18, Kreuz Zehn | 1020139/18, Kreuz Dame | NewDeal |
| 40 | GuardTen | 20036/18, Kreuz König | 320471/27, Karo 8 | NewDeal |
| 66 | Schmieren | 110128/43, Pik Dame | 110128/43, Karo König | SamePosition |
| 84 | NullPlay | 2000107/27, Herz König | 2001211/20, Herz Ass | NewDeal |
| 100 | NullPlay | 2000588/7, Kreuz König | 2000588/7, Kreuz Ass | SamePosition |
