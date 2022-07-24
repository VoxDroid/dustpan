"""Why a thing was recognised: what lies in and around it."""
from dataclasses import dataclass

from .. import paths, report, sizes

@dataclass(frozen=True)
class Line:
    depth: int
    name: str           # folders end in a backslash
    note: str = ""      # a size


def _pick(disk, folder, others, skip=""):
    """A few names out of one folder."""
    try:
        entries = disk.listing(folder)
    except OSError:
        return []
    names = [report.visible(entry.name) + ("\\" if entry.folder else "")
             for entry in sorted(entries, key=lambda e: (not e.folder, e.name.lower()))
             if entry.name.lower() != skip.lower() and not entry.name.startswith(".")]
    left = len(names) - others
    return names[:others] + ([f"and {left:,} more"] if left > 0 else [])


def tree(disk, base, item):
    """Lines to draw as a small tree."""
    first = item.finds[0]
    if item.count > 1:
        lines = [Line(0, f"{item.count:,} places, the largest:")]
        for find in item.finds[:5]:
            lines.append(Line(1, report.short(find.path, base), sizes.show(find.measure.size)))
        if item.count > 5:
            lines.append(Line(1, f"and {item.count - 5:,} more"))
        return lines
    parent = paths.parent(first.path)
    lines = [Line(0, report.short(parent, base) + "\\")]
    own = paths.name(first.path)
    if not first.rule.home:
        lines += [Line(1, name) for name in _pick(disk, parent, 2, own)]
    entry = None
    try:
        entry = disk.look(first.path)
    except OSError:
        pass
    folder = bool(entry and entry.folder)
    lines.append(Line(1, report.visible(own) + ("\\" if folder else ""), sizes.show(item.size)))
    if folder:
        lines += [Line(2, name) for name in _pick(disk, first.path, 3)]
    return lines


def checks(item):
    """What the engine made sure of before it offered this."""
    out = ["Git has no files of it", "No repository and no keep file inside", "No cloud files, nothing unreadable"]
    if item.rule.days:
        out.append(f"Unchanged for at least {item.rule.days} days")
    out.append("Looked at again right before it goes")
    return out
