"""The real disk, only in temporary folders."""
import os
import sys
import tempfile
import unittest

from dustpan.disk import Disk


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class DiskTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = os.path.realpath(folder.name)

    def write(self, *names, data=b"x"):
        path = os.path.join(self.top, *names)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as file:
            file.write(data)
        return path

    def test_listing(self):
        self.write("a.txt", data=b"12345")
        self.write("sub", "b.txt")
        found = {e.name: e for e in Disk().listing(self.top)}
        self.assertEqual((found["a.txt"].size, found["a.txt"].folder), (5, False))
        self.assertTrue(found["sub"].folder)

    def test_look_at_nothing(self):
        self.assertIsNone(Disk().look(os.path.join(self.top, "no", "such")))

    def test_read(self):
        self.assertEqual(Disk().read(self.write("a", data=b"abcdef"), 3), b"abc")
