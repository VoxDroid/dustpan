"""The only module that reads the real disk. The tests swap in a made-up one."""
import os
import stat
from dataclasses import dataclass

from . import paths
from .paths import wide
from .windows import FIXED, drive_type, final_path

LINKS = {stat.IO_REPARSE_TAG_SYMLINK, stat.IO_REPARSE_TAG_MOUNT_POINT}

# Offline, or fetched as soon as somebody opens or reads it.
CLOUD = 0x1000 | 0x40000 | 0x400000


@dataclass(frozen=True)
class Entry:
    name: str
    path: str
    folder: bool
    link: str       # "" for plain ones, "link" for links and junctions, "special" for the rest
    size: int
    changed: float  # written or created, whichever is later
    born: float = 0.0


def entry(name, path, info):
    """An Entry from what Windows says about a file, without following links."""
    attributes = info.st_file_attributes
    link = ""
    if attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
        link = "link" if info.st_reparse_tag in LINKS else "special"
    if attributes & CLOUD and not link:
        link = "special"
    folder = bool(attributes & stat.FILE_ATTRIBUTE_DIRECTORY)
    born = getattr(info, "st_birthtime", info.st_ctime)
    size = 0 if folder or link else info.st_size
    return Entry(name, path, folder, link, size, max(info.st_mtime, born), born)


class Disk:
    def listing(self, folder):
        """Entries of a folder. Raises OSError when it cannot be read."""
        base = folder.rstrip("\\") + "\\"
        with os.scandir(wide(folder)) as found:
            return [entry(f.name, base + f.name, f.stat(follow_symlinks=False)) for f in found]

    def look(self, path):
        """The Entry for one path, or None when nothing is there."""
        try:
            return entry(paths.name(path), path, os.lstat(wide(path)))
        except (FileNotFoundError, NotADirectoryError):
            return None

    def read(self, path, limit):
        """The first `limit` bytes of a file."""
        with open(wide(path), "rb") as file:
            # Asking for more than there is would reserve memory for all of it.
            return file.read(min(limit, os.fstat(file.fileno()).st_size))

    def identity(self, path):
        """Which file or folder this is, whatever it is called."""
        info = os.lstat(wide(path))
        return info.st_dev, info.st_ino

    def local(self, path):
        """True on a drive that is built in, not a stick or a share."""
        return drive_type(path[:3]) == FIXED

    def real(self, path):
        """The path Windows itself uses for this. Another one means a second name."""
        return final_path(wide(path))
