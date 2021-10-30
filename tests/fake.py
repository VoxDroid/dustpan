"""A disk that only exists in memory, and a computer to go with it."""
import hashlib
import struct

from dustpan import paths
from dustpan.disk import Entry
from dustpan.places import Places

NOW = 1_600_000_000
DAY = 86400


class FakeDisk:
    """`files` maps a path to a size or to its text. Folders follow from that."""

    count = 0
    aliases = {}

    def __init__(self, files, links=(), special=(), locked=(), ages=None, age=100, born=None):
        FakeDisk.count += 1
        self.number = FakeDisk.count
        self.entries, self.below, self.contents = {}, {}, {}
        self.locked = {paths.key(p) for p in locked}
        self.ages = {paths.key(p): days for p, days in (ages or {}).items()}
        self.age = age
        self.born = {paths.key(p): when for p, when in (born or {}).items()}
        for path, what in files.items():
            data = what if isinstance(what, bytes) else what.encode() if isinstance(what, str) else b""
            self.contents[paths.key(path)] = data
            self._add(path, False, "", len(data) or (what if isinstance(what, int) else 0))
        for path in links:
            self._add(path, True, "link", 0)
        for path in special:
            self._add(path, False, "special", 0)

    def _add(self, path, folder, link, size):
        if paths.key(path) in self.entries:
            return
        changed = NOW - self.ages.get(paths.key(path), self.age) * DAY
        entry = Entry(paths.name(path), path, folder, link, size, changed, self.born.get(paths.key(path), 0))
        self.entries[paths.key(path)] = entry
        if folder and not link:
            self.below.setdefault(paths.key(path), [])
        up = paths.parent(path)
        if up != path:
            self._add(up, True, "", 0)
            self.below[paths.key(up)].append(entry)

    def listing(self, folder):
        if paths.key(folder) in self.locked:
            raise PermissionError(13, "Access is denied")
        if paths.key(folder) not in self.below:
            raise FileNotFoundError(2, "No such folder")
        return list(self.below[paths.key(folder)])

    def look(self, path):
        return self.entries.get(paths.key(path))

    def read(self, path, limit):
        return self.contents[paths.key(path)][:limit]

    def identity(self, path):
        return self.number, list(self.entries).index(paths.key(path))

    def local(self, path):
        return path[0] not in "XYZ"     # these letters are sticks and shares

    def real(self, path):
        return self.aliases.get(paths.key(path), path)


def places():
    """The computer of somebody called Sam."""
    home = "C:\\Users\\sam"
    local = home + "\\AppData\\Local"
    return Places(
        profile=home, local=local,
        keep={"profile": home, "documents": home + "\\Documents", "downloads": home + "\\Downloads",
              "desktop": home + "\\Desktop", "pictures": "D:\\Pictures", "local": local,
              "the folder you are in": home + "\\Documents\\here"},
        system=("C:\\Windows", "C:\\Program Files", "C:\\Program Files (x86)", "C:\\ProgramData", "C:\\Users\\Public"),
        data=(home + "\\AppData",), cloud=(home + "\\OneDrive",), downloads=home + "\\Downloads")


def index(names, version=2, extra=b""):
    """The bytes of a git index that holds these names."""
    out, last = [b"DIRC", struct.pack(">II", version, len(names))], b""
    for name in sorted(n.encode() for n in names):
        entry = bytes(24) + struct.pack(">I", 0o100644) + bytes(12) + bytes(20) + struct.pack(">H", min(len(name), 0xFFF))
        if version == 4:
            same = 0
            while same < min(len(last), len(name)) and last[same] == name[same]:
                same += 1
            out.append(entry + number(len(last) - same) + name[same:] + b"\0")
            last = name
        else:
            size = (len(entry) + len(name) + 8) // 8 * 8
            out.append((entry + name).ljust(size, b"\0"))
    data = b"".join(out) + extra
    return data + hashlib.sha1(data).digest()


def number(value):
    out = [value & 127]
    while value := value >> 7:
        value -= 1
        out.append(value & 127 | 128)
    return bytes(reversed(out))
