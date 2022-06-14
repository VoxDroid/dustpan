"""What has been found, what is shown of it and what is picked. Knows nothing about windows."""
from .. import paths, report
from . import items


class Session:
    def __init__(self, base=""):
        self.base = base
        self.clear()
        self.text = ""

    def clear(self):
        self._finds, self._items, self.picked = {}, None, set()

    def add(self, finds):
        for find in finds:
            self._finds[paths.key(find.path)] = find
        self._items = None

    def items(self):
        if self._items is None:
            rows = report.rows(list(self._finds.values()))
            self._items = [items.make(row, self.base) for row in rows]
        return self._items

    def visible(self):
        """Safe ones first, the largest first in each part."""
        words = self.text.lower().split()
        out = [item for item in self.items() if all(word in self._haystack(item) for word in words)]
        out.sort(key=lambda item: (not item.safe, -item.size))
        return out

    def _haystack(self, item):
        return f"{item.title} {item.kind_name} {report.short(item.finds[0].path, self.base)} {item.where}".lower()

    def total(self):
        return sum(item.size for item in self.items())

    def toggle(self, key):
        self.picked ^= {key}
