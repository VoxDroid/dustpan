"""Add up what is inside a folder."""
from dataclasses import dataclass


@dataclass
class Measure:
    size: int = 0


def measure(disk, top):
    """Measure one Entry with everything below it."""
    total = Measure()
    todo = [top]
    while todo:
        item = todo.pop()
        if not item.folder:
            total.size += item.size
            continue
        todo.extend(disk.listing(item.path))
    return total
