"""What takes the most space, whether it can be cleaned or not."""
import heapq
from .measure import measure


def folders(disk, root):
    """[(Entry, Measure)] for everything directly in `root`, biggest first."""
    out = [(item, measure(disk, item)) for item in disk.listing(root)]
    return sorted(out, key=lambda pair: (-pair[1].size, pair[0].name.lower()))


def files(disk, root, count):
    """The biggest files anywhere below `root`."""
    best, todo = [], [root]
    while todo:
        try:
            found = disk.listing(todo.pop())
        except OSError:
            continue
        for item in found:
            if item.link:
                continue
            if item.folder:
                todo.append(item.path)
            else:
                heapq.heappush(best, (item.size, item.path))
                if len(best) > count:
                    heapq.heappop(best)
    return [(path, size) for size, path in sorted(best, key=lambda pair: (-pair[0], pair[1].lower()))]
