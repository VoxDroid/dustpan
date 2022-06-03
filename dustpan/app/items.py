"""What one line of the list is, made from the engine's rows."""
from dataclasses import dataclass

from .. import paths, report
from ..rules import SAFE

# Rules about a thing with a name of its own; all others are named after the project around them.
OWN_NAME = {"old-temp", "crash-dumps", "old-installer"}
NAMED_BY_RULE = {"npm-cache", "cargo-registry-cache", "cargo-registry-src"}


@dataclass(frozen=True)
class Item:
    key: str
    row: report.Row
    title: str
    size: int

    @property
    def rule(self):
        return self.row.rule

    @property
    def finds(self):
        return self.row.finds

    @property
    def safe(self):
        return self.rule.level == SAFE


def make(row):
    first = row.finds[0]
    rule = first.rule
    key = paths.key(first.path)
    if rule.key in NAMED_BY_RULE:
        title = rule.title
    elif rule.key in OWN_NAME:
        title = paths.name(first.path)
    else:
        title = paths.name(paths.parent(first.path))
    return Item(key, row, report.visible(title), row.size)
