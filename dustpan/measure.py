"""Add up what is inside a folder."""
from dataclasses import dataclass

KEEP = {".dustpan-keep", ".dustpan-keep.txt"}    # Explorer likes to add the .txt


@dataclass
class Measure:
    size: int = 0
    files: int = 0
    folders: int = 0
    changed: float = 0.0
    links: int = 0      # links and junctions, counted but never followed
    special: int = 0    # cloud files and other things that only look like files
    locked: int = 0     # folders that could not be read
    repos: int = 0      # git repositories
    keeps: int = 0      # .dustpan-keep files
    cut: bool = False   # stopped early, so the rest means nothing


def measure(disk, top, newest=float("inf")):
    """Measure one Entry with everything below it. Links are never followed.

    Stops at the first thing that changed after `newest`: then the answer is no
    already, and only `changed` is of use.
    """
    total = Measure(changed=top.changed)
    todo = [top]
    while todo:
        item = todo.pop()
        total.changed = max(total.changed, item.changed)
        if item.name.lower() == ".git":
            total.repos += 1
        if item.changed > newest:
            total.cut = True
            return total
        if item.name.lower() in KEEP:
            total.keeps += 1
        if item.link == "link":
            total.links += 1
            continue
        if item.link:
            total.special += 1
            continue
        if not item.folder:
            total.files += 1
            total.size += item.size
            continue
        if item is not top:
            total.folders += 1
        try:
            inside = disk.listing(item.path)
        except OSError:
            total.locked += 1
            continue
        todo.extend(inside)
        if {"head", "objects", "refs"} <= {e.name.lower() for e in inside}:
            total.repos += item.name.lower() != ".git"
    return total
