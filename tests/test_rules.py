import unittest

from dustpan.rules import RULES, Look, by_key
from tests.fake import FakeDisk

TAG = "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by "


class RuleTest(unittest.TestCase):
    def why(self, key, path, files, **more):
        return by_key(key).missing(Look(FakeDisk(files, **more), path))

    def test_every_rule_can_be_explained(self):
        for rule in RULES:
            self.assertTrue(rule.title and rule.rebuild)
            self.assertTrue(rule.source.startswith("https://"), rule.key)
            self.assertTrue(rule.needs, rule.key)
        self.assertEqual(len({rule.key for rule in RULES}), len(RULES))
