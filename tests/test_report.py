import unittest

from dustpan import report


class ReportTest(unittest.TestCase):

    def test_names_that_try_to_look_different(self):
        self.assertEqual(report.visible("a\u202eexe.txt\x1b"), "a\\u202eexe.txt\\u001b")
