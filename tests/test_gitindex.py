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
