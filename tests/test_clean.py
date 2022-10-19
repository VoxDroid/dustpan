import dataclasses
import unittest

from dustpan import paths
from dustpan.clean import Cleaner
from dustpan.examine import Examiner
from dustpan.guard import Guard
from dustpan.rules import by_key
from tests.fake import NOW, FakeDisk, places

RUST = {"D:\\w\\a\\Cargo.toml": 1, "D:\\w\\a\\target\\.rustc_info.json": 10}
VENV = {"D:\\w\\a\\setup.py": 1, "D:\\w\\a\\venv\\pyvenv.cfg": 10}


class FakeLog(list):
    def add(self, how, finds, note=""):
        self.append(how)
        self.lines = getattr(self, "lines", []) + [(how, note)]


class CleanTest(unittest.TestCase):
    def setUp(self):
        self.gone, self.log = [], FakeLog()

    def cleaner(self, disk):
        examiner = Examiner(disk, Guard(places()), NOW)
        return examiner, Cleaner(examiner, self.log, lambda path: self.gone.append(("bin", path)),
                                 lambda disk, path, identity, aside: self.gone.append(("ever", path)))

    def test_recycles_what_was_found(self):
        examiner, cleaner = self.cleaner(FakeDisk(RUST))
        self.assertTrue(cleaner.clean([examiner.examine(by_key("rust-target"), "D:\\w\\a\\target")])[0].done)
        self.assertEqual(len(self.gone), 1)
        self.assertEqual(self.log, ["recycling", "recycled"])

    def test_looks_again_first(self):
        find = self.cleaner(FakeDisk(RUST))[0].examine(by_key("rust-target"), "D:\\w\\a\\target")
        changed = [
            {"D:\\w\\a\\target\\.rustc_info.json": 10},                       # Cargo.toml is gone
            {**RUST, "D:\\w\\a\\target\\new": 1},                             # something new in it
            {**RUST, "D:\\w\\a\\target\\.git\\HEAD": 1},
            {"D:\\w\\a\\Cargo.toml": 1},                                      # nothing there any more
            dict(RUST),                                                       # looks the same, is another folder
        ]
        for files in changed:
            self.assertFalse(self.cleaner(FakeDisk(files))[1].clean([find])[0].done)
        self.assertEqual((self.gone, self.log), ([], []))

    def test_an_error_is_told_not_raised(self):
        examiner, cleaner = self.cleaner(FakeDisk(RUST))
        def broken(path):
            raise OSError("in use")
        cleaner._recycle = broken
        result, = cleaner.clean([examiner.examine(by_key("rust-target"), "D:\\w\\a\\target")])
        self.assertEqual((result.done, result.text), (False, "in use"))

    def test_permanent_is_only_for_what_comes_back(self):
        examiner, cleaner = self.cleaner(FakeDisk({**RUST, **VENV}))
        for key, name in (("rust-target", "target"), ("python-venv", "venv")):
            cleaner.clean([examiner.examine(by_key(key), "D:\\w\\a\\" + name)], permanent=True)
        self.assertEqual([how for how, _ in self.gone], ["ever", "bin"])

    def test_no_log_no_cleaning(self):
        examiner, cleaner = self.cleaner(FakeDisk(RUST))
        def full(how, finds, note=""):
            raise OSError("disk full")
        self.log.add = full
        self.assertFalse(cleaner.clean([examiner.examine(by_key("rust-target"), "D:\\w\\a\\target")])[0].done)
        self.assertEqual(self.gone, [])

    def many(self, disk):
        temp = places().temp
        examiner, cleaner = self.cleaner(disk)
        return examiner, cleaner, [examiner.examine(by_key("old-temp"), f"{temp}\\old{n}") for n in range(12)]

    def test_many_from_one_folder_go_together(self):
        from unittest import mock
        files = {f"{places().temp}\\old{n}\\x": 5 for n in range(12)}
        for stopped in (False, True):
            _, cleaner, finds = self.many(FakeDisk(files))
            answers = {find.path: "" for find in finds}
            answers[finds[3].path] = "in use"
            def together(finds, held):
                held.stopped = stopped
                return answers
            with mock.patch("dustpan.clean.Together", return_value=mock.Mock(clean=together)):
                if stopped:
                    with self.assertRaises(KeyboardInterrupt):
                        cleaner.clean(finds)
                else:
                    self.assertEqual([result.done for result in cleaner.clean(finds, permanent=True)].index(False), 3)
        self.assertEqual(self.log, ["recycling", "recycled", "stayed"] * 2)
        self.assertEqual(self.gone, [])

    def test_many_are_looked_at_again_too(self):
        files = {f"{places().temp}\\old{n}\\x": 5 for n in range(12)}
        examiner, cleaner, finds = self.many(FakeDisk(files))
        examiner.disk = FakeDisk(files)         # looks the same, is not
        from unittest import mock
        with mock.patch("os.mkdir"), mock.patch("os.rmdir"), mock.patch("os.path.lexists", lambda path: False):
            self.assertFalse(any(result.done for result in cleaner.clean(finds)))

    def test_ctrl_c_while_the_log_is_written_stops_the_batch(self):
        import signal
        class Pressed(FakeLog):
            def add(self, how, finds, note=""):
                super().add(how, finds)
                if how == "recycling":
                    signal.raise_signal(signal.SIGINT)
        for fails in (False, True):
            self.log = Pressed()
            _, cleaner, finds = self.many(FakeDisk({f"{places().temp}\\old{n}\\x": 5 for n in range(12)}))
            if fails:
                add = self.log.add
                def full(how, finds, note=""):
                    add(how, finds)
                    raise OSError("disk full")
                self.log.add = full
            with self.assertRaises(KeyboardInterrupt):
                cleaner.clean(finds)
            self.assertEqual((self.gone, "recycled" in self.log), ([], False))

class AfterTest(unittest.TestCase):
    """What is said, and written down, when cleaning does not go to plan."""

    def setUp(self):
        self.log, self.notes = FakeLog(), []
        self.disk = FakeDisk(RUST)
        self.examiner = Examiner(self.disk, Guard(places()), NOW)
        self.find = self.examiner.examine(by_key("rust-target"), "D:\\w\\a\\target")

    def cleaner(self, recycle=lambda path: None, remove=lambda *args: None):
        return Cleaner(self.examiner, self.log, recycle, remove)

    def lose(self):
        del self.disk.entries[paths.key(self.find.path)]

    def test_what_is_no_longer_at_its_path_says_so(self):
        for gone in (False, True):
            def recycle(path):
                if gone:
                    self.lose()
                raise OSError("no")
            result, = self.cleaner(recycle).clean([self.find])
            self.assertEqual((result.done, result.moved, result.tried), (False, gone, True))

    def test_something_else_at_the_path_is_not_where_it_was(self):
        other = dataclasses.replace(self.find, identity=(0, 0))
        result, = self.cleaner().clean([other])
        self.assertEqual((result.done, result.moved, result.tried), (False, True, False))

    def test_an_error_that_is_no_oserror_is_an_answer_too(self):
        def broken(path):
            raise RuntimeError
        result, = self.cleaner(broken).clean([self.find])
        self.assertEqual((result.done, result.text), (False, "RuntimeError"))
        self.assertEqual(self.log, ["recycling", "failed"])

    def test_what_is_known_is_kept_when_a_later_one_goes_wrong(self):
        cleaner = self.cleaner()
        answers = iter(["", RuntimeError("odd")])
        def again(find):
            answer = next(answers)
            if answer:
                raise answer
            return answer
        cleaner._again = again
        results = cleaner.clean([self.find, self.find])
        self.assertEqual([(r.done, r.text) for r in results], [(True, "recycled"), (False, "odd")])

    def test_the_history_knows_the_other_name_before_it_is_given(self):
        def remove(disk, path, identity, aside):
            self.notes.append((aside, list(self.log.lines)))
        self.cleaner(remove=remove).clean([self.find], permanent=True)
        (aside, before), = self.notes
        self.assertEqual(paths.parent(aside), paths.parent(self.find.path))
        self.assertTrue(paths.name(aside).startswith(".dustpan-"))
        self.assertEqual(before, [("deleting", "by way of " + aside)])
