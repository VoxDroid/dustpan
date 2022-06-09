"""What has been found, and what is shown of it. Knows nothing about windows."""
from .. import paths, report
from . import items


class Session:
    def __init__(self, base=""):
        self.base = base
        self.clear()

    def clear(self):
        self._finds, self._items = {}, None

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
        return sorted(self.items(), key=lambda item: (not item.safe, -item.size))

    def total(self):
        return sum(item.size for item in self.items())
