"""What takes the most space in a folder, whether it can be cleaned or not."""
import heapq
from dataclasses import dataclass, field


@dataclass
class Node:
    name: str
    size: int = 0
    below: list = field(default_factory=list)


def tree(disk, root):
    """The whole folder as Nodes, one for every folder in it."""
    top = Node(root)
    order, todo = [], [(root, top, None)]
    while todo:
        path, node, parent = todo.pop()
        order.append((node, parent))
        try:
            found = disk.listing(path)
        except OSError:
            continue
        for item in found:
            if item.folder:
                todo.append((item.path, Node(item.name), node))
                continue
            node.size += item.size
    for node, parent in reversed(order):        # folders are added up from the inside out
        if parent:
            parent.size += node.size
            parent.below.append(node)
    return top


def lines(node, least, level=0):
    """[(level, name, size)] for every folder of at least that size."""
    out = []
    for item in sorted(node.below, key=lambda n: (-n.size, n.name.lower())):
        if item.size < least:
            break
        out.append((level, item.name, item.size))
        out += lines(item, least, level + 1)
    return out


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
