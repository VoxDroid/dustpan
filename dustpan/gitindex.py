"""Reads git's index, to leave alone what somebody has committed.

Git itself is not started: running it inside a folder can run programs that
the folder's own settings ask for. The format is described in
https://git-scm.com/docs/index-format.
"""
import struct

from . import paths

LIMIT = 256 << 20


class Unreadable(Exception):
    """This index cannot be understood, so nothing can be said about it."""


def names(data, hash_size=20):
    """All paths in an index file."""
    if len(data) < 12 + hash_size or data[:4] != b"DIRC":
        raise Unreadable("not an index")
    version, count = struct.unpack(">II", data[4:12])
    if version not in (2, 3, 4):
        raise Unreadable(f"index version {version}")
    out, at, last, end = [], 12, b"", len(data) - hash_size
    for _ in range(count):
        start = at
        at += 40 + hash_size + 2
        if at > end:
            raise Unreadable("cut short")
        mode, = struct.unpack(">I", data[start + 24:start + 28])
        if mode >> 12 not in (0o4, 0o10, 0o12, 0o16):
            raise Unreadable("a strange file mode")
        flags, = struct.unpack(">H", data[at - 2:at])
        if flags & 0x4000:
            if version == 2:
                raise Unreadable("flags that version 2 does not have")
            at += 2
        if version == 4:
            strip, at = _number(data, at, end)
            stop = data.find(b"\0", at, end)
            if stop < 0 or strip > len(last):
                raise Unreadable("a broken name")
            last = last[:len(last) - strip] + data[at:stop]
            at = stop + 1
            out.append(last)
            continue
        stop = data.find(b"\0", at, end)
        if stop <= at:
            raise Unreadable("a broken name")
        out.append(data[at:stop])
        at = start + (stop - start + 8) // 8 * 8
    while at < end:
        # Extensions: four letters and a length. Small letters must be understood.
        if at + 8 > end:
            raise Unreadable("a broken extension")
        kind, size = struct.unpack(">4sI", data[at:at + 8])
        if kind != b"sdir" and not 65 <= kind[0] <= 90:
            raise Unreadable("an extension that must be understood")
        at += 8 + size
    if at != end:
        raise Unreadable("cut short")
    return [name.decode("utf-8", "replace") for name in out]


def _number(data, at, end):
    """The variable width number that version 4 puts before each name."""
    value = -1
    while at < end:
        value = (value + 1) << 7 | data[at] & 127
        at += 1
        if not data[at - 1] & 128:
            return value, at
    raise Unreadable("a broken number")


def find(disk, path):
    """(top of the work tree, index file) of the repository around `path`, or None."""
    for folder in paths.above(path):
        dot = disk.look(paths.join(folder, ".git"))
        if dot is None:
            continue
        if dot.folder:
            return folder, paths.join(dot.path, "index")
        text = disk.read(dot.path, 4096).decode("utf-8", "replace").strip()
        if dot.link or not text.startswith("gitdir: "):
            raise Unreadable("a .git file that points nowhere")
        return folder, paths.join(paths.tidy(paths.join(folder, text[8:].replace("/", "\\"))), "index")
    return None


def _new(disk, folder):
    """True for a repository without a single commit, which has no index yet."""
    head = disk.look(paths.join(folder, "HEAD"))
    if head is None or not disk.read(head.path, 100).startswith(b"ref: "):
        return False
    # Anything ever added or fetched is in `objects`; a new one has two empty folders there.
    objects = paths.join(folder, "objects")
    return disk.look(paths.join(folder, "commondir")) is None and disk.look(objects) is not None and all(
        e.folder and not e.link and e.name in ("info", "pack") and not disk.listing(e.path) for e in disk.listing(objects))


def tracked(disk, path):
    """True when git keeps `path`, or anything below it, in its index.

    Every repository on the way up is asked, not only the nearest one.
    """
    while True:
        repo = find(disk, path)
        if repo is None:
            return False
        top, index = repo
        if disk.look(index) is None:
            if not _new(disk, paths.parent(index)):
                raise Unreadable("its index is missing")
        else:
            data = disk.read(index, LIMIT)
            try:
                known = names(data)
            except Unreadable:
                known = names(data, 32)     # repositories that use SHA-256
            here = path[len(top):].strip("\\").replace("\\", "/").lower()
            for name in map(str.lower, known):
                if name == here or name.startswith(here + "/") or name.endswith("/") and here.startswith(name):
                    return True
        path = top
