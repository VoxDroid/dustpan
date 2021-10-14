import unittest

from dustpan import report
from dustpan.examine import Find
from dustpan.measure import Measure
from dustpan.rules import RULES
from tests.fake import DAY, NOW

FOUND = [Find(RULES[0], "D:\\a\\target", Measure(size=2048, files=3, changed=NOW - 3 * DAY))]


class ReportTest(unittest.TestCase):
    def test_finds(self):
        self.assertEqual(report.finds(FOUND, NOW), ["1  2.0 KB  Rust build folder  safe  3 days  D:\\a\\target"])
        self.assertEqual(report.total(FOUND), "1 thing, 2.0 KB")

    def test_names_that_try_to_look_different(self):
        self.assertEqual(report.visible("a\u202eexe.txt\x1b"), "a\\u202eexe.txt\\u001b")

    def test_rules(self):
        text = "\n".join(report.rules(RULES))
        for rule in RULES:
            self.assertIn(rule.source, text)

    def test_json(self):
        self.assertIn('"size": 2048', report.as_json(FOUND))
