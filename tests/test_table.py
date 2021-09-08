import unittest

from dustpan import table


class TableTest(unittest.TestCase):
    def test_columns(self):
        self.assertEqual(table.columns([["1", "ab"], ["20", "c"]], right=(0,)), [" 1  ab", "20  c"])
        self.assertEqual(table.columns([]), [])

    def test_shorten(self):
        self.assertEqual(table.shorten("D:\\a", 20), "D:\\a")
        short = table.shorten("D:\\work\\a\\long\\way\\down\\target", 20)
        self.assertEqual(len(short), 20)
        self.assertTrue(short.endswith("down\\target"))

    def test_bar(self):
        self.assertEqual(table.bar(1, 2, 10), "#####.....")
        self.assertEqual(table.bar(1, 10 ** 9, 10), "#.........")
        self.assertEqual(table.bar(0, 5, 4), "....")
