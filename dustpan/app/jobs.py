"""The long pieces of work. They run in a worker thread and report through callbacks."""
import time
from dataclasses import dataclass

from .. import paths
from ..scan import scan, scan_homes
from . import texts

PACE = 0.2     # seconds between two reports to the window


def folder_problem(backend, root):
    """Why this folder cannot be looked in, or '' when it can."""
    if not paths.lettered(root):
        return texts.not_a_folder(root)
    why = backend.examiner().guard.closed(root)
    if why:
        return texts.refused(root, why)
    try:
        there = backend.disk.look(root)
        if there is None or not there.folder:
            return texts.gone(root)
        backend.disk.listing(root)
    except OSError as error:
        return texts.unreadable(root, error.strerror or str(error))
    return ""


@dataclass(frozen=True)
class ScanEnd:
    stopped: bool


class _Pace:
    """Collects finds and hands them on a few times a second."""

    def __init__(self, emit):
        self.emit, self.finds, self.last = emit, [], 0.0

    def found(self, find):
        self.finds.append(find)
        self.tick()

    def tick(self, now=False):
        if now or time.monotonic() - self.last >= PACE:
            self.last = time.monotonic()
            finds, self.finds = self.finds, []
            self.emit(finds)


def scan_job(backend, root, everything, emit, cancelled):
    """Look below `root`; with `everything` also in the temp folder, caches and downloads."""
    examiner = backend.examiner()
    pace = _Pace(emit)
    scan(examiner, root, found=pace.found, cancelled=cancelled)
    if everything:
        scan_homes(examiner, found=pace.found, cancelled=cancelled)
    pace.tick(now=True)
    return ScanEnd(cancelled())
