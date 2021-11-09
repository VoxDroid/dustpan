"""The real disk, only in temporary folders."""
import os
import sys
import tempfile
import unittest

from dustpan.disk import Disk
from dustpan.measure import measure


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class DiskTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = os.path.realpath(folder.name)

    def write(self, *names, data=b"x"):
        path = os.path.join(self.top, *names)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as file:
            file.write(data)
        return path

    def test_listing(self):
        self.write("a.txt", data=b"12345")
        self.write("sub", "b.txt")
        found = {e.name: e for e in Disk().listing(self.top)}
        self.assertEqual((found["a.txt"].size, found["a.txt"].folder), (5, False))
        self.assertTrue(found["sub"].folder)

    def test_look_at_nothing(self):
        self.assertIsNone(Disk().look(os.path.join(self.top, "no", "such")))

    def test_read(self):
        self.assertEqual(Disk().read(self.write("a", data=b"abcdef"), 3), b"abc")

    def test_a_junction_is_a_link(self):
        import _winapi
        self.write("outside", "big", data=b"x" * 5000)
        self.write("inside", "small", data=b"x" * 7)
        _winapi.CreateJunction(os.path.join(self.top, "outside"), os.path.join(self.top, "inside", "door"))
        disk = Disk()
        self.assertEqual(disk.look(os.path.join(self.top, "inside", "door")).link, "link")
        total = measure(disk, disk.look(os.path.join(self.top, "inside")))
        self.assertEqual((total.size, total.files, total.links), (7, 1, 1))

    def test_long_paths(self):
        deep = os.path.join(self.top, *["folder-with-a-long-name"] * 14)
        os.makedirs("\\\\?\\" + deep)
        with open("\\\\?\\" + deep + "\\file", "wb") as file:
            file.write(b"abc")
        self.assertGreater(len(deep), 300)
        self.assertEqual([e.size for e in Disk().listing(deep)], [3])
        self.assertEqual(Disk().look(deep + "\\file").size, 3)

    def test_identity_stays_when_renamed(self):
        path = self.write("a")
        before = Disk().identity(path)
        os.rename(path, path + "2")
        self.assertEqual(Disk().identity(path + "2"), before)
        self.assertNotEqual(Disk().identity(self.write("a")), before)

    def test_short_names(self):
        import ctypes
        path = self.write("a folder with a long name", "file")
        short = ctypes.create_unicode_buffer(500)
        ctypes.windll.kernel32.GetShortPathNameW(path, short, 500)
        self.assertEqual(Disk().real(path).lower(), path.lower())
        self.assertEqual(Disk().real(short.value).lower(), path.lower())

    def test_temp_is_on_a_built_in_drive(self):
        self.assertTrue(Disk().local(self.top))

    def test_cloud_files_are_special(self):
        from types import SimpleNamespace
        from dustpan.disk import entry
        info = SimpleNamespace(st_file_attributes=0x400020, st_ctime=0, st_mtime=0, st_size=5, st_reparse_tag=0)
        self.assertEqual(entry("x", "D:\\x", info).link, "special")
