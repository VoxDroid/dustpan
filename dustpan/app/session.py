"""What has been found, what is shown of it and what is picked. Knows nothing about windows."""
from .. import paths, report, sizes
from . import items

SMALL = sizes.read("10 MB")     # the command line hides what is smaller too
ORDERS = {
    "size": lambda item: -item.size,
    "age": lambda item: item.changed,
    "name": lambda item: item.title.lower(),
}


class Session:
    def __init__(self, base=""):
        self.base = base
        self.clear()
        self.order, self.backwards, self.text, self.small = "size", False, "", False

    def clear(self):
        self._finds, self._items, self.picked = {}, None, set()

    def add(self, finds):
        for find in finds:
            self._finds[paths.key(find.path)] = find
        self._items = None

    def forget(self, gone):
        """Drop what has been cleaned."""
        for path in gone:
            self._finds.pop(paths.key(path), None)
        self._items = None
        self.picked &= {item.key for item in self.items()}

    def items(self):
        if self._items is None:
            rows = report.rows(list(self._finds.values()))
            self._items = [items.make(row, self.base) for row in rows]
        return self._items

    def visible(self):
        """Safe ones first, each part in the chosen order."""
        words = self.text.lower().split()
        out = [item for item in self.items()
               if (self.small or item.size >= SMALL) and all(word in self._haystack(item) for word in words)]
        out.sort(key=ORDERS[self.order], reverse=self.backwards)
        out.sort(key=lambda item: not item.safe)
        return out

    def _haystack(self, item):
        return f"{item.title} {item.kind_name} {report.short(item.finds[0].path, self.base)} {item.where}".lower()

    def hidden_small(self):
        """(how many, how much) is not shown for being small."""
        small = [] if self.small else [item for item in self.items() if item.size < SMALL]
        return len(small), sum(item.size for item in small)

    def total(self):
        return sum(item.size for item in self.items())

    def toggle(self, key):
        self.picked ^= {key}

    def pick_safe(self):
        """Pick every safe thing that is shown, or let go of them all when they are picked already."""
        safe = {item.key for item in self.visible() if item.safe}
        if safe <= self.picked:
            self.picked -= safe
        else:
            self.picked |= safe

    def chosen(self):
        """The picked items, also those a filter hides at the moment."""
        out = [item for item in self.items() if item.key in self.picked]
        out.sort(key=lambda item: (not item.safe, -item.size))
        return out
