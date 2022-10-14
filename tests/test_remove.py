"""Deleting for good. Everything here happens in temporary folders."""
import os
import stat
import sys
import tempfile
import time
import unittest

from dustpan.disk import Disk
from dustpan.remove import NotRemoved, PartlyRemoved, remove


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class RemoveTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = os.path.realpath(folder.name)
        self.goes = os.path.join(self.top, "goes")
        self.write("goes", "sub", "file")

    def write(self, *names):
        path = os.path.join(self.top, *names)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as file:
            file.write("x")
        return path

    def remove(self, path=None):
        path = path or self.goes
        for tries in range(4):
            try:
                return remove(Disk(), path, Disk().identity(path))
            except NotRemoved:
                # A virus scanner may hold a new file for a moment.
                if tries == 3:
                    raise
                time.sleep(0.2)

    def test_only_what_was_asked(self):
        self.write("stays", "file")
        self.remove()
        self.assertEqual(os.listdir(self.top), ["stays"])

    def test_one_file(self):
        self.remove(self.write("goes", "single"))
        self.assertEqual(os.listdir(self.goes), ["sub"])

    def test_what_a_junction_points_to_stays(self):
        import _winapi
        kept = self.write("stays", "file")
        _winapi.CreateJunction(os.path.join(self.top, "stays"), os.path.join(self.goes, "sub", "door"))
        os.mkdir(os.path.join(self.top, "nowhere"))
        _winapi.CreateJunction(os.path.join(self.top, "nowhere"), os.path.join(self.goes, "broken"))
        os.rmdir(os.path.join(self.top, "nowhere"))
        self.remove()
        self.assertFalse(os.path.exists(self.goes))
        self.assertTrue(os.path.exists(kept))

    def test_what_a_symlink_points_to_stays(self):
        kept = self.write("stays", "file")
        try:
            os.symlink(kept, os.path.join(self.goes, "link"))
            os.symlink(os.path.dirname(kept), os.path.join(self.goes, "folder"), target_is_directory=True)
        except OSError:
            self.skipTest("symlinks are not allowed here")
        self.remove()
        self.assertTrue(os.path.exists(kept))

    def test_read_only_files_and_their_other_names(self):
        kept = self.write("stays", "file")
        os.link(kept, os.path.join(self.goes, "same"))
        os.chmod(kept, stat.S_IREAD)
        self.remove()
        self.assertFalse(os.path.exists(self.goes))
        self.assertFalse(os.stat(kept).st_mode & stat.S_IWRITE)
        os.chmod(kept, stat.S_IWRITE)

    def test_a_running_program_stays_whole(self):
        import shutil
        import subprocess
        program = os.path.join(self.goes, "waiting.exe.old")
        shutil.copy(os.path.join(os.environ["SystemRoot"], "System32", "more.com"), program)
        process = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL)
        try:
            with self.assertRaises(NotRemoved):
                self.remove()
            self.assertEqual(sorted(os.listdir(self.goes)), ["sub", "waiting.exe.old"])
        finally:
            process.communicate()
        self.remove()
        self.assertFalse(os.path.exists(self.goes))

    def test_very_deep_folders(self):
        path = "\\\\?\\" + self.goes
        for _ in range(1200):
            path += "\\d"
            os.mkdir(path)
        self.remove()
        self.assertFalse(os.path.exists(self.goes))

    def test_ctrl_c_says_what_is_left(self):
        from unittest import mock
        from dustpan.remove import Stopped
        import signal
        def press(path):
            signal.raise_signal(signal.SIGINT)
        with mock.patch("dustpan.windows.delete", press), self.assertRaises(Stopped) as caught:
            self.remove()
        left, = os.listdir(self.top)
        self.assertIn(left, str(caught.exception))
        self.assertFalse(caught.exception.done)

    def test_ctrl_c_is_not_lost_behind_an_error(self):
        from unittest import mock
        import signal
        from dustpan.remove import Stopped
        def press(old, new):
            signal.raise_signal(signal.SIGINT)
            raise PermissionError(13, "Access is denied")
        with mock.patch("os.rename", press), self.assertRaises(Stopped) as caught:
            self.remove()
        self.assertIn("in use", str(caught.exception))
        self.assertTrue(os.path.exists(self.goes))

    def test_a_folder_name_does_not_make_a_program(self):
        path = self.write("goes", "shop.com.au", "notes.txt")
        os.chmod(path, stat.S_IREAD)
        self.remove()
        self.assertFalse(os.path.exists(self.goes))

    def test_ctrl_c_before_the_first_deletion_changes_nothing(self):
        from unittest import mock
        import signal
        from dustpan.remove import Stopped
        rename = os.rename
        def press(old, new):
            rename(old, new)
            signal.raise_signal(signal.SIGINT)
        with mock.patch("os.rename", press), self.assertRaises(Stopped) as caught:
            self.remove()
        self.assertEqual((os.listdir(self.top), os.listdir(self.goes)), (["goes"], ["sub"]))
        self.assertFalse(caught.exception.done)

    def test_a_folder_in_use_stays_whole(self):
        with open(os.path.join(self.goes, "sub", "file")):
            with self.assertRaises(NotRemoved):
                self.remove()
        self.assertEqual(os.listdir(self.goes), ["sub"])
        self.assertEqual(os.listdir(self.top), ["goes"])

    def test_something_else_in_its_place(self):
        before = Disk().identity(self.goes)
        os.rename(self.goes, os.path.join(self.top, "moved"))
        kept = self.write("goes", "new")
        with self.assertRaises(NotRemoved):
            remove(Disk(), self.goes, before)
        self.assertTrue(os.path.exists(kept))

    def test_long_paths(self):
        deep = os.path.join(self.goes, *["folder-with-a-long-name"] * 14)
        os.makedirs("\\\\?\\" + deep)
        self.remove()
        self.assertFalse(os.path.exists(self.goes))

    def test_what_is_left_is_said(self):
        from unittest import mock
        from dustpan import windows
        real = windows.delete
        def stubborn(path):
            if path.endswith("file"):
                raise PermissionError(13, "Access is denied")
            real(path)
        with mock.patch.object(windows, "delete", stubborn), self.assertRaises(PartlyRemoved) as caught:
            self.remove()
        left, = os.listdir(self.top)
        self.assertIn(left, str(caught.exception))

    def test_an_error_nobody_expects_gives_the_old_name_back(self):
        from unittest import mock
        identity = Disk().identity(self.goes)
        disk = mock.Mock(identity=mock.Mock(side_effect=RuntimeError("odd")))
        for broken in (mock.patch("dustpan.remove.running", side_effect=ValueError("odd")), None):
            with self.assertRaises((ValueError, RuntimeError)):
                if broken:
                    with broken:
                        remove(Disk(), self.goes, identity)
                else:
                    remove(disk, self.goes, identity)
            self.assertEqual((os.listdir(self.top), os.listdir(self.goes)), (["goes"], ["sub"]))

    def test_ctrl_c_is_not_lost_behind_an_error_nobody_expects(self):
        from unittest import mock
        import signal
        from dustpan.remove import Stopped
        def press(*_):
            signal.raise_signal(signal.SIGINT)
            raise ValueError("odd")
        with mock.patch("dustpan.remove.running", press), self.assertRaises(Stopped):
            self.remove()
        self.assertEqual(os.listdir(self.goes), ["sub"])

    def test_an_error_nobody_expects_half_way_still_says_what_is_left(self):
        from unittest import mock
        with mock.patch("dustpan.windows.delete", side_effect=RuntimeError), self.assertRaises(PartlyRemoved) as caught:
            self.remove()
        left, = os.listdir(self.top)
        self.assertIn(left, str(caught.exception))
