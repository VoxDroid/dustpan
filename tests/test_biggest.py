import unittest

from dustpan import biggest
from tests.fake import FakeDisk

DISK = FakeDisk({"D:\\w\\a\\1": 10, "D:\\w\\b\\c\\2": 30, "D:\\w\\3": 20}, links=["D:\\w\\door"])


class BiggestTest(unittest.TestCase):
    def test_folders(self):
        self.assertEqual([(e.name, m.size) for e, m in biggest.folders(DISK, "D:\\w")], [("b", 30), ("3", 20), ("a", 10), ("door", 0)])

    def test_files(self):
        self.assertEqual(biggest.files(DISK, "D:\\w", 2), [("D:\\w\\b\\c\\2", 30), ("D:\\w\\3", 20)])
