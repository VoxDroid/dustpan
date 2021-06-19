import unittest

from dustpan.clean import Cleaner
from dustpan.examine import Examiner
from dustpan.guard import Guard
from dustpan.rules import by_key
from tests.fake import NOW, FakeDisk, places

RUST = {"D:\\w\\a\\Cargo.toml": 1, "D:\\w\\a\\target\\.rustc_info.json": 10}


class FakeLog(list):
    def add(self, how, find):
        self.append(how)


class CleanTest(unittest.TestCase):
    def setUp(self):
        self.gone, self.log = [], FakeLog()

    def cleaner(self, disk):
        examiner = Examiner(disk, Guard(places()), NOW)
        return examiner, Cleaner(examiner, self.log, self.gone.append)

    def test_recycles_what_was_found(self):
        examiner, cleaner = self.cleaner(FakeDisk(RUST))
        self.assertTrue(cleaner.clean(examiner.examine(by_key("rust-target"), "D:\\w\\a\\target")).done)
        self.assertEqual(len(self.gone), 1)
        self.assertEqual(self.log, ["recycling", "recycled"])

    def test_an_error_is_told_not_raised(self):
        examiner, cleaner = self.cleaner(FakeDisk(RUST))
        def broken(path):
            raise OSError("in use")
        cleaner._recycle = broken
        result = cleaner.clean(examiner.examine(by_key("rust-target"), "D:\\w\\a\\target"))
        self.assertEqual((result.done, result.text), (False, "in use"))
