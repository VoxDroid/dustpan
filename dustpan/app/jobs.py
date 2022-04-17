"""The long pieces of work."""

from ..examine import Find
from ..scan import scan


def scan_job(backend, root):
    return [one for one in scan(backend.examiner(), root) if isinstance(one, Find)]
