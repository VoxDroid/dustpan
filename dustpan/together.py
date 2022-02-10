"""Recycles many things from one folder as a single entry in the Recycle Bin.

The bin takes a good part of a second for every entry, which is too long for
thousands of temp files. So they first move into a new folder next to them,
and only that folder goes to the bin. When that does not work out, everything
moves back.
"""
import os
import time

from . import paths
from .interrupt import Held
from .paths import wide
from .remove import everything, running


def recycle_together(disk, finds, recycle):
    """{path: why it stayed, or '' when it went}. All finds are in the same folder."""
    parent = paths.parent(finds[0].path)
    box = paths.join(parent, "dustpan " + time.strftime("%Y-%m-%d %H.%M.%S"))
    os.mkdir(wide(box))
    answers, moved = {}, []
    with Held() as held:
        for find in finds:
            if held.stopped:
                break
            answers[find.path] = _move(disk, find, box, held)
            if not answers[find.path]:
                moved.append(find.path)
    if held.stopped:
        _put_back(box, moved)
        raise KeyboardInterrupt
    if not moved:
        _put_back(box, moved)
        return answers
    try:
        recycle(box)
    except BaseException as error:
        there = os.path.lexists(wide(box))
        stuck = _put_back(box, moved) if there else {}
        if not isinstance(error, OSError):
            raise
        answers.update({path: stuck.get(path, str(error)) for path in moved})
    return answers


def _move(disk, find, box, held):
    """Put one thing in the box. Returns why it stayed, or ''."""
    target = paths.join(box, paths.name(find.path))
    try:
        why = running(everything(find.path), held)
        if why or held.stopped:
            return why or "stopped"
        os.rename(wide(find.path), wide(target))
    except OSError as error:
        return f"in use or not allowed: {error.strerror}"
    try:
        if disk.identity(target) == find.identity:
            return ""
        os.rename(wide(target), wide(find.path))
        return "something else has taken its place"
    except OSError:
        return f"it was not cleaned, but it is now {target}"


def _put_back(box, moved):
    """Undo the moves. Returns {path: where it is now} for what could not go back."""
    stuck = {}
    for path in moved:
        inside = paths.join(box, paths.name(path))
        try:
            os.rename(wide(inside), wide(path))
        except OSError:
            stuck[path] = f"it was not cleaned, but it is now {inside}"
    try:
        os.rmdir(wide(box))     # refused while something is still in it
    except OSError:
        pass
    return stuck
