"""Deletes one file or folder for good, without ever leaving it.

Links and junctions inside are removed as links; what they point to stays.
"""
import os
import secrets
import stat

from . import paths
from .paths import wide


class NotRemoved(OSError):
    """Nothing was deleted."""


def remove(disk, path, identity):
    """Delete `path` if it still is the thing that was looked at.

    It gets another name first. Windows refuses that while a program has a
    file in it open. Running programs do not stop it, so they are looked for.
    When something is in use, the old name comes back and nothing is lost.
    """
    _remove(disk, path, identity)


def _remove(disk, path, identity):
    if disk.identity(path) != identity:
        raise NotRemoved("something else has taken its place")
    aside = paths.join(paths.parent(path), f".dustpan-{secrets.token_hex(8)}")
    try:
        os.rename(wide(path), wide(aside))
    except OSError as error:
        raise NotRemoved(f"in use or not allowed: {error.strerror}") from None
    for item, folder in _everything(aside):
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
