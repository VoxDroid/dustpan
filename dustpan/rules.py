"""What may be cleaned, and the evidence each kind needs.

A name alone is never enough: every rule also asks for evidence in or next to
the folder. Each rule names the page or the source it rests on.
"""
from fnmatch import fnmatchcase
import re
from dataclasses import dataclass
from typing import Callable

from . import paths

SAFE = "safe"       # made again by the tool that made it
CHECK = "check"     # probably not needed, but have a look first


@dataclass(frozen=True)
class Need:
    text: str
    met: Callable


@dataclass(frozen=True)
class Rule:
    key: str
    title: str
    names: tuple        # folder names it can apply to; empty means any
    needs: tuple
    rebuild: str
    source: str
    level: str = SAFE
    home: Callable = None   # Places -> the one folder this rule is about
    each: bool = False      # applies to the things directly in `home`, not to `home`
    days: int = 0           # untouched for at least this long

    def fits(self, name):
        return not self.names or name.lower() in self.names

    def missing(self, look):
        """The first piece of evidence that is not there, or ''."""
        return next((f"missing: {need.text}" for need in self.needs if not need.met(look)), "")


class Look:
    """What there is to see around one path. Reads only what is asked for."""

    def __init__(self, disk, path, inside=None, beside=None):
        self.disk, self.path = disk, path
        self._inside, self._beside = inside, beside

    @property
    def inside(self):
        if self._inside is None:
            self._inside = self.disk.listing(self.path)
        return self._inside

    @property
    def beside(self):
        if self._beside is None:
            self._beside = self.disk.listing(paths.parent(self.path))
        return self._beside


def files(entries):
    return {e.name.lower() for e in entries if not e.folder and not e.link}


def folders(entries):
    return {e.name.lower() for e in entries if e.folder and not e.link}


def beside(*names):
    """One of these files next to the folder."""
    wanted = {n.lower() for n in names}
    return Need(" or ".join(names) + " beside it", lambda look: bool(wanted & files(look.beside)))


def inside(*names):
    """One of these files in the folder."""
    wanted = {n.lower() for n in names}
    return Need(" or ".join(names) + " in it", lambda look: bool(wanted & files(look.inside)))


def beside_like(*patterns):
    """A file next to the folder that matches one of the patterns."""
    def met(look):
        return any(fnmatchcase(name, p.lower()) for name in files(look.beside) for p in patterns)
    return Need(" or ".join(patterns) + " beside it", met)


def not_packaged():
    """Programs made with Electron carry their own node_modules in resources\\app."""
    return Need("a project around it, not a packaged program",
                lambda look: not paths.key(paths.parent(look.path)).endswith("\\resources\\app"))


def only(*patterns):
    """Nothing in the folder but files that match, and at least one of them."""
    def met(look):
        return bool(look.inside) and all(
            not e.folder and not e.link and any(fnmatchcase(e.name.lower(), p) for p in patterns) for e in look.inside)
    return Need("nothing in it but " + " and ".join(patterns), met)

SIGNATURE = b"Signature: 8a477f597d28d172789f06886806bc55"


def signed(by=""):
    """A CACHEDIR.TAG with the signature from https://bford.info/cachedir/."""
    def met(look):
        if "cachedir.tag" not in files(look.inside):
            return False
        text = look.disk.read(paths.join(look.path, "CACHEDIR.TAG"), 400)
        return text.startswith(SIGNATURE) and by.encode() in text
    return Need("a valid CACHEDIR.TAG" + (f" from {by}" if by else "") + " in it", met)


def beside_folder(name):
    return Need(f"a folder {name} beside it", lambda look: name.lower() in folders(look.beside))


def inside_folder(*names):
    wanted = {n.lower() for n in names}
    return Need("a folder " + " or ".join(names) + " in it", lambda look: bool(wanted & folders(look.inside)))


def starts(magic, what):
    """The file really is what its name says."""
    return Need(what, lambda look: look.disk.read(look.path, len(magic)) == magic)


def named(*patterns):
    """The name matches one of the patterns."""
    return Need("a name like " + " or ".join(patterns),
                lambda look: any(fnmatchcase(paths.name(look.path).lower(), p) for p in patterns))


def plain_file():
    def met(look):
        found = look.disk.look(look.path)
        return bool(found) and not found.folder and not found.link
    return Need("a plain file", met)


def known_folders(names, pattern="", mark=""):
    """No folder in it that somebody could have put there: only these names, or folders
    with a mark that are not sources themselves."""
    def met(look):
        for name in folders(look.inside):
            if name in names or pattern and re.fullmatch(pattern, name):
                continue
            there = files(look.disk.listing(paths.join(look.path, name))) if mark else ()
            if mark not in there or "cmakelists.txt" in there:
                return False
        return True
    return Need("no unknown folders in it", met)


def known_files(*patterns):
    """No file directly in it that somebody could have put there."""
    return Need("no unknown files in it",
                lambda look: all(any(fnmatchcase(name, p) for p in (*patterns, ".dustpan-keep*")) for name in files(look.inside)))


def nothing_older(name):
    """Nothing in it was there before the tool made its own folder."""
    def met(look):
        first = min((e.born for e in look.inside if e.name.lower() == name), default=0)
        return all(e.born >= first - 60 for e in look.inside)
    return Need("nothing in it from before the build", met)


def cmake_home():
    """CMakeCache.txt says the sources are in another folder that still exists."""
    def met(look):
        cache = paths.join(look.path, "CMakeCache.txt")
        text = look.disk.read(cache, 1 << 20).decode("utf-8", "replace")
        for line in text.splitlines():
            if line.startswith("CMAKE_HOME_DIRECTORY:INTERNAL="):
                home = paths.tidy(line.split("=", 1)[1])
                found = look.disk.look(paths.join(home, "CMakeLists.txt")) if paths.lettered(home) else None
                if not found or found.folder or "cmakelists.txt" in files(look.inside):
                    return False
                # The same folder can have two spellings, so ask the disk which folder it is.
                here = look.disk.identity(look.path)
                return all(look.disk.identity(folder) != here for folder in [home, *paths.above(home)])
        return False
    return Need("a CMakeCache.txt whose sources are elsewhere", met)


def registries():
    """Only folders that cargo names after a registry, like github.com-1ecc6299db9ec823."""
    def met(look):
        return bool(look.inside) and all(
            e.folder and not e.link and re.fullmatch(r"[\w.-]+-[0-9a-f]{16}", e.name) for e in look.inside)
    return Need("nothing in it but folders of registries", met)


RULES = [
    Rule("rust-target", "Rust build folder", ("target",),
         (beside("Cargo.toml"), inside(".rustc_info.json")),
         "cargo build",
         "https://doc.rust-lang.org/cargo/commands/cargo-clean.html"),
    Rule("node-modules", "Installed npm packages", ("node_modules",),
         (beside("package.json"), beside("package-lock.json", "npm-shrinkwrap.json", "yarn.lock", "pnpm-lock.yaml"),
          inside(".package-lock.json", ".yarn-integrity", ".modules.yaml"), not_packaged()),
         "npm ci, yarn install or pnpm install",
         "https://docs.npmjs.com/cli/v7/configuring-npm/package-lock-json"),
    Rule("python-bytecode", "Compiled Python files", ("__pycache__",),
         (only("*.pyc"),),
         "nothing, Python writes them again",
         "https://docs.python.org/3/tutorial/modules.html"),
    Rule("pytest-cache", "pytest cache", (".pytest_cache",),
         (signed("pytest"),),
         "nothing, the next test run writes it again",
         "https://docs.pytest.org/en/stable/cache.html"),
    Rule("mypy-cache", "mypy cache", (".mypy_cache",),
         (signed("mypy"),),
         "nothing, the next check is slower once",
         "https://github.com/python/mypy/blob/master/mypy/build.py"),
    Rule("dotnet-obj", ".NET intermediate files", ("obj",),
         (beside_like("*.csproj", "*.fsproj", "*.vbproj"), inside("project.assets.json")),
         "dotnet build",
         "https://docs.microsoft.com/en-us/nuget/consume-packages/package-restore"),
    Rule("maven-target", "Maven build folder", ("target",),
         (beside("pom.xml"), inside_folder("maven-status", "maven-archiver")),
         "mvn package",
         "https://maven.apache.org/plugins/maven-clean-plugin/"),
    Rule("gradle-project-cache", "Gradle project cache", (".gradle",),
         (beside("build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"),
          inside_folder("buildOutputCleanup")),
         "nothing, the next build writes it again",
         "https://docs.gradle.org/current/userguide/directory_layout.html"),
    Rule("next-build", "Next.js build folder", (".next",),
         (beside("package.json"), inside("build-manifest.json", "BUILD_ID")),
         "next build",
         "https://nextjs.org/docs/api-reference/next.config.js/setting-a-custom-build-directory"),
    Rule("dart-tool", "Dart tool folder", (".dart_tool",),
         (beside("pubspec.yaml"), inside("package_config.json")),
         "dart pub get",
         "https://dart.dev/tools/pub/package-layout"),
    Rule("svelte-kit", "SvelteKit generated files", (".svelte-kit",),
         (beside("package.json"), beside("svelte.config.js", "svelte.config.ts"), inside("tsconfig.json", "jsconfig.json")),
         "svelte-kit sync, or the next build",
         "https://kit.svelte.dev/docs"),
    Rule("tox-environments", "tox environments", (".tox",),
         (signed("tox"),),
         "tox",
         "https://github.com/tox-dev/tox/blob/main/src/tox/util/path.py"),
    Rule("python-venv", "Python virtual environment", (".venv", "venv", "env"),
         (inside("pyvenv.cfg"), beside("requirements.txt", "pyproject.toml", "setup.py", "Pipfile"),
          known_folders({"lib", "lib64", "scripts", "include", "share", "etc", "bin"}),
          known_files("pyvenv.cfg", ".gitignore", "pip-selfcheck.json")),
         "python -m venv, then install the requirements",
         "https://docs.python.org/3/library/venv.html", CHECK),
    Rule("unity-library", "Unity import cache", ("library",),
         (beside_folder("Assets"), beside_folder("ProjectSettings"), inside("ArtifactDB")),
         "open the project in Unity; importing everything again can take hours",
         "https://docs.unity3d.com/Manual/ExternalVersionControlSystemSupport.html", CHECK),
    Rule("unreal-intermediate", "Unreal intermediate files", ("intermediate",),
         (beside_like("*.uproject"),),
         "open or build the project",
         "https://docs.unrealengine.com/4.26/en-US/Basics/DirectoryStructure/", CHECK),
    Rule("cargo-elsewhere", "Rust build folder with another name", (),
         (inside(".rustc_info.json"), signed("cargo"),
          known_folders({"debug", "release", "doc", "tmp", "package"}, r"(x86_64|i[56]86|aarch64|armv?\w*|thumb\w*|wasm32|riscv\w*)-[\w-]+", ".cargo-lock"),
          known_files(".rustc_info.json", "cachedir.tag", ".cargo-lock")),
         "cargo build",
         "https://doc.rust-lang.org/cargo/commands/cargo-clean.html", CHECK),
    Rule("cmake-build", "CMake build folder", (),
         (inside("CMakeCache.txt"), inside_folder("CMakeFiles"), cmake_home(),
          known_folders({"cmakefiles", "_deps", "testing", "debug", "release", "relwithdebinfo", "minsizerel", "x64", "win32", ".cmake"},
                        r".*\.dir", "cmake_install.cmake"),
          nothing_older("cmakefiles")),
         "cmake -S <sources> -B <this folder>",
         "https://cmake.org/cmake/help/latest/manual/cmake.1.html", CHECK),
    Rule("old-temp", "Left in the temp folder", (), (),
         "nothing, unless a program still wanted it",
         "https://docs.microsoft.com/en-us/windows-server/administration/windows-commands/cleanmgr", CHECK,
         home=lambda places: places.temp, each=True, days=7),
    Rule("crash-dumps", "Memory dump of a crashed program", (),
         (named("*.dmp"), plain_file(), starts(b"MDMP", "a real minidump")),
         "nothing; only useful for finding out why it crashed",
         "https://docs.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps", CHECK,
         home=lambda places: paths.join(places.local, "CrashDumps"), each=True, days=7),
    Rule("old-msi", "Old installer (msi)", (),
         (named("*.msi"), plain_file(), starts(bytes.fromhex("D0CF11E0A1B11AE1"), "a real msi file")),
         "download it again",
         "https://docs.microsoft.com/en-us/windows/win32/msi/windows-installer-portal", CHECK,
         home=lambda places: places.downloads, each=True, days=90),
    Rule("old-setup", "Old installer (exe)", (),
         (named("*setup*.exe", "*installer*.exe"), plain_file(), starts(b"MZ", "a real program")),
         "download it again",
         "https://docs.microsoft.com/en-us/windows/win32/debug/pe-format", CHECK,
         home=lambda places: places.downloads, each=True, days=90),
    Rule("npm-cache", "npm download cache", (),
         (inside_folder("content-v2"), inside_folder("index-v5")),
         "nothing, npm downloads again what it needs",
         "https://docs.npmjs.com/cli/v7/commands/npm-cache",
         home=lambda places: paths.join(places.local, "npm-cache", "_cacache")),
    Rule("cargo-registry-cache", "Downloaded crates", (),
         (beside_folder("index"), registries()),
         "nothing, cargo downloads again what it needs",
         "https://doc.rust-lang.org/cargo/guide/cargo-home.html",
         home=lambda places: paths.join(places.profile, ".cargo", "registry", "cache")),
    Rule("cargo-registry-src", "Unpacked crates", (),
         (beside_folder("index"), registries()),
         "nothing, cargo unpacks them again",
         "https://doc.rust-lang.org/cargo/guide/cargo-home.html",
         home=lambda places: paths.join(places.profile, ".cargo", "registry", "src")),
]


def by_key(key):
    return next(rule for rule in RULES if rule.key == key)
