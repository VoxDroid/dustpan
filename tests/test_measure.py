import unittest

from dustpan.measure import measure
from tests.fake import NOW, DAY, FakeDisk


class MeasureTest(unittest.TestCase):
    def test_adds_up(self):
        disk = FakeDisk({"D:\\a\\1": 10, "D:\\a\\b\\2": 20}, ages={"D:\\a\\b\\2": 3})
        total = measure(disk, disk.look("D:\\a"))
        self.assertEqual((total.size, total.files, total.folders), (30, 2, 1))
        self.assertEqual(total.changed, NOW - 3 * DAY)

    def test_links_are_not_followed(self):
        disk = FakeDisk({"D:\\a\\1": 10}, links=["D:\\a\\door"], special=["D:\\a\\cloud"])
        total = measure(disk, disk.look("D:\\a"))
        self.assertEqual((total.size, total.links, total.special), (10, 1, 1))

    def test_locked_folders_are_counted(self):
        disk = FakeDisk({"D:\\a\\1": 10, "D:\\a\\b\\2": 20}, locked=["D:\\a\\b"])
        total = measure(disk, disk.look("D:\\a"))
        self.assertEqual((total.size, total.locked), (10, 1))

    def test_repositories_are_counted(self):
        disk = FakeDisk({"D:\\a\\x\\.git\\HEAD": 10, "D:\\a\\y\\.git": 20})
        self.assertEqual(measure(disk, disk.look("D:\\a")).repos, 2)

    def test_bare_repositories_are_counted(self):
        disk = FakeDisk({"D:\\a\\b.git\\" + name: 1 for name in ("HEAD", "objects\\x", "refs\\y")}, links=["D:\\a\\c\\.git"])
        self.assertEqual(measure(disk, disk.look("D:\\a")).repos, 2)

    def test_stops_when_something_is_too_new(self):
        disk = FakeDisk({"D:\\a\\1": 10, "D:\\a\\b\\2": 20}, ages={"D:\\a\\1": 1})
        self.assertGreater(measure(disk, disk.look("D:\\a"), NOW - 7 * DAY).changed, NOW - 7 * DAY)
        self.assertEqual(measure(disk, disk.look("D:\\a\\b"), NOW - 7 * DAY).size, 20)
