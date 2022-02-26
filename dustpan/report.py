"""Turns finds into text."""
import ntpath
from dataclasses import dataclass

from . import ages, paths, sizes
from .rules import SAFE
from .table import columns


def visible(text):
    """Show characters that hide or turn text around as codes."""
    return "".join(c if c.isprintable() else f"\\u{ord(c):04x}" for c in text)


@dataclass(frozen=True)
class Row:
    """One numbered line: a find, or many small ones of the same kind."""
    finds: tuple

    @property
    def rule(self):
        return self.finds[0].rule

    @property
    def size(self):
        return sum(find.measure.size for find in self.finds)

    @property
    def changed(self):
        return max(find.measure.changed for find in self.finds)

    def where(self, base=""):
        """The path, or how many paths; without `base` when it is inside of that."""
        if len(self.finds) == 1:
            return short(self.finds[0].path, base)
        top = ntpath.commonpath([paths.parent(find.path) for find in self.finds])
        count = f"{len(self.finds):,}"
        return f"{count} places" if base and paths.key(top) == paths.key(base) else f"{count} in {short(top, base)}"


def short(path, base):
    if base and paths.within(path, base) and paths.key(path) != paths.key(base):
        path = path[len(base):].lstrip("\\")
    return visible(path)


def rows(finds, least=0, each=False):
    """Rows in the order they are shown: safe ones first, then by size.

    Only what is smaller than `least` is taken together. Anything bigger should
    be seen before somebody chooses it.
    """
    groups = {}
    for find in finds:
        alone = each or not find.rule.together or find.measure.size >= least
        groups.setdefault(find.path if alone else find.rule.key + find.path[0], []).append(find)
    out = [Row(tuple(sorted(group, key=lambda f: (-f.measure.size, f.path.lower())))) for group in groups.values()]
    return sorted(out, key=lambda row: (row.rule.level != SAFE, -row.size, row.finds[0].path.lower()))


def table(shown, now, base="", numbers=True):
    """The rows under their two headings."""
    cells = [[str(n) if numbers else "", sizes.show(row.size), row.rule.title, ages.ago(now - row.changed), row.where(base)]
             for n, row in enumerate(shown, 1)]
    lines = columns(cells, right=(0, 1))
    safe = [line for line, row in zip(lines, shown) if row.rule.level == SAFE]
    rest = [line for line, row in zip(lines, shown) if row.rule.level != SAFE]
    out = []
    if safe:
        out += ["Safe to clean, the tool that made it makes it again:", *safe, ""]
    if rest:
        out += ["Have a look first, only you know if you need it:", *rest, ""]
    return out[:-1]


def total(shown):
    return sizes.show(sum(row.size for row in shown))


def rules(known):
    """Every rule with its evidence and its source."""
    lines = []
    for rule in known:
        lines.append(f"{rule.title}" + ("" if rule.level == SAFE else " (look first)"))
        if rule.names:
            lines.append("  called:   " + " or ".join(rule.names))
        lines += [f"  needs:    {need.text}" for need in rule.needs]
        if rule.days:
            lines.append(f"  needs:    unchanged for {rule.days} days")
        lines += [f"  get back: {rule.rebuild}", f"  source:   {rule.source}", ""]
    return lines[:-1]


def chosen(rows, base):
    """What was chosen, once more, with names for what was taken together."""
    lines = []
    for row in rows:
        lines.append(f"  {sizes.show(row.size)}  {row.rule.title}  {row.where(base)}")
        if len(row.finds) > 1:
            lines += [f"      {sizes.show(find.measure.size)}  {short(find.path, base)}" for find in row.finds[:3]]
            if len(row.finds) > 3:
                lines.append(f"      and {len(row.finds) - 3:,} more; --each lists them all")
    return lines
