import json
import tempfile
import unittest

from dustpan.examine import Find
from dustpan.log import Log
from dustpan.measure import Measure
from dustpan.rules import RULES


class LogTest(unittest.TestCase):
    def test_a_line_for_each(self):
        with tempfile.TemporaryDirectory() as folder:
            log = Log(folder)
            log.add("recycled", Find(RULES[0], "D:\\\u00fc\\target", Measure(size=5)))
            log.add("failed", Find(RULES[0], "D:\\b\\target", Measure(size=5)), "in use")
            with open(log.path, encoding="utf-8") as file:
                lines = [json.loads(line) for line in file]
            self.assertEqual([(l["how"], l["path"]) for l in lines], [("recycled", "D:\\\u00fc\\target"), ("failed", "D:\\b\\target")])
