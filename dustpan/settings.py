"""The list of folders that dustpan must leave alone."""
from . import paths


def folder(places):
    return paths.join(places.local, "dustpan")


def leave_list(places):
    """Paths from leave.txt, one on each line."""
    try:
        with open(paths.join(folder(places), "leave.txt"), encoding="utf-8") as file:
            lines = [line.strip() for line in file]
    except FileNotFoundError:
        return []
    return [line for line in lines if line]
