"""Windows paths as text. Nothing in here touches a disk."""
import ntpath
from functools import lru_cache
import re


def tidy(path):
    """One spelling for a path: backslashes, no dots, a capital drive letter."""
    path = ntpath.normpath(path.replace("/", "\\"))
    if path[1:2] == ":":
        path = path[0].upper() + path[1:]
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


def lettered(path):
    """True for full paths on a drive letter, not for shares or devices."""
    return len(path) > 2 and path[0].isascii() and path[0].isalpha() and path[1:3] == ":\\"


def depth(path):
    """How many names follow the drive letter."""
    return len([part for part in tidy(path)[3:].split("\\") if part])


def odd(path):
    """True when Windows could read a name in this path as something else."""
    for part in path[3:].split("\\"):
        if part != part.rstrip(". ") or re.search(r'[<>:"|?*\x00-\x1f]', part):
            return True
        if re.fullmatch(r"(con|prn|aux|nul|com\d|lpt\d)(\..*)?", part, re.I):
            return True
    return False


def wide(path):
    """The spelling that also works past 260 characters."""
    return "\\\\?\\" + path if lettered(path) else path


def narrow(path):
    """The spelling people know."""
    return path.removeprefix("\\\\?\\")
