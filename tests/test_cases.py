"""Many small cases from tests/cases: one on each line, `what there is => what must come out`."""
import unittest
from pathlib import Path

from dustpan import ages, paths, sizes
from dustpan.guard import Guard
from dustpan.table import shorten
from tests.fake import places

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

    def test_paths(self):
        def answer(text):
            word, rest = text.split(" ", 1)
            if word == "within":
                return "yes" if paths.within(*rest.split(" | ")) else "no"
            if word == "shorten":
                return shorten(rest.split(" ", 1)[1], int(rest.split(" ", 1)[0]))
            return paths.tidy(rest) if word == "tidy" else "odd" if paths.odd(rest) else "fine"
        self.check("paths", answer)

    def test_guard(self):
        self.check("guard", lambda path: "stays" if Guard(places()).refuse(path) else "goes")
