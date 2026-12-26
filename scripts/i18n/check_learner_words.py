#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Reject research vocabulary in learner-facing drill and learning texts (#798)."""
import re
from pathlib import Path

# Key families of the drills (card play, pre-play, "Meine Fehler", including the
# debrief reasons they reuse), the learning page and the series summary.
PREFIXES = ("theme-", "mistakes-", "pre-", "coach-card-", "coach-discard-",
            "series-mistake", "series-decision", "series-pattern-", "series-role-",
            "godot-series-advice-")
# Single keys the drills share with other views.
KEYS = {
    "godot-bidding-advice-pass", "godot-bidding-pass-reason", "godot-bidding-advice-cards",
    "godot-bidding-advice-cards-grand", "godot-bidding-advice-cards-null",
    "godot-focus-skat-own", "quiz-skip", "training-contract", "training-hand",
    "training-intro", "training-next", "training-result", "training-role-declarer",
    "training-role-defender", "training-skat-unknown", "training-table",
    "training-trick", "training-you-lead",
}
# Developer-only keys (shown only with the developer option).
DEVELOPER_ONLY = {"mistakes-limits", "training-isolation"}
BANNED = re.compile(
    r"modell|mechanismus|stichprobe|seed|disclaimer|model|mechanism|sampl|"
    r"kein beweis|kein maß|sagt nichts über|not proof|no proof|no mastery|says nothing about",
    re.IGNORECASE,
)
ENTRY = re.compile(r"^([a-z0-9-]+)\s*=\s*(.*)$")


def learner_facing(key):
    return key not in DEVELOPER_ONLY and (key in KEYS or key.startswith(PREFIXES))


def violations(text):
    found = []
    key = None
    for number, line in enumerate(text.splitlines(), 1):
        m = ENTRY.match(line)
        if m:
            key, value = m.groups()
        elif line[:1].isspace():
            value = line  # continuation of a multi-line message
        else:
            key = None
            continue
        if key is None or not learner_facing(key):
            continue
        hit = BANNED.search(value)
        if hit:
            found.append((number, key, hit.group()))
    return found


if __name__ == "__main__":
    bad = False
    for lang in ("de", "en"):
        path = f"assets/i18n/{lang}.ftl"
        for number, key, word in violations(Path(path).read_text(encoding="utf-8")):
            print(f"{path}:{number}: learner text {key} contains '{word}'")
            bad = True
    raise SystemExit(bad)
