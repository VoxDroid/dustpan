import os
import sys
import unittest

from dustpan import places
from dustpan.guard import Guard


@unittest.skipUnless(sys.platform == "win32", "needs Windows")
class PlacesTest(unittest.TestCase):
    def test_this_computer(self):
        here = places.from_system()
        self.assertTrue(os.path.isdir(here.profile))
        self.assertTrue(os.path.isdir(here.local))
        self.assertIn(here.keep["windows"], here.system)

    def test_everything_important_here_is_refused(self):
        here = places.from_system()
        guard = Guard(here)
        for path in [*here.keep.values(), *here.system, *here.data, here.profile]:
            self.assertNotEqual(guard.refuse(path), "", path)
