import unittest

from dustpan import sizes


class SizeTest(unittest.TestCase):
    def test_show(self):
        for size, text in ((0, "0 B"), (1023, "1023 B"), (1024, "1.0 KB"), (1536, "1.5 KB"), (102400, "100 KB"),
                           (1048575, "1.0 MB"), (5 * 1024 ** 3, "5.0 GB")):
            self.assertEqual(sizes.show(size), text)
