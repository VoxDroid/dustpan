import unittest

from dustpan import sizes


class SizeTest(unittest.TestCase):
    def test_show(self):
        for size, text in ((0, "0 B"), (1023, "1023 B"), (1024, "1.0 KB"), (1536, "1.5 KB"), (102400, "100 KB"),
                           (1048575, "1.0 MB"), (5 * 1024 ** 3, "5.0 GB")):
            self.assertEqual(sizes.show(size), text)

    def test_read(self):
        for text, size in (("10", 10), ("1 KB", 1024), ("1.5gb", 1610612736), ("2M", 2097152)):
            self.assertEqual(sizes.read(text), size)

    def test_read_refuses(self):
        for text in ("", "KB", "-1", "1,5 GB", "1 XB", "1.5.2"):
            with self.assertRaises(ValueError):
                sizes.read(text)
