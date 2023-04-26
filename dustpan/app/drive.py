"""The engine's tree of the drive as lines: what each folder is mostly made of and how much of it can go."""
from collections import Counter, defaultdict

from .. import paths, report
from . import texts
from .items import KINDS
from .listing import Line

EXTENSIONS = {
    "video": "mov mp4 mkv avi webm m4v wmv", "picture": "jpg jpeg png cr3 cr2 nef arw dng heic tif tiff psd gif bmp raw",
    "audio": "wav flac mp3 m4a aif aiff ogg", "document": "pdf docx xlsx pptx odt txt mbox epub zip",
    "vm": "vmdk vdi vhd vhdx qcow2", "program": "exe dll msi node pyd lib cab so",
}
BY_EXTENSION = {ext: name for name, group in EXTENSIONS.items() for ext in group.split()}

# Folders whose name says more than the files in them.
NAMED = {
    "c:\\windows": "system", "c:\\program files": "program", "c:\\program files (x86)": "program",
    "c:\\programdata": "program", "c:\\hiberfil.sys": "system", "c:\\pagefile.sys": "system",
}

LEAST = 500     # smaller than this part of what is shown goes into one line


class Tree:
    def __init__(self, top):
        self.top = top
        self.made_of = {}       # id(node) -> Counter of bytes per category
        order, todo = [], [(top, top.name)]
        while todo:
            node, path = todo.pop()
            order.append((node, path))
            todo += [(child, paths.join(path, child.name)) for child in node.below]
        for node, path in reversed(order):
            count = Counter()
            if not node.folder:
                count[BY_EXTENSION.get(node.name.rpartition(".")[2].lower(), "other")] = node.size
            else:
                for child in node.below:
                    count += self.made_of[id(child)]
                count["other"] += node.size - sum(child.size for child in node.below)
            self.made_of[id(node)] = count

    def category(self, node, path):
        lower = path.lower()
        if lower in NAMED:
            return NAMED[lower]
        if "\\appdata" in lower:
            return "appdata"
        return self.made_of[id(node)].most_common(1)[0][0]

    def walk(self, names):
        """The node and path reached by going down these names from the top."""
        node, path = self.top, self.top.name
        for name in names:
            found = next((child for child in node.below if child.name == name and child.folder), None)
            if found is None:
                break
            node, path = found, paths.join(path, name)
        return node, path


def going(finds):
    """{folder: Counter of the bytes that can go, by kind} for every find and every folder over one."""
    out = defaultdict(Counter)
    for find in finds:
        for path in (find.path, *paths.above(find.path)):
            out[paths.key(path)][KINDS[find.rule.key]] += find.measure.size
    return out


def lines(tree, names, can, item_keys, drive=None):
    """Lines for one folder. At the top, `drive` = (total, free) adds what the tree does not hold."""
    node, path = tree.walk(names)
    least = node.size // LEAST
    children = sorted(node.below, key=lambda n: (-n.size, n.name.lower()))
    shown = [child for child in children if child.size >= max(least, 1)]
    out = []
    for child in shown:
        where = paths.join(path, child.name)
        category = tree.category(child, where)
        kind = category if child.folder else "file-" + category
        found = can.get(paths.key(where), Counter())
        amount = sum(found.values())
        if amount * 2 > child.size:     # mostly things that can go: drawn as the kind that leads them
            category, kind = "code", found.most_common(1)[0][0]
        out.append(Line(paths.key(where), report.visible(child.name) + ("\\" if child.folder else ""),
                        texts.drive_sub(child.folder, category, amount), child.size, kind.removeprefix("file-"),
                        pick=item_keys.get(paths.key(where), ""), node=(child, where)))
    rest = node.size - sum(child.size for child in shown)
    if rest > 0:
        out.append(Line("rest", texts.smaller(len(children) - len(shown)), "", rest, "other"))
    if drive and not names:
        total, free = drive
        unseen = total - free - node.size
        if unseen > total // 200:
            out.append(Line("unseen", "Not counted", "Folders that could not be read, and what Windows keeps for itself",
                            unseen, "unseen"))
        out.append(Line("free", "Free", "", free, "free"))
    return out
