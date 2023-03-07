"""The long pieces of work. They run in a worker thread and report through callbacks."""
import time
from dataclasses import dataclass

from .. import advice, biggest, paths
from ..clean import MANY, reason
from ..measure import measure
from ..scan import scan, scan_homes
from . import texts
from .plan import Outcome

PACE = 0.2     # seconds between two reports to the window


class Cancelled(Exception):
    """Somebody pressed Stop. Not an OSError: the engine must not take it for a locked folder."""


class Stoppable:
    """A disk that gives up as soon as `cancelled()` is true, even in the middle of measuring."""

    def __init__(self, disk, cancelled):
        self._disk, self._cancelled = disk, cancelled

    def _check(self):
        if self._cancelled():
            raise Cancelled

    def listing(self, folder):
        self._check()
        return self._disk.listing(folder)

    def look(self, path):
        self._check()
        return self._disk.look(path)

    def read(self, path, limit):
        self._check()
        return self._disk.read(path, limit)

    def identity(self, path):
        return self._disk.identity(path)

    def local(self, path):
        return self._disk.local(path)

    def real(self, path):
        return self._disk.real(path)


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
class Status:
    folders: int = 0
    where: str = ""


@dataclass(frozen=True)
class ScanEnd:
    stopped: bool
    folders: int
    seconds: float
    caches: tuple = ()      # (Cache, size): shown, never cleaned


class _Pace:
    """Collects finds and folders, and hands them on a few times a second."""

    def __init__(self, emit):
        self.emit, self.finds, self.folders, self.where, self.last = emit, [], 0, "", 0.0

    def folder(self, path):
        self.folders += 1
        self.where = path
        self.tick()

    def found(self, find):
        self.finds.append(find)
        self.tick()

    def tick(self, now=False):
        if now or time.monotonic() - self.last >= PACE:
            self.last = time.monotonic()
            finds, self.finds = self.finds, []
            self.emit((finds, Status(self.folders, self.where)))


def scan_job(backend, root, everything, emit, cancelled):
    """Look below `root`; with `everything` also in the temp folder, caches and downloads."""
    started = time.monotonic()
    examiner = backend.examiner(Stoppable(backend.disk, cancelled))
    pace = _Pace(emit)
    caches = []
    try:
        scan(examiner, root, pace.folder, pace.found, cancelled)
        if everything:
            scan_homes(examiner, pace.folder, pace.found, cancelled)
            try:        # a cache that cannot be looked at must not fail the whole scan
                for cache, entry in advice.present(examiner.disk, examiner.guard.places):
                    pace.folder(entry.path)
                    caches.append((cache, measure(examiner.disk, entry).size))
            except OSError:
                pass
    except Cancelled:
        pass
    pace.tick(now=True)
    return ScanEnd(cancelled(), pace.folders, time.monotonic() - started,
                   tuple(sorted(caches, key=lambda pair: -pair[1])))


def clean_job(backend, plan, emit, cancelled):
    """Clean what was reviewed. Returns an Outcome for every file and folder of the plan."""
    cleaner = backend.cleaner()
    out, total = [], plan.things
    for item in plan.items:
        forever = plan.permanent and item.safe
        # Many small ones from one folder go to the bin as one; all others one by one, so Stop works.
        together = item.count >= MANY and item.rule.each
        parts = [list(item.finds)] if together else [[find] for find in item.finds]
        for finds in parts:
            if cancelled():
                out += [Outcome(item, find, False, texts.NOT_TRIED, tried=False) for find in finds]
                continue
            numbers = {find.path: len(out) + n for n, find in enumerate(finds)}

            def step(path):
                emit((numbers[path], total, path, forever))
            try:
                results = cleaner.clean(finds, forever, step, cancelled)
            except Exception as error:      # one that goes wrong must not hide what happened to the rest
                out += [Outcome(item, find, False, reason(error), moved=cleaner.moved(find)) for find in finds]
                continue
            out += [Outcome(item, find, result.done, result.text, result.done and result.text == "deleted",
                            result.moved, result.tried)
                    for find, result in zip(finds, results)]
    return out


def tree_job(backend, root, emit, cancelled):
    """The engine's `biggest.tree` of `root`, or None when stopped."""
    pace = _Pace(emit)
    try:
        return biggest.tree(Stoppable(backend.disk, cancelled), root, pace.folder)
    except Cancelled:
        return None
