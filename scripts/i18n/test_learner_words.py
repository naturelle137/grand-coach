#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
import unittest

from check_learner_words import violations


class LearnerWords(unittest.TestCase):
    def test_flags_model_in_learner_key(self):
        self.assertEqual(violations("theme-x = Das Modell sagt")[0][1], "theme-x")

    def test_allows_clean_and_developer_keys(self):
        self.assertEqual(violations("theme-x = Spiel die Zehn\nmistakes-limits = Modellvergleich"), [])

    def test_ignores_other_prefixes(self):
        self.assertEqual(violations("coach-x = Modell"), [])

    def test_flags_english_seed(self):
        self.assertTrue(violations("mistakes-y = The seed is 4"))


if __name__ == "__main__":
    unittest.main()
