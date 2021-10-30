"""Says no. Every path goes through here before anything may touch it.

`refuse` gives the reason a path must be left alone, or '' when it may go.
When in doubt it refuses: a folder that stays costs some space, a folder that
goes by mistake costs somebody's work.
"""
from . import paths

# Folders that Windows keeps at the top of a drive.
TOP = {"$recycle.bin", "system volume information", "recovery", "boot", "efi", "windows", "windows.old",
       "windowsapps", "program files", "program files (x86)", "programdata", "perflogs", "$windows.~bt",
       "$windows.~ws", "$winreagent", "msocache", "documents and settings", "config.msi"}


class Guard:
    def __init__(self, places, leave=()):
        self.places = places
        self.leave = [paths.tidy(path) for path in leave]

    def refuse(self, path, home="", each=False):
        if not paths.lettered(path) or paths.tidy(path) != path:
            return "not a full path on a drive"
        if paths.odd(path):
            return "a name Windows may read differently"
        if paths.depth(path) < 2:
            return "too close to the top of the drive"
        for name, place in self.places.keep.items():
            if paths.within(place, path):
                return f"holds {name}"
        for place in self.leave:
            if paths.within(path, place) or paths.within(place, path):
                return "on your leave-alone list"
        shut = self.shut(path)
        if shut:
            return shut
        if home:
            # Application data is only ever touched where a rule points at it.
            there = paths.parent(path) if each else path
            return "" if paths.key(there) == paths.key(home) else "not where the rule says"
        return self.private(path)

    def closed(self, path):
        """The reason not to look below this path at all, or ''."""
        return self.shut(path) or self.private(path)

    def shut(self, path):
        """Places that no rule may ever touch."""
        first = path[3:].split("\\")[0].lower()
        if first in TOP or any(paths.within(path, place) for place in self.places.system):
            return "belongs to Windows or to installed programs"
        if any(paths.within(path, place) for place in self.places.cloud):
            return "in a synced folder"
        users = paths.parent(self.places.profile)
        if paths.within(path, users) and paths.key(path) != paths.key(users) and not paths.within(path, self.places.profile):
            return "belongs to another user"
        return ""

    def private(self, path):
        """Places where programs keep their own things."""
        if any(paths.within(path, place) for place in self.places.data):
            return "application data"
        for folder in [path, *paths.above(path)]:
            if paths.key(paths.parent(folder)) == paths.key(self.places.profile) and paths.name(folder).startswith("."):
                return "settings of a program"
        return ""

    def linked(self, disk, path):
        """The reason a path is not what it seems on the disk, or ''."""
        found = disk.look(path)
        if found is None:
            return "gone"
        if found.link:
            return "a link"
        for folder in paths.above(path):
            step = disk.look(folder)
            if step is None or step.link:
                return "reached through a link"
        if not disk.local(path):
            return "not on a built-in drive"
        # Short names like PROGRA~1 and drives made with subst end here.
        if paths.key(disk.real(path)) != paths.key(path):
            return "only another name for something else"
        return ""
