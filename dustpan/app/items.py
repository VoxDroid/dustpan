"""What one line of the list is, made from the engine's rows."""
from dataclasses import dataclass

from .. import paths, report
from ..rules import SAFE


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
    return Item(paths.key(first.path), row, report.visible(first.path), row.size)
