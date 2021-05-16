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
    version, count = struct.unpack(">II", data[4:12])
    if version != 2:
        raise Unreadable(f"index version {version}")
    out, at = [], 12
    for _ in range(count):
        start = at
        at += 40 + hash_size + 2
        stop = data.index(b"\0", at)
        out.append(data[at:stop])
        at = start + (stop - start + 8) // 8 * 8
    return [name.decode("utf-8", "replace") for name in out]
