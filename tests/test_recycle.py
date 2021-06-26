"""The Recycle Bin. The real one is only used when DUSTPAN_TEST_RECYCLE is set."""
import os
import sys
import tempfile
import unittest.mock

if sys.platform == "win32":
    from dustpan import recycle


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class ListenerTest(unittest.TestCase):
    def test_nothing_goes_without_the_recycle_flag(self):
        listener = recycle.Listener()
        self.assertEqual(listener._before(None, 0, None), recycle.E_ABORT)
        self.assertFalse(listener.allowed)
        self.assertEqual(listener._before(None, recycle.WILL_RECYCLE, None), 0)

    def test_a_path_that_is_not_there(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(recycle.NotRecycled):
                recycle.recycle(os.path.join(os.path.realpath(folder), "nothing"))


@unittest.skipUnless(sys.platform == "win32" and os.environ.get("DUSTPAN_TEST_RECYCLE"), "uses the real Recycle Bin")
class RealBinTest(unittest.TestCase):

    def test_in_use(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(os.path.realpath(folder), "dustpan-test")
            os.makedirs(path)
            with open(os.path.join(path, "file"), "w"):
                with self.assertRaises(recycle.NotRecycled):
                    recycle.recycle(path)
            self.assertEqual(os.listdir(path), ["file"])
