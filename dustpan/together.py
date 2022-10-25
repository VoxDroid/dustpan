"""Recycles many things from one folder as a single entry in the Recycle Bin.

The bin takes a good part of a second for every entry, which is too long for
thousands of temp files. So they first move into a new folder next to them,
and only that folder goes to the bin. When the bin refuses, everything moves
back and each half is tried on its own, so that one awkward file does not
keep the others.
"""
import os
import time

from . import paths
from .paths import wide
from .remove import everything, running

REFUSALS = 30       # give up after the bin has said no this often
LONGEST = 259       # the shell cannot move longer paths
NO_TURN = "it did not come to its turn"


class Together:
    def __init__(self, disk, recycle, again, progress=lambda path: None):
        """`again` says why a find must stay after all, or ''."""
        self.disk, self._recycle, self._again, self._progress = disk, recycle, again, progress
        self.answers, self.stopped, self.refusals = {}, False, 0
        self.stranger = False       # something nobody agreed to is stuck in the box

    def clean(self, finds, held):
        """{path: why it stayed, or '' when it went}. All finds are in the same folder.

        Ctrl+C is `held` back by the caller, until it has written down the answers.
        """
        why = "stopped before it"
        try:
            if not held.stopped:
                self._clean(finds, held)
        except OSError as error:
            why = str(error)
        held.stopped = held.stopped or self.stopped
        return {find.path: self.answers.get(find.path, why) for find in finds}

    def _clean(self, finds, held):
        box, number = paths.join(paths.parent(finds[0].path), "dustpan" + time.strftime("%H%M%S")), 0
        while os.path.lexists(wide(f"{box}{number}")):
            number += 1
        box = f"{box}{number}"
        os.mkdir(wide(box))
        moved, refused, waiting, self.stranger = [], "", [], False
        try:
            for at, find in enumerate(finds):
                if held.stopped:
                    break
                self._progress(find.path)
                why = self._again(find) or self._move(find, box, held)
                self.answers[find.path] = why
                if not why:
                    moved.append(find)
                if self.stranger:
                    waiting = finds[at + 1:]
                    break
            if moved and not self.stranger and not held.stopped:
                try:
                    self._recycle(box)
                except KeyboardInterrupt:
                    self.stopped = True
                except OSError as error:
                    refused = str(error)
        except Exception as error:
            refused = str(error) or type(error).__name__    # what is put back says why
            raise
        finally:
            # Whatever happened: nothing may be left behind in the box.
            if os.path.lexists(wide(box)):
                self._put_back(box, moved, refused or NO_TURN)
            elif refused:
                self.answers.update({find.path: refused for find in moved})
                moved = []
        if self.stranger and not held.stopped:
            # That box stays where it is. The others get a new one.
            others = [find for find in moved if self.answers[find.path] == NO_TURN] + waiting
            if others:
                self._clean(others, held)
            return
        if not refused or self.stopped or held.stopped:
            return
        self.refusals += 1
        left = [find for find in moved if self.answers[find.path] == refused]
        if len(left) > 1 and self.refusals < REFUSALS:
            half = len(left) // 2
            for part in (left[:half], left[half:]):
                if not self.stopped and not held.stopped:
                    self._clean(part, held)

    def _move(self, find, box, held):
        """Put one thing in the box. Returns why it stayed, or ''."""
        target = paths.join(box, paths.name(find.path))
        try:
            items = everything(find.path)
            if max(len(path) for path, _ in items) + len(target) - len(find.path) > LONGEST:
                return "its paths are too long for the Recycle Bin"
            why = running(items, held)
            if why or held.stopped:
                return why or "stopped"
            os.rename(wide(find.path), wide(target))
        except OSError as error:
            return f"in use or not allowed: {error.strerror}"
        why = "something else has taken its place"
        try:
            if self.disk.identity(target) == find.identity:
                return ""
        except OSError:
            why = "it cannot be read"
        try:
            os.rename(wide(target), wide(find.path))
            return why
        except OSError:
            self.stranger = True
            return f"it was not cleaned, but it is now {target}"

    def _put_back(self, box, moved, why):
        for find in moved:
            inside = paths.join(box, paths.name(find.path))
            try:
                os.rename(wide(inside), wide(find.path))
                self.answers[find.path] = why
            except OSError:
                self.answers[find.path] = f"it was not cleaned, but it is now {inside}"
        try:
            os.rmdir(wide(box))     # refused while something is still in it
        except OSError:
            pass
