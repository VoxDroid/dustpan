"""What has been found, and what is shown of it. Knows nothing about windows."""
from .. import paths


class Session:
    def __init__(self):
        self.clear()

    def clear(self):
        self._finds = {}

    def add(self, finds):
        for find in finds:
            self._finds[paths.key(find.path)] = find

    def items(self):
        """The finds, the largest first."""
        return sorted(self._finds.values(), key=lambda find: -find.measure.size)

    def total(self):
        return sum(find.measure.size for find in self.items())
