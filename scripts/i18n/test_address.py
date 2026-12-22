#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
import unittest
from check_address import violations


class AddressTest(unittest.TestCase):
    def test_formal_address_and_unreviewed_sie_fail(self):
        for word in ("Ihr", "Ihre", "Ihrem", "Ihren", "Ihres", "Ihnen", "Sie"):
            with self.subTest(word=word):
                self.assertTrue(violations("example = " + word + " Antwort"))

    def test_reviewed_pronoun_does_not_allow_another_occurrence(self):
        self.assertFalse(violations("x = Sie zählen für die Spitzen, aber nicht für das Spiel."))
        self.assertTrue(violations("x = Sie zählen für die Spitzen. Sie haben gewonnen."))


if __name__ == "__main__":
    unittest.main()
