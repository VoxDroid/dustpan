"""A disk that only exists in memory: it answers like the real one."""
from . import paths
from .ages import DAY
from .disk import Entry

LONG_AGO = 3650         # days; folders count as very old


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
