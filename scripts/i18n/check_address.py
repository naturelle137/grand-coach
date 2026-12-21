#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Reject formal German address, allowing only reviewed pronoun occurrences."""
import re
from pathlib import Path

PATTERN = re.compile(r"\b(?:Sie|Ihnen|Ihr(?:e[nmrs]?|[nms])?)\b")
# Each allowed occurrence is tied to its whole sentence fragment, not merely a key.
ALLOW = {
    "Sie sind bei den Gegnern oder im Skat",
    "Sie können auf die verdeckten Hände verteilt sein",
    "Sie zählen für die Spitzen",
    "Sie darf auch deinen Partner überholen",
    "Sie verwendet nur die hier genannten Karten",
    "Sie können alle dort liegen",
    "Sie zählt weder als Katalog-Begegnung",
    "Sie sagt nichts über unbekannte Karten",
    "Sie reizt nicht für dich",
    "Sie drückt nichts",
    "Sie können dich zu einem Stich zwingen",
}


def violations(text):
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        for match in PATTERN.finditer(line):
            if not any(line[match.start():].startswith(allowed) for allowed in ALLOW):
                found.append((number, match.group()))
    return found


if __name__ == "__main__":
    errors = violations(Path("assets/i18n/de.ftl").read_text(encoding="utf-8"))
    for line, word in errors:
        print(f"assets/i18n/de.ftl:{line}: formal address or unreviewed pronoun: {word}")
    raise SystemExit(bool(errors))
