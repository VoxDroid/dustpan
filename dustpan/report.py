"""Turns finds into text."""

from . import ages, sizes
from .table import columns


def visible(text):
    """Show characters that hide or turn text around as codes."""
    return "".join(c if c.isprintable() else f"\\u{ord(c):04x}" for c in text)


def finds(found, now):
    """A numbered table."""
    rows = [[str(n), sizes.show(f.measure.size), f.rule.title,
             "look first" if f.rule.level == "check" else "safe",
             ages.show(now - f.measure.changed), visible(f.path)] for n, f in enumerate(found, 1)]
    return columns(rows, right=(0, 1))


def total(found):
    count = len(found)
    return f"{count} thing{'' if count == 1 else 's'}, {sizes.show(sum(f.measure.size for f in found))}"


def shares(pairs):
    """[(name, size)] as lines."""
    rows = [[sizes.show(size), visible(name)] for name, size in pairs]
    return columns(rows, right=(0,))
