"""Deletes one file or folder for good, without ever leaving it.

Links and junctions inside are removed as links; what they point to stays.
"""
import os
import stat

from . import paths
from .paths import wide


def remove(disk, path, identity):
    """Delete `path` and everything in it."""
    for item, folder in _everything(path):
        _delete(item, folder)


def _everything(top):
    """[(path, is it a folder)] with what is inside a folder before the folder."""
    info = os.lstat(wide(top))
    folder = bool(info.st_file_attributes & stat.FILE_ATTRIBUTE_DIRECTORY)
    out = []
    if folder and not info.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
        with os.scandir(wide(top)) as found:
            for item in found:
                out += _everything(paths.join(top, item.name))
    out.append((top, folder))
    return out


def _delete(path, folder):
    (os.rmdir if folder else os.unlink)(wide(path))
