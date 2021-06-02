import os
import shutil
import subprocess
import sys
import tempfile
import unittest

from dustpan import gitindex
from dustpan.disk import Disk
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


class TrackedTest(unittest.TestCase):
    def disk(self, names, **more):
        return FakeDisk({"D:\\r\\.git\\index": index(names), "D:\\r\\bin\\x": 1, "D:\\r\\binary\\x": 1, **more})

    def test_tracked(self):
        disk = self.disk(["Bin/x", "readme"])
        self.assertTrue(gitindex.tracked(disk, "D:\\r\\bin"))
        self.assertFalse(gitindex.tracked(disk, "D:\\r\\binary"))
        self.assertFalse(gitindex.tracked(disk, "D:\\elsewhere\\bin"))

    def test_the_outer_repository_counts_too(self):
        disk = self.disk(["bin/sub/x"], **{"D:\\r\\bin\\.git\\index": index(["other"])})
        self.assertTrue(gitindex.tracked(disk, "D:\\r\\bin\\sub"))

    def test_worktree(self):
        disk = FakeDisk({"D:\\w\\.git": "gitdir: D:/r/.git/worktrees/w\n", "D:\\r\\.git\\worktrees\\w\\index": index(["out/x"])})
        self.assertTrue(gitindex.tracked(disk, "D:\\w\\out"))

    def test_a_missing_index(self):
        fresh = {"D:\\r\\.git\\HEAD": "ref: refs/heads/main\n", "D:\\r\\bin\\x": 1}
        disk = FakeDisk({**fresh, "D:\\r\\.git\\objects\\ab\\cdef": "a commit"})
        for lost in (disk, FakeDisk(fresh), FakeDisk({"D:\\r\\.git": "gitdir: D:/gone\n", "D:\\r\\bin\\x": 1})):
            with self.assertRaises(gitindex.Unreadable):
                gitindex.tracked(lost, "D:\\r\\bin")

    def test_a_sparse_folder_counts_as_tracked(self):
        self.assertTrue(gitindex.tracked(self.disk(["lib/"]), "D:\\r\\lib\\target"))


@unittest.skipUnless(sys.platform == "win32" and shutil.which("git"), "needs Windows and git")
class RealGitTest(unittest.TestCase):
    def test_against_git_itself(self):
        for version, form in (("2", "sha1"), ("4", "sha1"), ("2", "sha256")):
            with tempfile.TemporaryDirectory() as folder:
                top = os.path.realpath(folder)
                git = lambda *a: subprocess.run(["git", "-C", top, "-c", "core.autocrlf=false", *a], check=True, capture_output=True, text=True).stdout
                git("init", "-q", f"--object-format={form}")
                self.assertFalse(gitindex.tracked(Disk(), os.path.join(top, "src")))
                for name in ("src/a.txt", "src/b.txt", "out/kept/c.txt", "loose/d.txt"):
                    os.makedirs(os.path.join(top, os.path.dirname(name)), exist_ok=True)
                    open(os.path.join(top, name), "w").close()
                git("add", "src", "out")
                git("update-index", "--index-version", version)
                self.assertEqual([gitindex.tracked(Disk(), os.path.join(top, n)) for n in ("src", "out", "out\\kept", "loose")],
                                 [True, True, True, False], (version, form))
