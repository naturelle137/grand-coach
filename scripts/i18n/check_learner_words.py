#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Reject research vocabulary in learner-facing drill and learning texts (#798)."""
import re
from pathlib import Path

# Keys of the card-play themes, the learner's own mistakes and the learning page.
PREFIXES = ("theme-", "mistakes-")
# Developer-only keys under those prefixes (shown only with the developer option).
DEVELOPER_ONLY = {"mistakes-limits"}
BANNED = re.compile(
    r"Modell|Mechanismus|Stichprobe|[Ss]eed|Disclaimer|model|mechanism|sampl|"
    r"not proof|no mastery",
)
ENTRY = re.compile(r"^([a-z0-9-]+)\s*=\s*(.*)$")


def violations(text):
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        m = ENTRY.match(line)
        if not m or not m.group(1).startswith(PREFIXES) or m.group(1) in DEVELOPER_ONLY:
            continue
        hit = BANNED.search(m.group(2))
        if hit:
            found.append((number, m.group(1), hit.group()))
    return found


if __name__ == "__main__":
    bad = False
    for lang in ("de", "en"):
        path = f"assets/i18n/{lang}.ftl"
        for number, key, word in violations(Path(path).read_text(encoding="utf-8")):
            print(f"{path}:{number}: learner text {key} contains '{word}'")
            bad = True
    raise SystemExit(bad)
