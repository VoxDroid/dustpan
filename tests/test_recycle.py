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
        listener = recycle.Listener("D:\\a\\b")
        with unittest.mock.patch.object(recycle, "_path_of", lambda item: "D:\\a\\b"):
            self.assertEqual(listener._before(None, 0, None), recycle.E_ABORT)
            self.assertFalse(listener.allowed)
            self.assertEqual(listener._before(None, recycle.WILL_RECYCLE, None), 0)

    def test_nothing_else_goes(self):
        listener = recycle.Listener("D:\\a\\b")
        for other in ("D:\\a", "D:\\a\\bc", ""):
            with unittest.mock.patch.object(recycle, "_path_of", lambda item: other):
                self.assertEqual(listener._before(None, recycle.WILL_RECYCLE, None), recycle.E_ABORT)

    def test_an_error_is_a_no(self):
        def broken(item):
            raise RuntimeError
        listener = recycle.Listener("D:\\a\\b")
        with unittest.mock.patch.object(recycle, "_path_of", broken):
            self.assertEqual(listener._before(None, recycle.WILL_RECYCLE, None), recycle.E_ABORT)

    def test_a_path_that_is_not_there(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(recycle.NotRecycled):
                recycle.recycle(os.path.join(os.path.realpath(folder), "nothing"))


@unittest.skipUnless(sys.platform == "win32" and os.environ.get("DUSTPAN_TEST_RECYCLE"), "uses the real Recycle Bin")
class RealBinTest(unittest.TestCase):
    def test_there_and_away_again(self):
        import _winapi
        with tempfile.TemporaryDirectory() as folder:
            top = os.path.realpath(folder)
            os.makedirs(os.path.join(top, "dustpan-test", "sub"))
            os.makedirs(os.path.join(top, "stays"))
            open(os.path.join(top, "stays", "file"), "w").close()
            _winapi.CreateJunction(os.path.join(top, "stays"), os.path.join(top, "dustpan-test", "door"))
            there = recycle.recycle(os.path.join(top, "dustpan-test"))
            self.assertEqual(os.listdir(top), ["stays"])
            self.assertIn("$recycle.bin", there.lower())
            self.assertTrue(os.path.isdir(os.path.join(there, "sub")))
            # Take only this one thing out of the bin again.
            os.rmdir(os.path.join(there, "door"))
            os.rmdir(os.path.join(there, "sub"))
            os.rmdir(there)
            folder_name, name = os.path.split(there)
            os.unlink(os.path.join(folder_name, name.replace("$R", "$I", 1)))
            self.assertEqual(os.listdir(os.path.join(top, "stays")), ["file"])

    def test_in_use(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(os.path.realpath(folder), "dustpan-test")
            os.makedirs(path)
            with open(os.path.join(path, "file"), "w"):
                with self.assertRaises(recycle.NotRecycled):
                    recycle.recycle(path)
            self.assertEqual(os.listdir(path), ["file"])

    def test_a_page_and_its_files_are_two_things(self):
        with tempfile.TemporaryDirectory() as folder:
            top = os.path.realpath(folder)
            os.makedirs(os.path.join(top, "page_files"))
            open(os.path.join(top, "page_files", "x"), "w").close()
            open(os.path.join(top, "page.htm"), "w").close()
            there = recycle.recycle(os.path.join(top, "page.htm"))
            self.assertEqual(os.listdir(top), ["page_files"])
            os.unlink(there)
            folder_name, name = os.path.split(there)
            os.unlink(os.path.join(folder_name, name.replace("$R", "$I", 1)))


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class InterruptTest(unittest.TestCase):
    def test_ctrl_c_is_a_no_and_is_not_lost(self):
        import signal
        def working(path, listener):
            signal.raise_signal(signal.SIGINT)
            with unittest.mock.patch.object(recycle, "_path_of", lambda item: path):
                self.answer = listener._before(None, recycle.WILL_RECYCLE, None)
        before = signal.getsignal(signal.SIGINT)
        with unittest.mock.patch.object(recycle, "_recycle", working), self.assertRaises(KeyboardInterrupt):
            recycle.recycle("D:\\a\\b")
        self.assertEqual(self.answer, recycle.E_ABORT)
        self.assertIs(signal.getsignal(signal.SIGINT), before)
