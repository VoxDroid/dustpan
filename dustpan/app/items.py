"""What one line of the list is, made from the engine's rows."""
from dataclasses import dataclass

from .. import paths, report
from ..rules import SAFE
from . import texts

# Which rock a rule's finds are drawn as.
KINDS = {
    "rust-target": "rust", "cargo-elsewhere": "rust", "node-modules": "npm", "next-build": "next",
    "python-venv": "venv", "python-bytecode": "pyc", "python-tools": "pyc", "old-temp": "temp",
    "unity-library": "game", "unreal-intermediate": "game", "cmake-build": "cmake", "dotnet-obj": "dotnet",
    "maven-target": "dotnet", "npm-cache": "cache", "cargo-registry-cache": "cache", "cargo-registry-src": "cache",
    "crash-dumps": "dump", "old-installer": "setup",
}

# Rules about a thing with a name of its own; all others are named after the project around them.
OWN_NAME = {"old-temp", "crash-dumps", "old-installer"}
NAMED_BY_RULE = {"npm-cache", "cargo-registry-cache", "cargo-registry-src"}


@dataclass(frozen=True)
class Item:
    key: str
    row: report.Row
    title: str
    where: str
    size: int
    changed: float

    @property
    def rule(self):
        return self.row.rule

    @property
    def finds(self):
        return self.row.finds

    @property
    def count(self):
        return len(self.row.finds)

    @property
    def safe(self):
        return self.rule.level == SAFE

    @property
    def kind(self):
        return KINDS[self.rule.key]

    @property
    def kind_name(self):
        return texts.KIND_NAMES.get(self.rule.key, self.rule.title)


def make(row, base):
    first = row.finds[0]
    rule = first.rule
    if len(row.finds) > 1:
        key = f"{rule.key}|{first.path[0]}"
        title = texts.group_title(rule.key, len(row.finds))
    else:
        key = paths.key(first.path)
        if rule.key in NAMED_BY_RULE:
            title = rule.title
        elif rule.key in OWN_NAME:
            title = paths.name(first.path)
        else:
            title = paths.name(paths.parent(first.path))
    return Item(key, row, report.visible(title), row.where(base), row.size, row.changed)
