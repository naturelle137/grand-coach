#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
import re
import unittest
from pathlib import Path

from check_learner_words import DEVELOPER_ONLY, ENTRY, learner_facing, violations

ROOT = Path(__file__).resolve().parents[2]
# Table functions that write drill, learning-page and series-summary texts.
# A new one belongs here.
DRILL_FUNCTIONS = {
    "_themes_texts", "_theme_reason", "_theme_null",
    "_pre_texts", "_pre_answer", "_pre_lines", "_discard_reason_lines",
    "_card_reason", "_series_mistakes_show", "_series_decisions_show",
}
# The same for the learning page.
PAGE_FUNCTIONS = {
    "_fill_headline", "_results", "_mistakes", "_theme_rows", "_add_recent_marks", "_pre_rows",
}
# The same for the drill scene on the felt.
SCENE_FUNCTIONS = {"_bar", "_status", "_coach_lines", "_question", "_show", "_show_controls", "_older", "_show_skat"}


def drill_keys():
    """Translation keys named in the drill and learning-page functions."""
    keys = {
        m.group(1)
        for line in (ROOT / "assets/i18n/de.ftl").read_text(encoding="utf-8").splitlines()
        if (m := ENTRY.match(line))
    }
    used = set()
    for name, functions, constants in (("main", DRILL_FUNCTIONS, {"CARD_THEMES", "PRE_THEMES"}),
                                       ("progress", PAGE_FUNCTIONS, set()),
                                       ("drill", SCENE_FUNCTIONS, set())):
        script = (ROOT / f"godot/{name}.gd").read_text(encoding="utf-8")
        found = set()
        for body in re.split(r"(?m)^(?=func |const )", script):
            head = re.match(r"(?:func|const) (\w+)", body)
            if not head or head.group(1) not in functions | constants:
                continue
            found.add(head.group(1))
            for literal in re.findall(r'"([a-z0-9-]+)"', body):
                if literal.endswith("-"):  # completed at runtime
                    used |= {k for k in keys if k.startswith(literal)}
                elif literal in keys:
                    used.add(literal)
        missing = functions - found
        assert not missing, f"drill functions gone from {name}.gd: {sorted(missing)}"
    return used


class LearnerWords(unittest.TestCase):
    def test_flags_model_in_learner_key(self):
        self.assertEqual(violations("theme-x = Das Modell sagt")[0][1], "theme-x")

    def test_flags_drill_reason_reused_from_the_debrief(self):
        self.assertTrue(violations("coach-card-cut = In vielen Modellverläufen stichst du."))

    def test_flags_continuation_line(self):
        self.assertEqual(violations("pre-x = a\n    [one] Stichprobe\n  }.")[0][:2], (2, "pre-x"))

    def test_flags_disclaimer_sentence(self):
        self.assertTrue(violations("series-mistakes-note = Das sagt nichts über dein Können."))

    def test_allows_clean_and_developer_keys(self):
        self.assertEqual(violations("theme-x = Spiel die Zehn\nmistakes-limits = Modellvergleich"), [])

    def test_ignores_other_prefixes(self):
        self.assertEqual(violations("setting-x = Modell"), [])

    def test_flags_coach_review_and_replay_texts(self):
        for key in ("coach-post-game-x", "replay-coach-x", "series-x", "guided-x"):
            self.assertTrue(violations(f"{key} = in den Stichproben"), key)

    def test_flags_decimals_but_not_ranks_or_variables(self):
        self.assertTrue(violations("coach-x = etwa 63.3 Punkte"))
        self.assertTrue(violations("coach-x = etwa 63,3 Punkte"))
        self.assertEqual(violations("coach-x = { $rank }. Stich 3. { $samples }"), [])

    def test_flags_english_seed(self):
        self.assertTrue(violations("mistakes-y = The seed is 4"))

    def test_covers_every_key_the_drills_show(self):
        used = drill_keys()
        self.assertTrue({"coach-card-cut", "theme-reason-draw", "pre-kontra-yes", "coach-discard-void",
                         "drill-verdict-right"} <= used, "drill scan broken")
        missing = sorted(k for k in used - DEVELOPER_ONLY if not learner_facing(k))
        self.assertEqual(missing, [])


if __name__ == "__main__":
    unittest.main()
