"""Add up what is inside a folder."""
from dataclasses import dataclass


@dataclass
class Measure:
    size: int = 0
    files: int = 0
    folders: int = 0


def measure(disk, top):
    """Measure one Entry with everything below it."""
    total = Measure()
    todo = [top]
    while todo:
        item = todo.pop()
        if not item.folder:
            total.files += 1
            total.size += item.size
            continue
        if item is not top:
            total.folders += 1
        todo.extend(disk.listing(item.path))
    return total
