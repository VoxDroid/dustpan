import unittest

from dustpan import paths


class PathTest(unittest.TestCase):
    def test_tidy(self):
        self.assertEqual(paths.tidy("d:/work/./a/../b/"), "D:\\work\\b")

    def test_key_ignores_case(self):
        self.assertEqual(paths.key("D:\\Work"), paths.key("d:/work"))

    def test_within(self):
        self.assertTrue(paths.within("D:\\a\\b", "d:\\A"))
        self.assertTrue(paths.within("D:\\a", "D:\\a"))
        self.assertTrue(paths.within("D:\\a", "D:\\"))
        self.assertFalse(paths.within("D:\\ab", "D:\\a"))
        self.assertFalse(paths.within("D:\\", "D:\\a"))

    def test_above(self):
        self.assertEqual(list(paths.above("D:\\a\\b\\c")), ["D:\\a\\b", "D:\\a", "D:\\"])

    def test_lettered(self):
        self.assertTrue(paths.lettered("C:\\x"))
        for path in ("C:x", "\\\\server\\share\\x", "\\\\?\\C:\\x", "x", "", "1:\\x"):
            self.assertFalse(paths.lettered(path), path)

    def test_depth(self):
        self.assertEqual([paths.depth(p) for p in ("C:\\", "C:\\a", "C:\\a\\b")], [0, 1, 2])

    def test_wide_and_narrow(self):
        self.assertEqual(paths.wide("C:\\a"), "\\\\?\\C:\\a")
        self.assertEqual(paths.narrow(paths.wide("C:\\a")), "C:\\a")

    def test_odd(self):
        for path in ("C:\\a.\\b", "C:\\a \\b", "C:\\a\\b:c", "C:\\nul\\b", "C:\\a\\com1.txt", "C:\\a\tb"):
            self.assertTrue(paths.odd(path), path)
        self.assertFalse(paths.odd("C:\\a.b\\.cache\\common"))
