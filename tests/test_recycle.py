"""The Recycle Bin. The real one is only used when DUSTPAN_TEST_RECYCLE is set."""
import os
import sys
import tempfile
import unittest.mock

if sys.platform == "win32":
    from dustpan import recycle


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class RecycleTest(unittest.TestCase):

    def test_a_path_that_is_not_there(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(recycle.NotRecycled):
                recycle.recycle(os.path.join(os.path.realpath(folder), "nothing"))
