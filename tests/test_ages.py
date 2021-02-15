import unittest

from dustpan import ages


class AgeTest(unittest.TestCase):
    def test_show(self):
        for seconds, text in ((0, "just now"), (3600, "1 hour"), (47 * 3600, "1 day"), (61 * 86400, "2 months"),
                              (800 * 86400, "2 years")):
            self.assertEqual(ages.show(seconds), text)

    def test_read(self):
        for text, days in (("30", 30), ("2w", 14), ("6m", 180), ("1 y", 365)):
            self.assertEqual(ages.read(text), days)
        for text in ("", "w", "-3d", "2 weeks"):
            with self.assertRaises(ValueError):
                ages.read(text)
