"""The command line, on a small computer inside a temporary folder."""
import contextlib
import io
import os
import sys
import tempfile
import unittest
from unittest import mock

from dustpan import cli
from dustpan.places import Places


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class CliTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.home = os.path.join(os.path.realpath(folder.name), "sam")
        local = self.home + "\\AppData\\Local"
        here = Places(profile=self.home, local=local, keep={"profile": self.home}, data=(self.home + "\\AppData",))
        patch = mock.patch.object(cli.places, "from_system", lambda: here)
        patch.start()
        self.addCleanup(patch.stop)
        self.write("app\\Cargo.toml")
        self.write("app\\target\\.rustc_info.json", 2_000_000)
        self.target = self.home + "\\app\\target"

    def write(self, name, size=1):
        path = os.path.join(self.home, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as file:
            file.write(b"x" * size)
        return path

    def run_cli(self, *args):
        out = io.StringIO()
        out.reconfigure = lambda **_: None
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            self.code = cli.main(list(args))
        return out.getvalue()

    def test_scan(self):
        text = self.run_cli("scan")
        self.assertIn(self.target, text)
        self.assertIn("Nothing was changed", text)
        self.assertTrue(os.path.exists(self.target))

    def test_min(self):
        self.assertNotIn(self.target, self.run_cli("scan", self.home, "--min", "5 MB"))
