"""Many small cases from tests/cases: one on each line, `what there is => what must come out`."""
import unittest
from pathlib import Path
from unittest.mock import Mock

from dustpan import ages, gitindex, paths, sizes
from dustpan.clean import Cleaner
from dustpan.examine import Examiner, Find
from dustpan.guard import Guard
from dustpan.pick import pick
from dustpan.scan import scan, scan_homes
from dustpan.table import shorten
from tests.fake import NOW, FakeDisk, index, places

HERE = Path(__file__).parent / "cases"


def or_refused(function, text):
    try:
        return function(text)
    except ValueError:
        return "refused"


class MadeUp:
    """Turns words like `target/a.exe` or `link:door` into a disk.

    In front of a name can stand: link (a junction), cloud (a cloud file), locked
    (a folder that cannot be read), git (a file that git has), tag and cargo-tag (a
    real CACHEDIR.TAG), cmake, cmake-in and cmake-gone (a CMakeCache.txt whose
    sources are next to its folder, in it, or gone), mz, msi, mdmp and head (how
    the file starts), and an age such as 7d. A name
    with a slash at the end is an empty folder.
    """
    TAG = "Signature: 8a477f597d28d172789f06886806bc55\n# made by "
    STARTS = {"mz": b"MZ..", "msi": bytes.fromhex("D0CF11E0A1B11AE1"), "mdmp": b"MDMP", "head": "ref: refs/heads/main", "tag": TAG + "a tool", "cargo-tag": TAG + "cargo"}

    def __init__(self, words, top):
        self.files, self.tracked, self.ages, self.empty, self.others = {}, [], {}, [], {"link": [], "cloud": [], "locked": []}
        for word in words:
            *kinds, name = word.split(":")
            path = top + "\\" + name.replace("/", "\\")
            if name.endswith("/"):
                self.empty.append(path.rstrip("\\"))
                continue
            text = 5
            for kind in kinds:
                if kind in self.others:
                    self.others[kind].append(path)
                elif kind == "git":
                    self.tracked.append(name)
                elif kind.startswith("cmake"):
                    home = {"cmake": paths.parent(paths.parent(path)), "cmake-in": paths.parent(path), "cmake-gone": top + "\\gone"}[kind]
                    text = "CMAKE_HOME_DIRECTORY:INTERNAL=" + home.replace("\\", "/")
                elif kind in self.STARTS:
                    text = self.STARTS[kind]
                else:
                    self.ages[path] = int(kind.rstrip("d"))
            if not {"link", "cloud", "locked"} & set(kinds):
                self.files[path] = text
        if self.tracked:
            self.files[top + "\\.git\\index"] = index(self.tracked)

    def disk(self):
        disk = FakeDisk(self.files, self.others["link"], self.others["cloud"], self.others["locked"], self.ages)
        for path in self.empty:
            disk._add(path, True, "", 0)
        return disk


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

    def test_choices(self):
        def answer(text):
            chosen = or_refused(lambda words: pick(words, int(text.split(" of ")[1])), text.split(" of ")[0])
            return chosen if chosen == "refused" else " ".join(map(str, chosen))
        self.check("choices", answer)

    def test_guard(self):
        self.check("guard", lambda path: "stays" if Guard(places()).refuse(path) else "goes")

    def test_git(self):
        self.check("git", self.has_git)

    @staticmethod
    def has_git(text):
        names, path = text[3:].split(" ? ")
        disk = FakeDisk({"D:\\r\\.git\\index": index(names.split(", "), int(text[1]))})
        return "yes" if gitindex.tracked(disk, "D:\\r\\" + path.replace("/", "\\")) else "no"

    def found(self, scanner, words, top):
        disk = MadeUp(words.split(), top).disk()
        found = scanner(Examiner(disk, Guard(places()), NOW))
        names = [item.path[len(top) + 1:].replace("\\", "/") for item in found if isinstance(item, Find)]
        return " ".join(sorted(names, key=str.lower)) or "nothing"

    def test_rust(self):
        self.projects("rust")

    def projects(self, name):
        self.check(name, lambda words: self.found(lambda examiner: scan(examiner, "D:\\p"), words, "D:\\p"))

    def test_node(self):
        self.projects("node")

    def test_python(self):
        self.projects("python")

    def test_dotnet(self):
        self.projects("dotnet")

    def test_java(self):
        self.projects("java")

    def test_games(self):
        self.projects("games")

    def test_anyname(self):
        self.projects("anyname")

    def test_nested(self):
        self.projects("nested")

    def test_others(self):
        self.projects("others")

    def test_spots(self):
        self.check("spots", lambda words: self.found(scan_homes, words, "C:\\Users\\sam"))

    def test_start(self):
        def answer(words):
            start, words = words.split(" ", 1)
            return self.found(lambda examiner: scan(examiner, "D:\\p\\" + start[1:].replace("/", "\\")), words, "D:\\p")
        self.check("start", answer)

    def test_names(self):
        self.projects("names")

    def test_home(self):
        self.check("home", lambda words: self.found(lambda examiner: scan(examiner, "C:\\Users\\sam"), words, "C:\\Users\\sam"))

    def test_older(self):
        def older(examiner):
            examiner.days = 30
            return scan(examiner, "D:\\p")
        self.check("older", lambda words: self.found(older, words, "D:\\p"))

    def test_repos(self):
        self.projects("repos")

    def test_again(self):
        """Scanned as in the first part, cleaned as in the second."""
        def answer(text):
            before, after, name = text.split(" | ")
            gone = []
            examiner = Examiner(None, Guard(places()), NOW)
            cleaner = Cleaner(examiner, Mock(), gone.append, None)
            for words in (before, after):
                examiner.disk = MadeUp(words.split(), "D:\\p").disk()
                examiner.disk.identity = lambda path: path      # it is still the same folder
                if words is before:
                    finds = [item for item in scan(examiner, "D:\\p") if isinstance(item, Find)]
            cleaner.clean(finds)
            return "goes" if gone == ["D:\\p\\" + name] else "stays"
        self.check("again", answer)
