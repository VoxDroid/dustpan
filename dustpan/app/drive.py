"""The engine's tree of the drive as lines, one folder at a time."""
from .. import paths, report
from .listing import Line

class Tree:
    def __init__(self, top):
        self.top = top

    def walk(self, names):
        """The node and path reached by going down these names from the top."""
        node, path = self.top, self.top.name
        for name in names:
            found = next((child for child in node.below if child.name == name and child.folder), None)
            if found is None:
                break
            node, path = found, paths.join(path, name)
        return node, path


def lines(tree, names, drive=None):
    """Lines for one folder. At the top, `drive` = (total, free) adds what the tree does not hold."""
    node, path = tree.walk(names)
    out = []
    for child in sorted(node.below, key=lambda n: (-n.size, n.name.lower())):
        where = paths.join(path, child.name)
        out.append(Line(paths.key(where), report.visible(child.name) + ("\\" if child.folder else ""),
                        "Folder" if child.folder else "", child.size, "other",
                        node=(child, where)))
    if drive and not names:
        total, free = drive
        unseen = total - free - node.size
        if unseen > total // 200:
            out.append(Line("unseen", "Not counted", "Folders that could not be read, and what Windows keeps for itself",
                            unseen, "unseen"))
        out.append(Line("free", "Free", "", free, "free"))
    return out
