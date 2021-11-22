import unittest

from dustpan.rules import RULES, Look, by_key
from tests.fake import FakeDisk

TAG = "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by "


class RuleTest(unittest.TestCase):
    def why(self, key, path, files, **more):
        return by_key(key).missing(Look(FakeDisk(files, **more), path))

    def test_every_rule_can_be_explained(self):
        for rule in RULES:
            self.assertTrue(rule.title and rule.rebuild)
            self.assertTrue(rule.source.startswith("https://"), rule.key)
            self.assertTrue(rule.needs or rule.home, rule.key)
            self.assertTrue(rule.names == tuple(n.lower() for n in rule.names))
        self.assertEqual(len({rule.key for rule in RULES}), len(RULES))

    def test_rust(self):
        files = {"D:\\a\\Cargo.toml": 1, "D:\\a\\target\\.rustc_info.json": 1}
        self.assertEqual(self.why("rust-target", "D:\\a\\target", files), "")
        for gone in files:
            self.assertTrue(self.why("rust-target", "D:\\a\\target", {**{p: s for p, s in files.items() if p != gone}, "D:\\a\\target\\x": 1}))

    def test_node(self):
        files = {"D:\\a\\package.json": 1, "D:\\a\\yarn.lock": 1, "D:\\a\\node_modules\\.yarn-integrity": 1}
        self.assertEqual(self.why("node-modules", "D:\\a\\node_modules", files), "")
        for gone in files:
            self.assertTrue(self.why("node-modules", "D:\\a\\node_modules", {**{p: s for p, s in files.items() if p != gone}, "D:\\a\\node_modules\\x": 1}))
        packed = {p.replace("D:\\a", "D:\\app\\resources\\app"): s for p, s in files.items()}
        self.assertTrue(self.why("node-modules", "D:\\app\\resources\\app\\node_modules", packed))

    def test_pycache_with_something_else_in_it(self):
        path = "D:\\a\\__pycache__"
        self.assertEqual(self.why("python-bytecode", path, {path + "\\m.cpython-39.pyc": 1}), "")
        self.assertTrue(self.why("python-bytecode", path, {path + "\\m.cpython-39.pyc": 1, path + "\\notes.txt": 1}))
        self.assertTrue(self.why("python-bytecode", path, {path + "\\m.pyc\\x": 1}))

    def test_tag_must_be_real_and_from_the_right_tool(self):
        path = "D:\\a\\.pytest_cache"
        self.assertEqual(self.why("pytest-cache", path, {path + "\\CACHEDIR.TAG": TAG + "pytest."}), "")
        for text in (TAG + "cargo.", "pytest", " " + TAG + "pytest."):
            self.assertTrue(self.why("pytest-cache", path, {path + "\\CACHEDIR.TAG": text}))

    def test_a_project_inside_a_venv_stays(self):
        files = {"D:\\a\\setup.py": 1, "D:\\a\\env\\pyvenv.cfg": 1, "D:\\a\\env\\Lib\\x": 1}
        self.assertEqual(self.why("python-venv", "D:\\a\\env", files), "")
        self.assertTrue(self.why("python-venv", "D:\\a\\env", {**files, "D:\\a\\env\\mysite\\manage.py": 1}))
        self.assertTrue(self.why("python-venv", "D:\\a\\env", {**files, "D:\\a\\env\\app.py": 1}))

    def test_cargo_folder_with_another_name(self):
        path = "D:\\a\\build-one"
        files = {path + "\\CACHEDIR.TAG": TAG + "cargo.", path + "\\.rustc_info.json": 1}
        self.assertEqual(self.why("cargo-elsewhere", path, files), "")
        self.assertTrue(self.why("cargo-elsewhere", path, {path + "\\.rustc_info.json": 1}))
        self.assertTrue(self.why("cargo-elsewhere", path, {**files, path + "\\photos\\x": 1}))
        self.assertEqual(self.why("cargo-elsewhere", path, {**files, path + "\\x86_64-pc-windows-msvc\\x": 1, path + "\\fast\\.cargo-lock": 1}), "")

    def test_cmake_in_the_sources_stays(self):
        def why(home, **more):
            files = {"D:\\p\\CMakeLists.txt": 1, "D:\\p\\out\\CMakeFiles\\x": 1, "D:\\p\\CMakeFiles\\x": 1, **more}
            files["D:\\p\\out\\CMakeCache.txt"] = files["D:\\p\\CMakeCache.txt"] = "A:B=C\nCMAKE_HOME_DIRECTORY:INTERNAL=" + home + "\n"
            return files
        self.assertEqual(self.why("cmake-build", "D:\\p\\out", why("D:/p")), "")
        self.assertTrue(self.why("cmake-build", "D:\\p", why("D:/p")))
        self.assertTrue(self.why("cmake-build", "D:\\p\\out", why("D:/gone")))
        self.assertTrue(self.why("cmake-build", "D:\\p\\out", why("")))

    def test_cmake_does_not_take_your_folders_or_sources(self):
        files = {"D:\\p\\CMakeLists.txt": 1, "D:\\p\\out\\CMakeFiles\\x": 1, "D:\\p\\out\\sub\\cmake_install.cmake": 1,
                 "D:\\p\\out\\CMakeCache.txt": "CMAKE_HOME_DIRECTORY:INTERNAL=D:/p\n"}
        self.assertEqual(self.why("cmake-build", "D:\\p\\out", files), "")
        self.assertTrue(self.why("cmake-build", "D:\\p\\out", {**files, "D:\\p\\out\\thesis\\a.docx": 1}))
        self.assertTrue(self.why("cmake-build", "D:\\p\\out", {**files, "D:\\p\\out\\CMakeLists.txt": 1}))
        self.assertTrue(self.why("cmake-build", "D:\\p\\out", {**files, "D:\\p\\out\\sub\\CMakeLists.txt": 1}))
        disk = FakeDisk({**files, "D:\\p\\out\\thesis.docx": 1}, born={"D:\\p\\out\\CMakeFiles": 5000, "D:\\p\\out\\sub": 5000, "D:\\p\\out\\CMakeCache.txt": 5000})
        self.assertIn("before the build", by_key("cmake-build").missing(Look(disk, "D:\\p\\out")))
        # The same sources, reached through a drive made with subst.
        disk = FakeDisk({**files, "W:\\CMakeLists.txt": 1, "D:\\p\\out\\CMakeCache.txt": "CMAKE_HOME_DIRECTORY:INTERNAL=W:/\n"})
        ask = disk.identity
        disk.identity = lambda path: ask("D:\\p\\out" if path == "W:\\" else path)
        self.assertTrue(by_key("cmake-build").missing(Look(disk, "D:\\p\\out")))

    def test_a_dump_must_be_a_dump(self):
        path = "D:\\a\\x.dmp"
        self.assertEqual(self.why("crash-dumps", path, {path: "MDMP..."}), "")
        self.assertTrue(self.why("crash-dumps", path, {path: "text"}))
        self.assertTrue(self.why("crash-dumps", path, {path + "\\x": 1}))

    def test_installers(self):
        for name, start, offered in (("App-Setup-1.2.exe", b"MZ..", True), ("tool.exe", b"MZ..", False), ("app-setup.exe", b"PK..", False),
                                    ("app.msi", bytes.fromhex("D0CF11E0A1B11AE1"), True), ("app.msi", b"MZ......", False)):
            why = self.why("old-installer", "D:\\a\\" + name, {"D:\\a\\" + name: start})
            self.assertEqual(why == "", offered, name)

    def test_crate_cache(self):
        base = "D:\\r\\registry\\"
        files = {base + "index\\x": 1, base + "cache\\github.com-1ecc6299db9ec823\\a.crate": 1}
        self.assertEqual(self.why("cargo-registry-cache", base + "cache", files), "")
        self.assertTrue(self.why("cargo-registry-cache", base + "cache", {**files, base + "cache\\mine\\x": 1}))
