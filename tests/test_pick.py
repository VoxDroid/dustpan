import unittest

from dustpan.pick import pick


class PickTest(unittest.TestCase):
    def test_numbers_and_ranges(self):
        self.assertEqual(pick("5 1-3, 2", 5), [1, 2, 3, 5])
        self.assertEqual(pick("  ", 5), [])

    def test_doubt_is_an_error(self):
        for text in ("0", "6", "3-1", "a", "all", "-2", "1-", "1--2", "1.5", "4-9", "\u00b2"):
            with self.assertRaises(ValueError):
                pick(text, 5)
