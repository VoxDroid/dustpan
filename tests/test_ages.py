import unittest

from dustpan import ages


class AgeTest(unittest.TestCase):
    def test_show(self):
        for seconds, text in ((0, "just now"), (3600, "1 hour"), (47 * 3600, "1 day"), (61 * 86400, "2 months"),
                              (800 * 86400, "2 years")):
            self.assertEqual(ages.show(seconds), text)
