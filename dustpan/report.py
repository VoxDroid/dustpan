"""Turns finds into text."""
from . import ages, paths, sizes
from .rules import SAFE
from .table import bar, columns


def visible(text):
    """Show characters that hide or turn text around as codes."""
    return "".join(c if c.isprintable() else f"\\u{ord(c):04x}" for c in text)


def short(path, base):
    if base and paths.within(path, base) and paths.key(path) != paths.key(base):
        path = path[len(base):].lstrip("\\")
    return visible(path)


def finds(found, now, base=""):
    """A numbered table under its two headings."""
    cells = [[str(n), sizes.show(f.measure.size), f.rule.title, ages.ago(now - f.measure.changed), short(f.path, base)]
             for n, f in enumerate(found, 1)]
    lines = columns(cells, right=(0, 1))
    safe = [line for line, f in zip(lines, found) if f.rule.level == SAFE]
    rest = [line for line, f in zip(lines, found) if f.rule.level != SAFE]
    out = []
    if safe:
        out += ["Safe to clean, the tool that made it makes it again:", *safe, ""]
    if rest:
        out += ["Have a look first, only you know if you need it:", *rest, ""]
    return out[:-1]


def total(found):
    count = len(found)
    return f"{count} thing{'' if count == 1 else 's'}, {sizes.show(sum(f.measure.size for f in found))}"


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


def shares(pairs, whole):
    """[(name, size)] with a bar for each."""
    rows = [[sizes.show(size), bar(size, whole), visible(name)] for name, size in pairs]
    return columns(rows, right=(0,))
