"""The only module that reads the real disk. The tests swap in a made-up one."""
import os
import stat
from dataclasses import dataclass

from . import paths


@dataclass(frozen=True)
class Entry:
    name: str
    path: str
    folder: bool
    size: int
    changed: float


def entry(name, path, info):
    """An Entry from what Windows says about a file."""
    attributes = info.st_file_attributes
    folder = bool(attributes & stat.FILE_ATTRIBUTE_DIRECTORY)
    size = 0 if folder else info.st_size
    return Entry(name, path, folder, size, info.st_mtime)


class Disk:
    def listing(self, folder):
        """Entries of a folder. Raises OSError when it cannot be read."""
        base = folder.rstrip("\\") + "\\"
        with os.scandir(folder) as found:
            return [entry(f.name, base + f.name, f.stat(follow_symlinks=False)) for f in found]

    def look(self, path):
        """The Entry for one path, or None when nothing is there."""
        try:
            return entry(paths.name(path), path, os.lstat(path))
        except (FileNotFoundError, NotADirectoryError):
            return None

    def read(self, path, limit):
        """The first `limit` bytes of a file."""
        with open(path, "rb") as file:
            return file.read(limit)
