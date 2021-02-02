import unittest

from dustpan import paths


class PathTest(unittest.TestCase):
    def test_tidy(self):
        self.assertEqual(paths.tidy("D:/work/./a/../b/"), "D:\\work\\b")
