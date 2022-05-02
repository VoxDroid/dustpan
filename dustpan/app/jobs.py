"""The long pieces of work."""

from .. import paths
from ..examine import Find
from ..scan import scan, scan_homes
from . import texts


def folder_problem(backend, root):
    """Why this folder cannot be looked in, or '' when it can."""
    if not paths.lettered(root):
        return texts.not_a_folder(root)
    why = backend.examiner().guard.closed(root)
    if why:
        return texts.refused(root, why)
    there = backend.disk.look(root)
    if there is None or not there.folder:
        return texts.gone(root)
    return ""


def scan_job(backend, root, everything):
    """Look below `root`; with `everything` also in the temp folder, caches and downloads."""
    examiner = backend.examiner()
    out = scan(examiner, root) + (scan_homes(examiner) if everything else [])
    return [one for one in out if isinstance(one, Find)]
