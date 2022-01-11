"""What takes the most space in a folder, whether it can be cleaned or not."""
from dataclasses import dataclass, field


@dataclass
class Node:
    name: str
    size: int = 0
    folder: bool = True
    below: list = field(default_factory=list)
    locked: int = 0


def tree(disk, root, progress=lambda folder: None):
    """The whole folder as Nodes. Files under 1 MB only count in their folder."""
    top = Node(root)
    order, todo = [], [(root, top, None)]
    while todo:
        path, node, parent = todo.pop()
        order.append((node, parent))
        progress(path)
        try:
            found = disk.listing(path)
        except OSError:
            if node is top:
                raise
            node.locked = 1
            continue
        for item in found:
            if item.link:
                continue
            if item.folder:
                todo.append((item.path, Node(item.name), node))
                continue
            node.size += item.size
            if item.size >= 1 << 20:
                node.below.append(Node(item.name, item.size, folder=False))
    for node, parent in reversed(order):        # folders are added up from the inside out
        if parent:
            parent.size += node.size
            parent.locked += node.locked
            parent.below.append(node)
    return top


def lines(node, least, level=0):
    """[(level, name, size, is it a folder)] for everything of at least that size.

    A folder that is nearly all one thing goes on one line with that thing.
    """
    out = []
    for item in sorted(node.below, key=lambda n: (-n.size, n.name.lower())):
        if item.size < least:
            break
        name = item.name
        while item.folder:
            big = [n for n in item.below if n.size >= least]
            if len(big) != 1 or item.size - big[0].size >= least:
                break
            item = big[0]
            name += "\\" + item.name
        out.append((level, name, item.size, item.folder))
        out += lines(item, least, level + 1)
    return out
