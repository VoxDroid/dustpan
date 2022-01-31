"""Recycles many things from one folder as a single entry in the Recycle Bin.

The bin takes a good part of a second for every entry, which is too long for
thousands of temp files. So they first move into a new folder next to them,
and only that folder goes to the bin. When that does not work out, everything
moves back.
"""
import os
import time

from . import paths
from .paths import wide


def recycle_together(disk, finds, recycle):
    """{path: ''} when they all went. All finds are in the same folder."""
    parent = paths.parent(finds[0].path)
    box = paths.join(parent, "dustpan " + time.strftime("%Y-%m-%d %H.%M.%S"))
    os.mkdir(wide(box))
    moved = []
    try:
        for find in finds:
            os.rename(wide(find.path), wide(paths.join(box, paths.name(find.path))))
            moved.append(find.path)
        recycle(box)
    except OSError:
        _put_back(box, moved)
        raise
    return {path: "" for path in moved}


def _put_back(box, moved):
    """Undo the moves."""
    for path in moved:
        os.rename(wide(paths.join(box, paths.name(path))), wide(path))
    os.rmdir(wide(box))
