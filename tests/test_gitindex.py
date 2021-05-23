import os
import shutil
import subprocess
import sys
import tempfile
import unittest

from dustpan import gitindex
from tests.fake import FakeDisk, index


class NamesTest(unittest.TestCase):
    def test_version_2(self):
        names = ["a", "src/main.rs", "target/keep.txt", "x" * 300]
        self.assertEqual(gitindex.names(index(names)), names)

    def test_damaged(self):
        good = index(["a", "b/c"])
        for data in (b"", b"DIRC", good[:-3], good[:40], b"X" + good[1:], good[:7] + b"\x09" + good[8:]):
            with self.assertRaises(gitindex.Unreadable):
                gitindex.names(data)

    def test_extensions(self):
        self.assertEqual(gitindex.names(index(["a"], extra=b"TREE\0\0\0\x02xx")), ["a"])
        with self.assertRaises(gitindex.Unreadable):
            gitindex.names(index(["a"], extra=b"link\0\0\0\x02xx"))

    def test_version_4(self):
        names = ["a", "src/lib.rs", "src/main.rs", "y" * 400, "z"]
        self.assertEqual(gitindex.names(index(names, version=4)), names)
