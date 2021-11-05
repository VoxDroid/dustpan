import unittest

from dustpan.examine import Examiner, Find
from dustpan.guard import Guard
from dustpan.rules import by_key
from tests.fake import NOW, FakeDisk, places
from tests.fake import index

RUST = {"D:\\w\\a\\Cargo.toml": 1, "D:\\w\\a\\target\\.rustc_info.json": 10, "D:\\w\\a\\target\\debug\\a.exe": 500}


class ExamineTest(unittest.TestCase):
    def ask(self, files, path="D:\\w\\a\\target", key="rust-target", **more):
        return Examiner(FakeDisk(files, **more), Guard(places()), NOW).examine(by_key(key), path)

    def test_found(self):
        found = self.ask(RUST)
        self.assertIsInstance(found, Find)
        self.assertEqual(found.measure.size, 510)

    def test_reasons_to_leave(self):
        inside = "D:\\w\\a\\target\\"
        self.assertIn("git repository", self.ask({**RUST, inside + "x\\.git\\HEAD": 1}).why)
        self.assertIn("special", self.ask(RUST, special=[inside + "cloud"]).why)
        self.assertIn("read", self.ask(RUST, locked=[inside + "debug"]).why)
        self.assertIn("read", self.ask(RUST, locked=[inside[:-1]]).why)
        self.assertEqual(self.ask(RUST, "D:\\w\\a\\debug").why, "gone")
        self.assertEqual(self.ask({**RUST, "D:\\w\\a\\out\\x": 1}, "D:\\w\\a\\out").why, "another name")

    def test_a_link_with_the_right_name(self):
        self.assertEqual(self.ask({"D:\\w\\a\\Cargo.toml": 1}, links=["D:\\w\\a\\target"]).why, "a link")

    def test_what_git_has(self):
        self.assertEqual(self.ask({**RUST, "D:\\w\\.git\\index": index(["a/target/x"])}).why, "git has files of it")
        self.assertIsInstance(self.ask({**RUST, "D:\\w\\.git\\index": index(["a/src/x"])}), Find)
        self.assertIn("cannot tell", self.ask({**RUST, "D:\\w\\.git\\index": "damaged"}).why)

    def test_keep_file(self):
        for path in ("D:\\w\\.dustpan-keep", "D:\\w\\a\\target\\.dustpan-keep"):
            self.assertIn("keep", self.ask({**RUST, path: 0}).why)

    def test_temp(self):
        temp = places().temp
        files = {temp + "\\old\\x": 9, temp + "\\new\\x": 9, temp + "\\repo\\.git\\HEAD": 1}
        ages = {temp + "\\new\\x": 6}
        self.assertIsInstance(self.ask(files, temp + "\\old", "old-temp", ages=ages), Find)
        self.assertEqual(self.ask(files, temp + "\\new", "old-temp", ages=ages).why, "changed 6 days ago")
        self.assertIn("git", self.ask(files, temp + "\\repo", "old-temp").why)
        self.assertEqual(self.ask(files, temp + "\\old\\x", "old-temp").why, "not where the rule says")
        self.assertEqual(self.ask({"D:\\w\\x\\y": 1}, "D:\\w\\x", "old-temp").why, "not where the rule says")

    def test_keep_file_deep_inside(self):
        for name in (".dustpan-keep", ".dustpan-keep.txt"):
            self.assertIn("keep", self.ask({**RUST, "D:\\w\\a\\target\\mine\\" + name: 0}).why)
