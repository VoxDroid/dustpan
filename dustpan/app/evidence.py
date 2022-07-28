"""Why a thing was recognised: what lies in and around it, with the telling names marked."""
from dataclasses import dataclass
from fnmatch import fnmatchcase

from .. import paths, report, sizes

# rule -> (names beside the folder, names in it), each a pattern and what it tells.
MARKS = {
    "rust-target": ({"cargo.toml": "a Rust project"}, {".rustc_info.json": "cargo wrote this"}),
    "node-modules": ({"package.json": "a JavaScript project", "package-lock.json": "lists every version",
                      "npm-shrinkwrap.json": "lists every version", "yarn.lock": "lists every version",
                      "pnpm-lock.yaml": "lists every version"},
                     {".package-lock.json": "npm wrote this", ".yarn-integrity": "Yarn wrote this",
                      ".modules.yaml": "pnpm wrote this"}),
    "python-bytecode": ({}, {"*.pyc": "written by Python"}),
    "python-tools": ({}, {"cachedir.tag": "marks a cache"}),
    "dotnet-obj": ({"*.csproj": "a C# project", "*.fsproj": "an F# project", "*.vbproj": "a VB project"},
                   {"project.assets.json": "NuGet wrote this"}),
    "maven-target": ({"pom.xml": "a Maven project"}, {"maven-status": "Maven wrote this", "maven-archiver": "Maven wrote this"}),
    "next-build": ({"package.json": "a JavaScript project"}, {"build-manifest.json": "Next.js wrote this", "build_id": "Next.js wrote this"}),
    "python-venv": ({"requirements.txt": "what to install again", "pyproject.toml": "what to install again",
                     "setup.py": "what to install again", "pipfile": "what to install again"},
                    {"pyvenv.cfg": "marks a venv"}),
    "unity-library": ({"assets": "your work, stays", "projectsettings": "a Unity project"}, {"artifactdb": "Unity wrote this"}),
    "unreal-intermediate": ({"*.uproject": "an Unreal project"}, {}),
    "cargo-elsewhere": ({}, {".rustc_info.json": "cargo wrote this", "cachedir.tag": "signed by cargo"}),
    "cmake-build": ({}, {"cmakecache.txt": "sources are elsewhere", "cmakefiles": "CMake wrote this"}),
    "old-temp": ({}, {}),
    "crash-dumps": ({}, {}),
    "old-installer": ({}, {}),
    "npm-cache": ({}, {"content-v2": "npm's cache", "index-v5": "npm's cache"}),
    "cargo-registry-cache": ({"index": "cargo can fetch again"}, {}),
    "cargo-registry-src": ({"index": "cargo can fetch again"}, {}),
}


@dataclass(frozen=True)
class Line:
    depth: int
    name: str           # folders end in a backslash
    note: str = ""
    marked: bool = False


def _pick(disk, folder, marks, others, skip=""):
    """Lines for one folder: the telling names first, then a few of the rest."""
    try:
        entries = disk.listing(folder)
    except OSError:
        return []
    told, rest = [], []
    for entry in sorted(entries, key=lambda e: (not e.folder, e.name.lower())):
        if entry.name.lower() == skip.lower():
            continue
        note = next((text for pattern, text in marks.items() if fnmatchcase(entry.name.lower(), pattern)), "")
        name = report.visible(entry.name) + ("\\" if entry.folder else "")
        if note:
            told.append((name, note))
        elif not entry.name.startswith("."):
            rest.append((name, note))
    shown = told[:3] + rest[:others]
    left = len(told) + len(rest) - len(shown)
    return shown + ([(f"and {left:,} more", "")] if left else [])


def tree(disk, base, item):
    """Lines to draw as a small tree."""
    first = item.finds[0]
    if item.count > 1:
        lines = [Line(0, f"{item.count:,} places, the largest:")]
        for find in item.finds[:5]:
            lines.append(Line(1, report.short(find.path, base), sizes.show(find.measure.size)))
        if item.count > 5:
            lines.append(Line(1, f"and {item.count - 5:,} more"))
        return lines
    parent = paths.parent(first.path)
    beside, inside = MARKS[first.rule.key]
    lines = [Line(0, report.short(parent, base) + "\\")]
    own = paths.name(first.path)
    if not first.rule.home:
        lines += [Line(1, name, note, bool(note)) for name, note in _pick(disk, parent, beside, 2, own)]
    elif beside:
        lines += [Line(1, name, note, bool(note)) for name, note in _pick(disk, parent, beside, 0, own) if note]
    entry = None
    try:
        entry = disk.look(first.path)
    except OSError:
        pass
    folder = bool(entry and entry.folder)
    lines.append(Line(1, report.visible(own) + ("\\" if folder else ""), sizes.show(item.size)))
    if folder:
        lines += [Line(2, name, note, bool(note)) for name, note in _pick(disk, first.path, inside, 3)]
    return lines


def checks(item):
    """What the engine made sure of before it offered this."""
    out = ["Git has no files of it", "No repository and no keep file inside", "No cloud files, nothing unreadable"]
    if item.rule.days:
        out.append(f"Unchanged for at least {item.rule.days} days")
    out.append("Looked at again right before it goes")
    return out
