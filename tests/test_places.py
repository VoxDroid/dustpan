import os
import sys
import unittest
from unittest import mock

from dustpan import places, windows
from dustpan.guard import Guard


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class PlacesTest(unittest.TestCase):
    def test_this_computer(self):
        here = places.from_system()
        self.assertTrue(os.path.isdir(here.profile))
        self.assertTrue(os.path.isdir(here.local))
        self.assertIn(here.keep["windows"], here.system)

    def test_no_answer_is_an_error(self):
        with mock.patch.object(windows, "known_folder", lambda name: ""):
            with self.assertRaises(places.NoPlaces):
                places.from_system()

    def test_everything_important_here_is_refused(self):
        here = places.from_system()
        guard = Guard(here)
        for path in [*here.keep.values(), *here.system, *here.data, here.profile]:
            self.assertNotEqual(guard.refuse(path), "", path)
