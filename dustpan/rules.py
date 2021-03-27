"""What may be cleaned, and the evidence each kind needs.

A name alone is never enough: every rule also asks for evidence in or next to
the folder. Each rule names the page or the source it rests on.
"""
from dataclasses import dataclass
from typing import Callable


SAFE = "safe"       # made again by the tool that made it
CHECK = "check"     # probably not needed, but have a look first


@dataclass(frozen=True)
class Need:
    text: str
    met: Callable


@dataclass(frozen=True)
class Rule:
    key: str
    title: str
    names: tuple        # folder names it can apply to; empty means any
    needs: tuple
    rebuild: str
    source: str
    level: str = SAFE

    def fits(self, name):
        return not self.names or name.lower() in self.names

    def missing(self, look):
        """The first piece of evidence that is not there, or ''."""
        return next((f"missing: {need.text}" for need in self.needs if not need.met(look)), "")


class Look:
    """What there is to see around one path. Reads only what is asked for."""

    def __init__(self, disk, path, inside=None):
        self.disk, self.path = disk, path
        self._inside = inside

    @property
    def inside(self):
        if self._inside is None:
            self._inside = self.disk.listing(self.path)
        return self._inside


RULES = [
]


def by_key(key):
    return next(rule for rule in RULES if rule.key == key)
