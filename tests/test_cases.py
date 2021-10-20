"""Many small cases from tests/cases: one on each line, `what there is => what must come out`."""
import unittest
from pathlib import Path

from dustpan import ages, sizes

HERE = Path(__file__).parent / "cases"


def or_refused(function, text):
    try:
        return function(text)
    except ValueError:
        return "refused"


class Cases(unittest.TestCase):
    def check(self, name, answer):
        for number, line in enumerate((HERE / f"{name}.txt").read_text("utf-8").splitlines(), 1):
            given, wanted = line.split(" => ")
            with self.subTest(f"tests/cases/{name}.txt:{number}", given=given):
                self.assertEqual(str(answer(given)), wanted)

    def test_sizes(self):
        self.check("sizes", lambda text: sizes.show(int(text[5:])) if text.startswith("show") else or_refused(sizes.read, text[5:]))

    def test_ages(self):
        self.check("ages", lambda text: ages.show(int(text[5:])) if text.startswith("show") else or_refused(ages.read, text[5:]))
