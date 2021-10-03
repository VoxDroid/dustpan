import unittest

from dustpan import advice
from tests.fake import FakeDisk, places


class AdviceTest(unittest.TestCase):
    def test_only_what_exists(self):
        disk = FakeDisk({places().local + "\\pip\\Cache\\http\\x": 5})
        self.assertEqual([cache.title for cache, _ in advice.present(disk, places())], ["pip"])
