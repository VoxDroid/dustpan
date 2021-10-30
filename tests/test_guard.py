import unittest

from dustpan.guard import Guard
from tests.fake import FakeDisk
from tests.fake import places

HOME = "C:\\Users\\sam"


class GuardTest(unittest.TestCase):
    def setUp(self):
        self.guard = Guard(places())

    def refused(self, *paths):
        for path in paths:
            self.assertNotEqual(self.guard.refuse(path), "", path)

    def test_normal_folders_may_go(self):
        for path in ("D:\\work\\app\\target", HOME + "\\Documents\\app\\obj", HOME + "\\code\\x\\node_modules"):
            self.assertEqual(self.guard.refuse(path), "")

    def test_only_full_tidy_paths(self):
        self.refused("target", "D:target", "\\\\server\\share\\x\\target", "\\\\?\\D:\\a\\b", "D:/a/b", "D:\\a\\..\\b\\c", "d:\\a\\b", "")

    def test_the_top_of_a_drive(self):
        self.refused("C:\\", "D:\\", "D:\\target")

    def test_important_folders_and_what_holds_them(self):
        self.refused(HOME, "C:\\Users", HOME + "\\Documents", HOME.upper(), HOME + "\\Downloads", "D:\\Pictures")
        self.refused(HOME + "\\Documents\\here")

    def test_windows_and_programs(self):
        self.refused("C:\\Windows\\Temp\\x", "C:\\Program Files\\app\\node_modules", "C:\\ProgramData\\x\\y",
                     "D:\\$Recycle.Bin\\x\\y", "D:\\System Volume Information\\x\\y", "D:\\WindowsApps\\x\\y", "C:\\WINDOWS\\x\\y")

    def test_synced_and_other_people(self):
        self.refused(HOME + "\\OneDrive\\app\\target", "C:\\Users\\kim\\app\\target", "C:\\Users\\Public\\app\\target")

    def test_what_programs_keep(self):
        self.refused(HOME + "\\AppData\\Local\\app\\node_modules", HOME + "\\.vscode\\extensions\\x\\node_modules")
        self.assertEqual(self.guard.refuse(HOME + "\\code\\.hidden\\target"), "")

    def test_a_home_opens_only_that_one_place(self):
        temp = HOME + "\\AppData\\Local\\Temp"
        self.assertEqual(self.guard.refuse(temp + "\\x", temp, True), "")
        self.assertNotEqual(self.guard.refuse(temp + "\\x\\y", temp, True), "")
        self.assertNotEqual(self.guard.refuse(temp, temp, True), "")
        cache = HOME + "\\AppData\\Local\\npm-cache\\_cacache"
        self.assertEqual(self.guard.refuse(cache, cache), "")
        self.assertNotEqual(self.guard.refuse(cache + "\\tmp", cache), "")

    def test_a_home_never_opens_windows(self):
        self.assertNotEqual(self.guard.refuse("C:\\Windows\\Temp\\x", "C:\\Windows\\Temp", True), "")
        self.assertNotEqual(self.guard.refuse(HOME + "\\AppData\\Local", HOME + "\\AppData\\Local"), "")

    def test_links_on_the_way(self):
        disk = FakeDisk({"D:\\a\\b\\c": 1}, links=["D:\\a\\door"])
        self.assertEqual(self.guard.linked(disk, "D:\\a\\b"), "")
        self.assertEqual(self.guard.linked(disk, "D:\\a\\door"), "a link")
        self.assertEqual(self.guard.linked(disk, "D:\\a\\nothing"), "gone")
        disk.entries["d:\\a"] = disk.entries["d:\\a\\door"]
        self.assertEqual(self.guard.linked(disk, "D:\\a\\b"), "reached through a link")

    def test_sticks_and_shares(self):
        disk = FakeDisk({"X:\\a\\b\\c": 1})
        self.assertEqual(self.guard.linked(disk, "X:\\a\\b"), "not on a built-in drive")

    def test_leave_list(self):
        guard = Guard(places(), ["D:\\work\\old"])
        for path in ("D:\\work\\old", "D:\\work\\old\\a\\target", "D:\\work"):
            self.assertEqual(guard.refuse("D:\\x" + path[2:]), "")
            self.assertNotEqual(guard.refuse(path), "")
        self.assertEqual(guard.refuse("D:\\work\\older\\target"), "")

    def test_a_second_name(self):
        disk = FakeDisk({"C:\\PROGRA~1\\app\\target\\x": 1})
        self.assertEqual(self.guard.linked(disk, "C:\\PROGRA~1\\app\\target"), "")
        disk.aliases = {"c:\\progra~1\\app\\target": "C:\\Program Files\\app\\target"}
        self.assertNotEqual(self.guard.linked(disk, "C:\\PROGRA~1\\app\\target"), "")
