"""The long pieces of work."""

from ..examine import Find
from ..scan import scan, scan_homes


def scan_job(backend, root, everything):
    """Look below `root`; with `everything` also in the temp folder, caches and downloads."""
    examiner = backend.examiner()
    out = scan(examiner, root) + (scan_homes(examiner) if everything else [])
    return [one for one in out if isinstance(one, Find)]
