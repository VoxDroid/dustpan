"""Turns finds into text."""
import json

from . import ages, sizes
from .table import columns
from .table import bar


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


def rules(known):
    """Every rule with its evidence and its source."""
    lines = []
    for rule in known:
        lines.append(f"{rule.key}: {rule.title}" + (" (look first)" if rule.level == "check" else ""))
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


def as_json(found):
    return json.dumps([{"rule": f.rule.key, "level": f.rule.level, "path": f.path, "size": f.measure.size,
                        "files": f.measure.files, "changed": int(f.measure.changed)} for f in found],
                      indent=2, ensure_ascii=True)
