import unittest

from dustpan import biggest
from tests.fake import FakeDisk

MB = 1 << 20
DISK = FakeDisk({"D:\\w\\a\\small": 10, "D:\\w\\a\\deep\\down\\one": 30 * MB, "D:\\w\\b\\x": 9 * MB, "D:\\w\\b\\y": 8 * MB,
                 "D:\\w\\b\\closed\\z": 9 * MB}, links=["D:\\w\\door"], locked=["D:\\w\\b\\closed"])


class BiggestTest(unittest.TestCase):
    def test_tree(self):
        top = biggest.tree(DISK, "D:\\w")
        self.assertEqual((top.size, top.locked), (47 * MB + 10, 1))
        self.assertEqual(biggest.lines(top, 8 * MB), [
            (0, "a", 30 * MB + 10, True), (1, "deep", 30 * MB, True), (2, "down", 30 * MB, True), (3, "one", 30 * MB, False),
            (0, "b", 17 * MB, True), (1, "x", 9 * MB, False), (1, "y", 8 * MB, False)])
        self.assertEqual(len(biggest.lines(top, 20 * MB)), 4)

    def test_a_folder_that_cannot_be_read_at_all(self):
        with self.assertRaises(OSError):
            biggest.tree(DISK, "D:\\w\\b\\closed")
