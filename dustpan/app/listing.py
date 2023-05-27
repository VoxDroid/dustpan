"""What a list shows, the same for every view: headings, and lines that are also layers of the column."""
from dataclasses import dataclass

from .. import ages, sizes
from . import texts


@dataclass(frozen=True)
class Heading:
    key: str
    title: str
    note: str
    size: int


@dataclass(frozen=True)
class Line:
    key: str
    title: str
    sub: str
    size: int
    kind: str               # the pattern its layer is drawn with
    age: str = ""
    pick: str = ""          # the key this line picks or releases; '' when it cannot
    layer: bool = True      # has a layer in the column
    failed: bool = False
    item: object = None     # the items.Item behind it
    cache: object = None    # the advice.Cache behind it
    node: object = None     # the biggest.Node behind it


def thing(item, now):
    return Line(item.key, item.title, f"{item.kind_name}   {item.where}", item.size, item.kind,
                age=ages.ago(now - item.changed), pick=item.key, item=item)


def can_go(items, caches, now):
    """Safe things, things to look at first, and the caches that are only shown."""
    out = []
    for safe, title, note in ((True, texts.SAFE_HEADING, texts.SAFE_NOTE), (False, texts.CHECK_HEADING, texts.CHECK_NOTE)):
        part = [item for item in items if item.safe == safe]
        if part:
            out.append(Heading(title, title, note, sum(item.size for item in part)))
            out += [thing(item, now) for item in part]
    if caches:
        out.append(Heading("caches", texts.CACHES_HEADING, texts.CACHES_NOTE, sum(size for _, size in caches)))
        out += [Line("cache|" + cache.title, cache.title, cache.command, size, "tool", layer=False, cache=cache)
                for cache, size in caches]
    return out


def describe(line, picked):
    """The line as a screen reader says it."""
    if isinstance(line, Heading):
        return f"{line.title}, {line.note}, {sizes.show(line.size)}"
    parts = [line.title, line.sub, sizes.show(line.size)]
    if line.age:
        parts.append("changed " + line.age)
    if line.item:
        parts.append(texts.REASONS[line.item.rule.key])
    if line.pick:
        parts.append("in the pan" if line.pick in picked else "not picked")
    return ", ".join(parts)
