# Ladder pilot (reference machine, 8 threads)

Suite `validation`, 8 threads, per-deal limit 120 s. Rates are measured on this machine; the estimate assumes the full run goes at the same rate.

| Pair | Pilot deals | Timeouts | Deals/s | Declared deals | Estimated time |
|---|---|---|---|---|---|
| rookie--easy | 8 | 0 | 7865.252 | 2000 | 0h 00m 00s |
| rookie--medium | 8 | 0 | 3.124 | 200 | 0h 01m 04s |
| rookie--strong | 8 | 0 | 0.829 | 200 | 0h 04m 01s |
| rookie--goldfish | 8 | 0 | 0.882 | 200 | 0h 03m 47s |
| rookie--neural | 8 | 0 | 350.450 | 2000 | 0h 00m 06s |
| rookie--neural-strong | 8 | 0 | 405.827 | 200 | 0h 00m 00s |
| rookie--hybrid | 8 | 0 | 2.201 | 200 | 0h 01m 31s |
| easy--medium | 8 | 0 | 2.714 | 200 | 0h 01m 14s |
| easy--strong | 8 | 0 | 0.700 | 200 | 0h 04m 46s |
| easy--goldfish | 8 | 0 | 0.677 | 200 | 0h 04m 55s |
| easy--neural | 8 | 0 | 411.177 | 2000 | 0h 00m 05s |
| easy--neural-strong | 8 | 0 | 377.202 | 200 | 0h 00m 01s |
| easy--hybrid | 8 | 0 | 1.980 | 200 | 0h 01m 41s |
| medium--strong | 8 | 0 | 0.521 | 200 | 0h 06m 24s |
| medium--goldfish | 8 | 0 | 0.504 | 200 | 0h 06m 36s |
| medium--neural | 8 | 0 | 1.367 | 200 | 0h 02m 26s |
| medium--neural-strong | 8 | 0 | 1.548 | 200 | 0h 02m 09s |
| medium--hybrid | 8 | 0 | 0.965 | 200 | 0h 03m 27s |
| strong--goldfish | 8 | 0 | 0.309 | 200 | 0h 10m 46s |
| strong--neural | 8 | 0 | 0.685 | 200 | 0h 04m 52s |
| strong--neural-strong | 8 | 0 | 0.532 | 200 | 0h 06m 16s |
| strong--hybrid | 8 | 0 | 0.472 | 200 | 0h 07m 04s |
| goldfish--neural | 8 | 0 | 0.706 | 200 | 0h 04m 43s |
| goldfish--neural-strong | 8 | 0 | 0.708 | 200 | 0h 04m 42s |
| goldfish--hybrid | 8 | 0 | 0.465 | 200 | 0h 07m 10s |
| neural--neural-strong | 8 | 0 | 144.186 | 200 | 0h 00m 01s |
| neural--hybrid | 8 | 0 | 1.855 | 200 | 0h 01m 48s |
| neural-strong--hybrid | 8 | 0 | 1.535 | 200 | 0h 02m 10s |

Estimated wall time of the full run: **1h 33m 48s**

Measured wall time of the pilot itself: 3 m 45 s (8 threads, 8 deals per pair).
