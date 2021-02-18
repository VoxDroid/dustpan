import unittest

from dustpan import table


class TableTest(unittest.TestCase):
    def test_columns(self):
        self.assertEqual(table.columns([["1", "ab"], ["20", "c"]], right=(0,)), [" 1  ab", "20  c"])
        self.assertEqual(table.columns([]), [])
