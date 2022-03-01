"""Many things as one entry in the bin. Everything here is in temporary folders."""
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from dustpan.disk import Disk
from dustpan.examine import Find
from dustpan.measure import Measure
from dustpan.rules import by_key

if sys.platform == "win32":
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

    def go(self, recycle=None):
        self.together = Together(Disk(), recycle or self.recycle)
        return list(self.together.clean(self.finds).values())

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

    def test_something_else_in_its_place(self):
        path = os.path.join(self.top, "b")
        os.rename(path, os.path.join(self.bin, "b"))
        os.mkdir(path)
        self.assertIn("taken its place", self.go()[1])
        self.assertEqual(os.listdir(self.top), ["b"])

    def test_everything_goes_back_when_the_bin_says_no(self):
        def full(path):
            raise OSError("too big")
        self.assertEqual(self.go(full), ["too big"] * 3)
        self.assertTrue(self.whole())

    def test_ctrl_c_puts_everything_back(self):
        rename = os.rename
        def press(old, new):
            rename(old, new)
            if new.endswith("a") and "dustpan" in new:
                signal.raise_signal(signal.SIGINT)
        with mock.patch("os.rename", press):
            self.assertEqual(self.go(), ["stopped"] + ["stopped before it"] * 2)
        self.assertTrue(self.together.stopped and self.whole())
        def later(path):
            raise KeyboardInterrupt
        self.assertEqual(self.go(later), ["stopped"] * 3)
        self.assertTrue(self.whole())

    def test_a_second_ctrl_c_does_not_stop_the_way_back(self):
        rename = os.rename
        def press(old, new):
            rename(old, new)
            signal.raise_signal(signal.SIGINT)
        with mock.patch("os.rename", press):
            self.go()
        self.assertTrue(self.together.stopped and self.whole())

    def test_ctrl_c_while_the_bin_works_lets_it_finish(self):
        def late(path):
            signal.raise_signal(signal.SIGINT)
            self.recycle(path)
        self.assertEqual(self.go(late), ["", "", ""])
        self.assertTrue(self.together.stopped)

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
