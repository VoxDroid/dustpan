"""The command line, on a small computer inside a temporary folder."""
import contextlib
import io
import os
import sys
import tempfile
import unittest
from unittest import mock

from dustpan import cli
from dustpan.clean import Cleaner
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
        self.write("app\\target\\.rustc_info.json", 20_000_000)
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
        self.assertIn("  app\\target", text)
        self.assertIn("Nothing was changed", text)
        self.assertTrue(os.path.exists(self.target))

    def test_min(self):
        self.assertIn("1 smaller (19.1 MB) not shown", self.run_cli("scan", self.home, "--min", "50 MB"))

    def test_older(self):
        self.assertIn("Nothing to clean", self.run_cli("scan", self.home, "--older", "1d"))

    def clean(self, *answers, args=("clean",), admin=False, tty=True):
        """Run clean with somebody typing `answers`. Returns what would be recycled."""
        gone = []
        with mock.patch.object(cli, "recycle", gone.append), \
                mock.patch.object(cli.windows, "is_admin", lambda: admin), \
                mock.patch("builtins.input", mock.Mock(side_effect=answers)), \
                mock.patch.object(cli, "sys", mock.Mock(wraps=sys, platform="win32", stdin=mock.Mock(isatty=lambda: tty),
                                                        stdout=mock.Mock(isatty=lambda: tty), stderr=mock.Mock(isatty=lambda: False))):
            try:
                self.text = self.run_cli(*args)
            except SystemExit as stop:
                self.text = str(stop)
        return gone

    def test_no_command_shows_help(self):
        self.assertIn("scan", self.run_cli())

    def test_errors_are_one_plain_line(self):
        text = self.run_cli("top", self.home + "\\nothing")
        self.assertEqual((self.code, text.count("\n")), (1, 1))
        self.assertTrue(text.endswith(": " + self.home + "\\nothing\n"), text)

    def test_clean_asks_twice(self):
        self.assertEqual(self.clean("1", "recycle 1"), [self.target])
        self.assertEqual(self.clean("1", "yes"), [])
        self.assertEqual(self.clean("1", ""), [])
        self.assertEqual(self.clean(""), [])
        self.assertEqual(self.clean("2"), [])
        self.assertTrue(os.path.exists(self.target))

    def test_clean_needs_a_person_without_admin_rights(self):
        self.assertEqual(self.clean("1", "recycle 1", tty=False), [])
        self.assertEqual(self.clean("1", "recycle 1", admin=True), [])

    def test_permanent(self):
        args = ("clean", "--permanent")
        self.assertEqual(self.clean("1", "recycle 1", args=args), [])
        self.assertTrue(os.path.exists(self.target))
        self.assertEqual(self.clean("1", "delete 1", args=args), [])
        self.assertFalse(os.path.exists(self.target))
        self.assertTrue(os.path.exists(self.home + "\\app\\Cargo.toml"))

    def test_top(self):
        self.assertIn("app\\", self.run_cli("top", self.home))

    def test_caches(self):
        self.write("AppData\\Local\\pip\\Cache\\x", 5000)
        self.assertIn("pip cache purge", self.run_cli("scan", "--min", "1"))
        self.assertNotIn("pip cache purge", self.run_cli("scan"))
        self.assertNotIn("pip cache purge", self.run_cli("scan", self.home, "--min", "1"))

    def test_rules(self):
        self.assertIn("Rust build", self.run_cli("rules"))

    def test_why(self):
        self.assertIn("may go: Rust build", self.run_cli("why", self.target))
        os.unlink(self.home + "\\app\\Cargo.toml")
        self.assertIn("stays: no Cargo.toml", self.run_cli("why", self.target))
        self.assertIn("does not know", self.run_cli("why", self.home + "\\app"))
        self.assertIn("application data", self.run_cli("why", self.home + "\\AppData\\Local\\x"))
        self.assertIn("yarn cache clean", self.run_cli("why", self.home + "\\AppData\\Local\\Yarn\\Cache"))
        with self.assertRaises(SystemExit):
            self.run_cli("why", self.home + "\\nothing\\here")

    def test_spots(self):
        path = self.write("AppData\\Local\\npm-cache\\_cacache\\content-v2\\x", 30_000_000)
        self.write("AppData\\Local\\npm-cache\\_cacache\\index-v5\\x")
        self.assertIn("_cacache", self.run_cli("scan"))
        self.assertNotIn("_cacache", self.run_cli("scan", self.home))
        self.assertTrue(os.path.exists(path))

    def test_small_things_are_shown_and_cleaned_together(self):
        names = [self.write(f"app\\{part}\\__pycache__\\m.cpython-39.pyc", 6_000_000) for part in "ab"]
        self.assertIn("2 in app", self.run_cli("scan"))
        self.assertEqual(self.clean("2", "recycle 1"), [])
        self.assertEqual(self.clean("2", "recycle 2"), [os.path.dirname(name) for name in names])
        self.assertIn("a\\__pycache__", self.run_cli("scan", "--each", "--min", "0"))

    def test_what_stayed_is_named_with_its_reason(self):
        self.write("app\\__pycache__\\m.cpython-39.pyc", 20)
        self.write("app\\b\\__pycache__\\m.cpython-39.pyc", 10)
        def refuse(path):
            if path.endswith("b\\__pycache__") or path == self.target:
                raise OSError("in use")
        with mock.patch.object(cli, "Cleaner", lambda examiner, log, recycle, remove: Cleaner(examiner, log, refuse, remove)):
            self.clean("1-2", "recycle 3", args=("clean", "--min", "0"))
        self.assertIn("left  app\\target\n      app\\target: in use", self.text)
        self.assertIn("part  2 in app, 1 of them stayed\n      app\\b\\__pycache__: in use", self.text)

    def test_folders_that_cannot_be_looked_in(self):
        for path, why in ((self.home + "\\nothing", "no folder"), (self.home + "\\AppData\\Local", "application data")):
            with self.assertRaises(SystemExit) as stop:
                self.run_cli("scan", path)
            self.assertIn(why, str(stop.exception))
