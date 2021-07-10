"""The list of folders that dustpan must leave alone."""
import os

from . import paths


def folder(places):
    return paths.join(places.local, "dustpan")


def leave_list(places):
    """Paths from leave.txt, one on each line. Lines with # are notes."""
    try:
        with open(paths.join(folder(places), "leave.txt"), encoding="utf-8-sig") as file:
            lines = [line.strip() for line in file]
    except FileNotFoundError:
        return []
    out = [paths.tidy(os.path.realpath(line)) if paths.lettered(paths.tidy(line)) else line
           for line in lines if line and not line.startswith("#")]
    return out
