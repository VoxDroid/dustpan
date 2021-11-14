"""Decide about one path: may it go, and if not, why not."""
from dataclasses import dataclass

from . import ages, gitindex, paths
from .measure import KEEP, Measure, measure
from .rules import Look, Rule


@dataclass(frozen=True)
class Find:
    """Something that may go."""
    rule: Rule
    path: str
    measure: Measure
    identity: tuple = ()


@dataclass(frozen=True)
class Left:
    """Something that looked like it, and the reason it stays."""
    rule: Rule
    path: str
    why: str


class Examiner:
    def __init__(self, disk, guard, now, days=0):
        self.disk, self.guard, self.now, self.days = disk, guard, now, days

    def examine(self, rule, path, look=None):
        """A Find or a Left. Anything that cannot be read is left."""
        try:
            why, found = self._judge(rule, path, look or Look(self.disk, path))
        except OSError as error:
            why, found = f"cannot be read: {error.strerror or error}", None
        return Left(rule, path, why) if why else found

    def _judge(self, rule, path, look):
        home = rule.home(self.guard.places) if rule.home else ""
        if rule.home and not home:
            return "not where the rule says", None
        why = self.guard.refuse(path, home, rule.each) or self.guard.linked(self.disk, path)
        if why:
            return why, None
        if not rule.fits(paths.name(path)):
            return "another name", None
        why = rule.missing(look)
        if why:
            return why, None
        days = max(rule.days, self.days)
        total = measure(self.disk, self.disk.look(path), self.now - days * ages.DAY if days else float("inf"))
        if total.locked:
            return "some of it cannot be read", None
        if total.special:
            return "holds cloud or special files", None
        if total.repos:
            return "holds a git repository", None
        if total.keeps:
            return "a .dustpan-keep file says so", None
        if self.kept(path):
            return "a .dustpan-keep file says so", None
        age = self.now - total.changed
        if total.cut or age < days * ages.DAY:
            return f"changed {'just now' if age < ages.HOUR else ages.show(age) + ' ago'}", None
        try:
            if gitindex.tracked(self.disk, path):
                return "git has files of it", None
        except gitindex.Unreadable as error:
            return f"cannot tell what git has: {error}", None
        return "", Find(rule, path, total, self.disk.identity(path))

    def kept(self, path):
        """A file called .dustpan-keep protects its folder and all below."""
        return any(self.disk.look(paths.join(folder, name)) for folder in paths.above(path) for name in KEEP)
