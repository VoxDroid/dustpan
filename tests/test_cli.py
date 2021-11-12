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

    def test_older(self):
        self.assertNotIn(self.target, self.run_cli("scan", self.home, "--older", "1d"))

    def test_json(self):
        import json
        self.assertEqual([f["path"] for f in json.loads(self.run_cli("scan", "--json"))], [self.target])

    def clean(self, *answers, args=("clean", "--apply"), admin=False, tty=True):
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

    def test_clean_without_apply_only_looks(self):
        self.assertEqual(self.clean(args=("clean",)), [])
        self.assertIn("only a look", self.text)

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
        args = ("clean", "--apply", "--permanent")
        self.assertEqual(self.clean("1", "recycle 1", args=args), [])
        self.assertTrue(os.path.exists(self.target))
        self.assertEqual(self.clean("1", "delete 1", args=args), [])
        self.assertFalse(os.path.exists(self.target))
        self.assertTrue(os.path.exists(self.home + "\\app\\Cargo.toml"))

    def test_top(self):
        self.assertIn("app\\", self.run_cli("top", self.home))

    def test_drives(self):
        self.assertIn("free of", self.run_cli("drives"))

    def test_caches(self):
        self.write("AppData\\Local\\pip\\Cache\\x", 5000)
        self.assertIn("pip cache purge", self.run_cli("caches"))

    def test_rules(self):
        self.assertIn("rust-target", self.run_cli("rules"))

    def test_why(self):
        self.assertIn("would be offered", self.run_cli("why", self.target))
        os.unlink(self.home + "\\app\\Cargo.toml")
        self.assertIn("missing: Cargo.toml", self.run_cli("why", self.target))
        self.assertIn("No rule", self.run_cli("why", self.home + "\\app"))

    def test_history(self):
        self.assertIn("Nothing", self.run_cli("history"))
        self.clean("1", "recycle 1")
        self.assertIn("recycled", self.run_cli("history"))

    def test_spots(self):
        path = self.write("AppData\\Local\\npm-cache\\_cacache\\content-v2\\x", 3_000_000)
        self.write("AppData\\Local\\npm-cache\\_cacache\\index-v5\\x")
        self.assertIn("_cacache", self.run_cli("scan"))
        self.assertNotIn("_cacache", self.run_cli("scan", self.home))
        self.assertTrue(os.path.exists(path))

    def test_a_line_added_while_the_list_is_shown(self):
        def answer(question):
            if "numbers" in question:
                return "1"
            self.write("AppData\\Local\\dustpan\\leave.txt")
            with open(self.home + "\\AppData\\Local\\dustpan\\leave.txt", "w", encoding="utf-8") as file:
                file.write(self.home + "\\app\n")
            return "recycle 1"
        gone = []
        with mock.patch("builtins.input", answer), mock.patch.object(cli, "recycle", gone.append), \
                mock.patch.object(cli.windows, "is_admin", lambda: False), \
                mock.patch.object(cli, "sys", mock.Mock(wraps=sys, platform="win32", stdin=mock.Mock(isatty=lambda: True),
                                                        stdout=mock.Mock(isatty=lambda: True), stderr=mock.Mock(isatty=lambda: False))):
            self.assertIn("leave-alone list", self.run_cli("clean", "--apply"))
        self.assertEqual(gone, [])
