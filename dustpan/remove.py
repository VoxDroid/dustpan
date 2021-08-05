"""Deletes one file or folder for good, without ever leaving it.

Links and junctions inside are removed as links; what they point to stays.
"""
import os
import stat

from . import paths
from .paths import wide


class NotRemoved(OSError):
    """Nothing was deleted."""


def remove(disk, path, identity):
    """Delete `path` if it still is the thing that was looked at."""
    if disk.identity(path) != identity:
        raise NotRemoved("something else has taken its place")
    for item, folder in _everything(path):
        _delete(item, folder)


def _everything(top):
    """[(path, is it a folder)] with what is inside a folder before the folder."""
    out, todo = [], [top]
    while todo:
        path = todo.pop()
        info = os.lstat(wide(path))
        folder = bool(info.st_file_attributes & stat.FILE_ATTRIBUTE_DIRECTORY)
        out.append((path, folder))
        if folder and not info.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            with os.scandir(wide(path)) as found:
                for item in found:
                    below = paths.join(path, item.name)
                    # Plain files need no second look; anything else goes on the list.
                    if item.stat(follow_symlinks=False).st_file_attributes & (stat.FILE_ATTRIBUTE_DIRECTORY | stat.FILE_ATTRIBUTE_REPARSE_POINT):
                        todo.append(below)
                    else:
                        out.append((below, False))
    out.reverse()
    return out


def _delete(path, folder):
    (os.rmdir if folder else os.unlink)(wide(path))
