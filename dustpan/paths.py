"""Windows paths as text. Nothing in here touches a disk."""
import ntpath
from functools import lru_cache


def tidy(path):
    """One spelling for a path: backslashes, no dots."""
    path = ntpath.normpath(path.replace("/", "\\"))
    return path


@lru_cache(maxsize=1 << 16)
def key(path):
    """What two spellings of the same path have in common."""
    return tidy(path).lower()


def join(folder, *names):
    return ntpath.join(folder, *names)


def name(path):
    return ntpath.basename(path)


def parent(path):
    return ntpath.dirname(path)


def within(path, folder):
    """True when `path` is `folder` itself or somewhere below it."""
    path, folder = key(path), key(folder)
    return path == folder or path.startswith(folder.rstrip("\\") + "\\")


def above(path):
    """The folders over a path, nearest first, ending at the drive."""
    path = tidy(path)
    while parent(path) != path:
        path = parent(path)
        yield path
