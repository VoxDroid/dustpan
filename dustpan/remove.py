"""Deletes one file or folder for good, without ever leaving it.

Links and junctions inside are removed as links; what they point to stays.
"""
import os
import re
import secrets
import stat

from . import paths, windows
from .interrupt import Held
from .paths import wide

# Programs that update themselves rename what is running to .old or the like.
PROGRAMS = re.compile(r"\.(exe|dll|pyd|node|ocx|scr|com|sys)(\.|$)|\.(old|bak|tmp)$", re.I)


class NotRemoved(OSError):
    """Nothing was deleted."""


class PartlyRemoved(OSError):
    """It did not work out completely; the message says what is left where."""


class Stopped(KeyboardInterrupt):
    """Somebody pressed Ctrl+C; the message says what is left where."""

    def __init__(self, text="", done=False):
        super().__init__(text)
        self.done = done


def aside_name(path):
    """A name next to `path` that nobody uses."""
    return paths.join(paths.parent(path), f".dustpan-{secrets.token_hex(8)}")


def remove(disk, path, identity, aside=""):
    """Delete `path` if it still is the thing that was looked at.

    It gets another name first, `aside` when the caller has written one down. Windows refuses that while a program has a
    file in it open. Running programs do not stop it, so they are looked for.
    When something is in use, the old name comes back and nothing is lost.
    """
    with Held() as held:
        try:
            _remove(disk, path, aside or aside_name(path), identity, held)
        except Exception as error:
            if held.stopped:
                raise Stopped(str(error)) from None
            raise
    if held.stopped:
        raise Stopped(done=True)


def _remove(disk, path, aside, identity, held):
    try:
        os.rename(wide(path), wide(aside))
    except OSError as error:
        raise NotRemoved(f"in use or not allowed: {error.strerror}") from None
    try:
        why = "" if disk.identity(aside) == identity else "something else has taken its place"
        doomed = [] if why else everything(aside)
        why = why or running(doomed, held)
    except OSError as error:
        _back(aside, path, held)
        raise NotRemoved(f"cannot be read: {error.strerror}") from None
    except BaseException:       # whatever it is, nothing is deleted yet
        _back(aside, path, held)
        raise
    if held.stopped:
        _back(aside, path, held)
        raise Stopped()
    if why:
        _back(aside, path, held)
        raise NotRemoved(why)
    failed = 0
    for item, folder in doomed:
        if held.stopped:
            raise Stopped(f"What is left of {path} is in {aside}")
        try:
            _delete(item, folder)
        except Exception:       # whatever it is, the message below says where the rest is
            failed += 1
    if failed:
        raise PartlyRemoved(f"{failed} items could not be deleted, what is left is in {aside}")


def running(items, held):
    """Why a program or library among these cannot go now, or ''."""
    for item, _ in items:
        if held.stopped:
            break
        if PROGRAMS.search(paths.name(item)):
            try:
                windows.check_not_running(wide(item))
            except OSError:
                return f"{paths.name(item)} is running or read-only"
    return ""


def _back(aside, path, held):
    try:
        os.rename(wide(aside), wide(path))
    except OSError:
        text = f"nothing was deleted, but it is now called {aside}"
        raise (Stopped if held.stopped else PartlyRemoved)(text) from None


def everything(top):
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
    try:
        windows.delete(wide(path))
    except OSError as error:
        if error.winerror not in (1, 50, 87):       # drives that do not know this call
            raise
        # A folder with something in it is refused here too, and so is a read-only file.
        (os.rmdir if folder else os.unlink)(wide(path))
