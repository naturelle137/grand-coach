# SPDX-License-Identifier: EUPL-1.2
"""Fits the weights of crates/skat-analysis/src/bid_value.rs (#804).

Input: the TSV rows of `cargo run --release -p skat-ai --example
bid_calibrate`, any number of files. Trump games and Null games are taken
from every file given to --trump and --null respectively; a logistic
regression (Newton steps, ridge penalty on all weights but the constant)
predicts whether the forced declarer won.

    python3 scripts/bid_fit.py --trump rows.tsv --null null.tsv
"""

import argparse
import csv
import math


def solve(matrix, vector):
    n = len(vector)
    rows = [matrix[i] + [vector[i]] for i in range(n)]
    for c in range(n):
        p = max(range(c, n), key=lambda r: abs(rows[r][c]))
        rows[c], rows[p] = rows[p], rows[c]
        for r in range(c + 1, n):
            f = rows[r][c] / rows[c][c]
            rows[r] = [x - f * y for x, y in zip(rows[r], rows[c])]
    x = [0.0] * n
    for r in range(n - 1, -1, -1):
        x[r] = (rows[r][n] - sum(rows[r][k] * x[k] for k in range(r + 1, n))) / rows[r][r]
    return x


def predict(weights, features):
    z = max(-30.0, min(30.0, sum(a * b for a, b in zip(weights, features))))
    return 1.0 / (1.0 + math.exp(-z))


def fit(features, won, ridge):
    n = len(features[0])
    w = [0.0] * n
    for _ in range(30):
        gradient = [-ridge * w[i] if i else 0.0 for i in range(n)]
        hessian = [[ridge if i == j else 0.0 for j in range(n)] for i in range(n)]
        for x, t in zip(features, won):
            p = predict(w, x)
            for i in range(n):
                gradient[i] += (t - p) * x[i]
                for j in range(n):
                    hessian[i][j] += p * (1 - p) * x[i] * x[j]
        w = [a + b for a, b in zip(w, solve(hessian, gradient))]
    return w


def read(paths):
    rows = []
    for path in paths:
        with open(path, newline="", encoding="utf-8") as f:
            # A killed run may leave a partial last line: skip short rows.
            rows += [r for r in csv.DictReader(f, delimiter="\t") if r.get("post_risks")]
    return rows


def report(name, rows, features, ridge):
    x = [features(r) for r in rows]
    y = [int(r["won"]) for r in rows]
    w = fit(x, y, ridge)
    brier = sum((predict(w, a) - t) ** 2 for a, t in zip(x, y)) / len(y)
    print(f"{name}: n={len(y)} won={sum(y) / len(y):.3f} brier={brier:.3f}")
    print("  [" + ", ".join(f"{v:.3f}" for v in w) + "]")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--trump", nargs="*", default=[])
    parser.add_argument("--null", nargs="*", default=[])
    args = parser.parse_args()
    trump = [r for r in read(args.trump) if r["game"] != "Null"]
    null = [r for r in read(args.null) if r["game"] == "Null"]
    stages = {
        "BIDDING": ("dd_win", "strength", "trumps", "null_risks"),
        "DECLARING": ("post_win", "post_strength", "post_trumps", "post_risks"),
    }
    for stage, (win, strength, trumps, risks) in stages.items():
        for mode, hand in (("PICKUP", "0"), ("HAND", "1")):
            rows = [r for r in trump if r["hand"] == hand]
            if rows:
                report(
                    f"{mode}_{stage}",
                    rows,
                    lambda r: [
                        1.0,
                        float(r[win]),
                        float(r[strength]) / 100,
                        float(r[trumps]),
                        1.0 if r["game"] == "Grand" else 0.0,
                    ],
                    0.3,
                )
        if null:
            report(
                f"NULL_{stage}",
                null,
                lambda r: [1.0, float(r[win]), float(r[risks]), float(r["hand"]), float(r["ouvert"])],
                0.1,
            )


if __name__ == "__main__":
    main()
