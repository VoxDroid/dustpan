"""Many things as one entry in the bin. Everything here is in temporary folders."""
import dataclasses
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

from dustpan.disk import Disk
from dustpan.examine import Find
from dustpan.interrupt import Held
from dustpan.measure import Measure
from dustpan.rules import by_key

if sys.platform == "win32":
    from dustpan.clean import Cleaner
    from dustpan.together import Together


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class TogetherTest(unittest.TestCase):
    def setUp(self):
        folder, elsewhere = tempfile.TemporaryDirectory(), tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.addCleanup(elsewhere.cleanup)
        self.top, self.bin = os.path.realpath(folder.name), os.path.realpath(elsewhere.name)
        for name in "abc":
            os.mkdir(os.path.join(self.top, name))
            with open(os.path.join(self.top, name, "file"), "w") as file:
                file.write(name)
        self.finds = [self.find(name) for name in "abc"]

    def find(self, name):
        path = os.path.join(self.top, name)
        return Find(by_key("old-temp"), path, Measure(), Disk().identity(path))

    def recycle(self, path):
        os.rename(path, os.path.join(self.bin, str(len(os.listdir(self.bin)))))

    def go(self, recycle=None, again=lambda find: ""):
        with Held() as self.held:
            return list(Together(Disk(), recycle or self.recycle, again).clean(self.finds, self.held).values())

    def whole(self):
        """Is everything where it was, with nothing next to it?"""
        return {name: os.listdir(os.path.join(self.top, name)) for name in os.listdir(self.top)} == dict.fromkeys("abc", ["file"])

    def test_all_go_as_one(self):
        self.assertEqual(self.go(), ["", "", ""])
        box, = os.listdir(self.bin)
        self.assertEqual((os.listdir(self.top), sorted(os.listdir(os.path.join(self.bin, box)))), ([], ["a", "b", "c"]))

    def test_what_is_in_use_stays(self):
        with open(os.path.join(self.top, "b", "file")):
            answers = self.go()
        self.assertEqual([bool(why) for why in answers], [False, True, False])
        self.assertEqual(os.listdir(self.top), ["b"])

    def test_a_running_program_does_not_hold_up_the_rest(self):
        program = os.path.join(self.top, "c", "waiting.exe")
        shutil.copy(os.path.join(os.environ["SystemRoot"], "System32", "more.com"), program)
        process = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL)
        try:
            self.assertEqual([bool(why) for why in self.go()], [False, False, True])
        finally:
            process.communicate()

    def test_each_is_looked_at_right_before_it_moves(self):
        def again(find):
            there = [name for name in "abc" if os.path.exists(os.path.join(self.top, name))]
            return "" if there[0] == os.path.basename(find.path) else "not its turn"
        self.assertEqual(self.go(again=again), ["", "", ""])
        self.setUp()
        self.assertEqual(self.go(again=lambda find: "no" if find.path.endswith("b") else ""), ["", "no", ""])

    def test_something_else_in_its_place(self):
        path = os.path.join(self.top, "b")
        os.rename(path, os.path.join(self.bin, "b"))
        os.mkdir(path)
        self.assertIn("taken its place", self.go()[1])
        self.assertEqual(os.listdir(self.top), ["b"])

    def test_a_stranger_that_cannot_leave_the_box_does_not_go_to_the_bin(self):
        self.finds[1] = dataclasses.replace(self.finds[1], identity=self.finds[0].identity)
        rename = os.rename

        def no_way_back(old, new):
            if new.endswith(os.path.join(self.top, "b")):
                raise PermissionError(13, "no")
            rename(old, new)
        with mock.patch("dustpan.together.os.rename", no_way_back):
            answers = self.go()
        self.assertEqual((answers[0], answers[2]), ("", ""))
        self.assertIn("it is now", answers[1])
        self.assertTrue(os.path.exists(answers[1].split("it is now ")[1]))
        self.assertEqual(len(os.listdir(self.bin)), 1)

    def test_everything_goes_back_when_the_bin_says_no(self):
        def full(path):
            raise OSError("too big")
        self.assertEqual(self.go(full), ["too big"] * 3)
        self.assertTrue(self.whole())

    def test_one_that_the_bin_refuses_does_not_keep_the_others(self):
        def picky(path):
            if "b" in os.listdir(path):
                raise OSError("not b")
            self.recycle(path)
        self.assertEqual(self.go(picky), ["", "not b", ""])
        self.assertEqual(os.listdir(self.top), ["b"])

    def test_paths_that_are_too_long_for_the_bin(self):
        os.makedirs("\\\\?\\" + os.path.join(self.top, "a", "x" * 100, "y" * 100))
        self.assertIn("too long", self.go()[0])
        self.assertEqual(os.listdir(self.top), ["a"])

    def test_ctrl_c_at_any_moment_and_more_than_once(self):
        rename, mkdir = os.rename, os.mkdir
        for moment in range(1, 8):
            for presses in (1, 3):
                calls = [0]
                def press(real):
                    def call(*args):
                        calls[0] += 1
                        if moment <= calls[0] < moment + presses:
                            signal.raise_signal(signal.SIGINT)
                        return real(*args)
                    return call
                def refuse(path):
                    raise OSError("no")
                with mock.patch("os.rename", press(rename)), mock.patch("os.mkdir", press(mkdir)):
                    self.go(press(refuse))
                self.assertTrue(self.held.stopped or calls[0] < moment, moment)
                self.assertTrue(self.whole(), moment)

    def test_ctrl_c_when_the_bin_has_them_already(self):
        def late(path):
            self.recycle(path)
            raise KeyboardInterrupt
        self.assertEqual(self.go(late), ["", "", ""])
        self.assertTrue(self.held.stopped)

    def test_what_cannot_go_back_is_named(self):
        def no(path):
            os.makedirs(os.path.join(self.top, "a"), exist_ok=True)
            raise OSError("no")
        answers = self.go(no)
        self.assertTrue(os.path.exists(os.path.join(answers[0].split("it is now ")[1], "file")))
        self.assertEqual(answers[1:], ["no", "no"])

    def test_gone_but_not_in_the_bin_is_not_called_done(self):
        def lost(path):
            shutil.rmtree(path)
            raise OSError("it is gone")
        self.assertEqual(self.go(lost), ["it is gone"] * 3)

    def test_an_unexpected_error_leaves_nothing_behind(self):
        def broken(path):
            if path.endswith("c"):
                raise OSError("broken console")
        together = Together(Disk(), self.recycle, lambda find: "", broken)
        self.assertEqual(list(together.clean(self.finds, Held()).values())[2], "broken console")
        self.assertTrue(self.whole())
        def worse(path):
            if path.endswith("c"):
                raise RuntimeError
        self.setUp()
        with self.assertRaises(RuntimeError):
            Together(Disk(), self.recycle, lambda find: "", worse).clean(self.finds, Held())
        self.assertTrue(self.whole())

    def test_a_full_disk_after_the_first_half(self):
        calls, mkdir = [], os.mkdir
        def full(path):
            calls.append(path)
            if len(calls) == 3:
                raise OSError("no space left")
            mkdir(path)
        def picky(path):
            if len(os.listdir(path)) > 2:
                raise OSError("too many")
            self.recycle(path)
        with mock.patch("os.mkdir", full):
            self.assertEqual(self.go(picky), ["", "too many", "too many"])
        self.assertEqual(sorted(os.listdir(self.top)), ["b", "c"])


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class CleanerTogetherTest(unittest.TestCase):
    """The window's Stop, and errors nobody expects, in the middle of a group."""

    def setUp(self):
        folder, elsewhere = tempfile.TemporaryDirectory(), tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.addCleanup(elsewhere.cleanup)
        self.top, self.bin = os.path.realpath(folder.name), os.path.realpath(elsewhere.name)
        self.names = [f"t{n:02}" for n in range(12)]
        for name in self.names:
            os.mkdir(os.path.join(self.top, name))
        self.finds = [Find(by_key("old-temp"), os.path.join(self.top, name), Measure(),
                           Disk().identity(os.path.join(self.top, name))) for name in self.names]
        self.log = []

    def add(self, how, finds, note=""):
        self.log += [(how, os.path.basename(find.path), note) for find in finds]

    def recycle(self, path):
        os.rename(path, os.path.join(self.bin, str(len(os.listdir(self.bin)))))

    def cleaner(self, recycle=None):
        cleaner = Cleaner(SimpleNamespace(disk=Disk()), self, recycle or self.recycle, None)
        cleaner._again = lambda find: ""
        return cleaner

    def test_stop_puts_everything_back(self):
        for after in (1, 5, 12):
            seen = []
            results = self.cleaner().clean(self.finds, progress=seen.append, cancelled=lambda: len(seen) >= after)
            self.assertEqual(len(seen), after)
            self.assertEqual({(r.done, r.text, r.moved) for r in results}, {(False, "stopped before it", False)})
            self.assertEqual((sorted(os.listdir(self.top)), os.listdir(self.bin)), (self.names, []))
        self.assertNotIn("recycled", [how for how, _, _ in self.log])

    def test_what_went_before_an_unexpected_error_is_still_said_to_have_gone(self):
        calls = []
        def recycle(path):
            calls.append(path)
            if len(calls) == 1:
                raise OSError("too much at once")
            if len(calls) == 3:
                raise RuntimeError("odd")
            self.recycle(path)
        results = self.cleaner(recycle).clean(self.finds)
        self.assertEqual([r.done for r in results], [True] * 6 + [False] * 6)
        self.assertEqual({r.text for r in results[6:]}, {"odd"})
        self.assertEqual(sorted(os.listdir(self.top)), self.names[6:])
        self.assertEqual([how for how, _, _ in self.log].count("recycled"), 6)

    def test_an_unexpected_error_after_the_box_is_gone_is_not_called_done(self):
        def lost(path):
            shutil.rmtree(path)
            raise RuntimeError
        results = self.cleaner(lost).clean(self.finds)
        self.assertEqual({(r.done, r.text, r.moved) for r in results}, {(False, "RuntimeError", True)})
