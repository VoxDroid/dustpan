import unittest

from dustpan.examine import Examiner, Find
from dustpan.guard import Guard
from dustpan.scan import scan, scan_homes
from tests.fake import NOW, FakeDisk, places


def rust(top):
    return {top + "\\Cargo.toml": 1, top + "\\target\\.rustc_info.json": 10}


class ScanTest(unittest.TestCase):
    def found(self, files, root="D:\\w", **more):
        out = scan(Examiner(FakeDisk(files, **more), Guard(places()), NOW), root)
        return [f.path for f in out if isinstance(f, Find)]

    def test_finds_below_the_root(self):
        self.assertEqual(self.found({**rust("D:\\w\\a"), **rust("D:\\w\\b\\c"), **rust("D:\\x")}),
                         ["D:\\w\\a\\target", "D:\\w\\b\\c\\target"])

    def test_the_root_itself(self):
        self.assertEqual(self.found(rust("D:\\w\\a"), "D:\\w\\a\\target"), ["D:\\w\\a\\target"])

    def test_nothing_inside_a_find_or_a_sealed_folder(self):
        files = {**rust("D:\\w\\a"), **rust("D:\\w\\a\\target\\package\\a"), **rust("D:\\w\\node_modules\\x")}
        self.assertEqual(self.found(files), ["D:\\w\\a\\target"])

    def test_does_not_go_through_links_or_locks(self):
        files = {**rust("D:\\w\\a"), **rust("D:\\w\\b")}
        self.assertEqual(self.found(files, links=["D:\\w\\door"], locked=["D:\\w\\b"]), ["D:\\w\\a\\target"])

    def test_closed_places(self):
        self.assertEqual(self.found(rust("C:\\Windows\\a\\b"), "C:\\"), [])
        self.assertEqual(self.found(rust("C:\\Users\\sam\\.cargo\\a"), "C:\\Users\\sam"), [])

    def test_new_things_in_temp_are_not_opened(self):
        temp = places().temp
        disk = FakeDisk({temp + "\\old\\x": 5, temp + "\\new\\x": 5, temp + "\\inside\\x": 5},
                        ages={temp + "\\new": 1, temp + "\\inside\\x": 1})
        opened, listing = [], disk.listing
        disk.listing = lambda folder: opened.append(folder) or listing(folder)
        found = scan_homes(Examiner(disk, Guard(places()), NOW))
        self.assertEqual([f.path for f in found if isinstance(f, Find)], [temp + "\\old"])
        self.assertNotIn(temp + "\\new", opened)

    def test_evidence_that_cannot_be_read(self):
        disk = FakeDisk({**rust("D:\\w\\a"), "D:\\w\\b\\.rustc_info.json": 1, "D:\\w\\b\\CACHEDIR.TAG": 1})
        def closed(path, limit):
            raise PermissionError(13, "Access is denied")
        disk.read = closed
        out = scan(Examiner(disk, Guard(places()), NOW), "D:\\w")
        self.assertEqual([f.path for f in out if isinstance(f, Find)], ["D:\\w\\a\\target"])
