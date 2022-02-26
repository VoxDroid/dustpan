import unittest

from dustpan import report
from dustpan.examine import Find
from dustpan.measure import Measure
from dustpan.rules import RULES, by_key
from tests.fake import DAY, NOW

def find(path, size=2048, key="rust-target", days=3):
    return Find(by_key(key), path, Measure(size=size, changed=NOW - days * DAY))


class ReportTest(unittest.TestCase):
    def test_table(self):
        shown = report.rows([find("D:\\w\\a\\target"), find("D:\\w\\b\\venv", 9000, "python-venv", 400)])
        self.assertEqual(report.table(shown, NOW, "D:\\w"), [
            "Safe to clean, the tool that made it makes it again:",
            "1  2.0 KB  Rust build   3 days ago  a\\target",
            "",
            "Have a look first, only you know if you need it:",
            "2  8.8 KB  Python venv  1 year ago  b\\venv"])
        self.assertEqual(report.total(shown), "10.8 KB")

    def test_small_things_of_one_kind_are_one_row(self):
        finds = [find("D:\\w\\a\\__pycache__", 10, "python-bytecode"), find("D:\\w\\b\\c\\__pycache__", 30, "python-bytecode"),
                 find("D:\\w\\a\\target"), find("D:\\w\\b\\target")]
        shown = report.rows(finds, 100)
        self.assertEqual([(len(row.finds), row.size) for row in shown], [(1, 2048), (1, 2048), (2, 40)])
        self.assertEqual(shown[2].where("D:\\"), "2 in w")
        self.assertEqual(shown[2].where("D:\\w"), "2 places")
        self.assertEqual(len(report.rows(finds, 100, each=True)), 4)

    def test_a_big_one_is_never_hidden_among_small_ones(self):
        temp = "C:\\Users\\sam\\AppData\\Local\\Temp\\"
        finds = [find(temp + str(n), 10, "old-temp") for n in range(5)] + [find(temp + "my thesis", 5000, "old-temp")]
        shown = report.rows(finds, 100)
        self.assertEqual([row.where() for row in shown], [temp + "my thesis", "5 in " + temp[:-1]])
        text = "\n".join(report.chosen(shown, ""))
        self.assertIn(temp + "2", text)
        self.assertIn("and 2 more; --each", text)

    def test_paths_outside_the_folder_stay_whole(self):
        self.assertEqual(report.short("D:\\w\\a", "D:\\w"), "a")
        self.assertEqual(report.short("D:\\work\\a", "D:\\w"), "D:\\work\\a")
        self.assertEqual(report.short("D:\\a", "D:\\"), "a")

    def test_names_that_try_to_look_different(self):
        self.assertEqual(report.visible("a\u202eexe.txt\x1b"), "a\\u202eexe.txt\\u001b")

    def test_rules(self):
        text = "\n".join(report.rules(RULES))
        for rule in RULES:
            self.assertIn(rule.source, text)
