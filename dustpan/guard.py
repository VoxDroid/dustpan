"""Says no. Every path goes through here before anything may touch it.

`refuse` gives the reason a path must be left alone, or '' when it may go.
When in doubt it refuses: a folder that stays costs some space, a folder that
goes by mistake costs somebody's work.
"""
from . import paths


class Guard:
    def __init__(self, places):
        self.places = places

    def refuse(self, path):
        if not paths.lettered(path) or paths.tidy(path) != path:
            return "not a full path on a drive"
        if paths.odd(path):
            return "a name Windows may read differently"
        if paths.depth(path) < 2:
            return "too close to the top of the drive"
        for name, place in self.places.keep.items():
            if paths.within(place, path):
                return f"holds {name}"
        return self.closed(path)

    def closed(self, path):
        """The reason not to look below this path at all, or ''."""
        return self.shut(path)

    def shut(self, path):
        """Places that no rule may ever touch."""
        if any(paths.within(path, place) for place in self.places.system):
            return "belongs to Windows or to installed programs"
        return ""
