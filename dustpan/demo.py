"""A computer that only exists in memory, for --demo.

Nothing in here can reach the real disk: it reads from the file that comes with
the package and then works on its own tables. Cleaning it gets its own
recycle, remove and together, so no code that moves real files is involved.
"""
import hashlib
import json
import struct
import time
from importlib import resources

from . import paths
from .ages import DAY
from .disk import Entry
from .places import Places
from .together import NO_TURN

LONG_AGO = 3650         # days; folders count as very old
IN_USE = "code\\harbor-site\\node_modules"      # its dev server is still running


class MemoryDisk:
    """Answers the same questions as `disk.Disk`."""

    def __init__(self, now):
        self.now, self.entries, self.below, self.contents, self.ids = now, {}, {}, {}, {}

    def add(self, path, folder=False, link="", size=0, days=LONG_AGO, data=b""):
        key = paths.key(path)
        if key in self.entries:
            return
        changed = self.now - days * DAY
        entry = Entry(paths.name(path), path, folder, link, size, changed, changed)
        self.entries[key] = entry
        self.ids[key] = len(self.ids) + 1
        if data:
            self.contents[key] = data
        if folder and not link:
            self.below.setdefault(key, {})
        up = paths.parent(path)
        if up != path:
            self.add(up, folder=True)
            self.below[paths.key(up)][key] = entry

    def delete(self, path):
        """Take a file or folder and all below it off the made-up disk."""
        key = paths.key(path)
        for name in list(self.below.get(key, ())):
            self.delete(self.entries[name].path)
        self.below.pop(key, None)
        self.contents.pop(key, None)
        self.entries.pop(key, None)
        self.below.get(paths.key(paths.parent(path)), {}).pop(key, None)

    def listing(self, folder):
        found = self.below.get(paths.key(folder))
        if found is None:
            raise FileNotFoundError(2, "No such folder", folder)
        return list(found.values())

    def look(self, path):
        return self.entries.get(paths.key(path))

    def read(self, path, limit):
        key = paths.key(path)
        if key not in self.entries:
            raise FileNotFoundError(2, "No such file", path)
        return self.contents.get(key, b"")[:limit]

    def identity(self, path):
        key = paths.key(path)
        if key not in self.entries:
            raise FileNotFoundError(2, "No such file", path)
        return 1, self.ids[key]

    def local(self, path):
        return True

    def real(self, path):
        return path


def git_index(names):
    """The bytes of a version 2 git index that holds these names."""
    entries = []
    for name in sorted(n.encode() for n in names):
        fixed = bytes(24) + struct.pack(">I", 0o100644) + bytes(32) + struct.pack(">H", min(len(name), 0xFFF))
        entries.append((fixed + name).ljust((len(fixed) + len(name) + 8) // 8 * 8, b"\0"))
    data = b"DIRC" + struct.pack(">II", 2, len(entries)) + b"".join(entries)
    return data + hashlib.sha1(data).digest()


class MemoryLog:
    path = "history.jsonl (kept in memory only)"

    def __init__(self):
        self.lines = []

    def add(self, how, finds, note=""):
        self.lines += [(how, find.path, note) for find in finds]


class DemoComputer:
    """The made-up computer: its disk, its places and how cleaning changes it."""

    def __init__(self, data=None, now=None):
        data = data or json.loads(resources.files(__package__).joinpath("demo_data", "demo.json").read_text("utf-8"))
        self.now = now or time.time()
        self.home = data["home"]
        self.drive_total, free = data["drive"]["total"], data["drive"]["free"]
        self.drive_root = data["drive"]["root"]
        self.used = self.drive_total - free
        self.disk = MemoryDisk(self.now)
        self.disk.add(self.drive_root, folder=True)
        for path, size, days, text in data["files"]:
            self.disk.add(path, size=size, days=days, data=(text or "").encode())
        for path in data["links"]:
            self.disk.add(path, folder=True, link="link")
        for path in data["cloud"]:
            self.disk.add(path, link="special")
        for folder, names in data["git"].items():
            self.disk.add(paths.join(folder, ".git", "index"), days=1, data=git_index(names))
        self.places = self._places(data["places"])
        self.log = MemoryLog()
        self.bin = []
        self.in_use = {paths.key(paths.join(self.home, IN_USE))}

    def _places(self, known):
        local = paths.join(self.home, "AppData", "Local")
        keep = {"profile": self.home, "local": local, **{k: v for k, v in known.items() if k != "onedrive"}}
        return Places(
            profile=self.home, local=local, keep=keep,
            system=("C:\\Windows", "C:\\Program Files", "C:\\Program Files (x86)", "C:\\ProgramData", "C:\\Users\\Public"),
            data=(paths.join(self.home, "AppData"),), cloud=(known["onedrive"],), downloads=known["downloads"])

    def free(self):
        """Recycled things still take their space; deleted ones do not."""
        return self.drive_total - self.used

    def recycle(self, path):
        self._take(path)
        self.bin.append(path)

    def remove(self, disk, path, identity, aside=""):
        if disk.identity(path) != identity:
            raise OSError("something else has taken its place")
        size = self._take(path)
        self.used -= size

    def _take(self, path):
        if paths.key(path) in self.in_use:
            raise OSError("in use or not allowed: a program has a file in it open")
        size, todo = 0, [self.disk.look(path)]
        while todo:
            item = todo.pop()
            size += item.size
            if item.folder and not item.link:
                todo += self.disk.listing(item.path)
        self.disk.delete(path)
        return size

    def together(self, disk, recycle, again, progress=lambda path: None):
        return _Together(recycle, again, progress)


class _Together:
    """What `together.Together` does, without folders to move things through."""

    def __init__(self, recycle, again, progress):
        self.recycle, self.again, self.progress = recycle, again, progress
        self.answers = {}

    def clean(self, finds, held):
        """As there, all are looked at first and go afterwards, so that Stop leaves them all."""
        going = []
        for find in finds:
            if held.stopped:
                break
            self.progress(find.path)
            self.answers[find.path] = why = self.again(find)
            if not why:
                going.append(find)
        for find in going:
            if held.stopped:
                self.answers[find.path] = NO_TURN
                continue
            try:
                self.recycle(find.path)
            except OSError as error:
                self.answers[find.path] = str(error)
        return {find.path: self.answers.get(find.path, "stopped before it") for find in finds}
