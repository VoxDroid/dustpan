"""The lines of the list: headings and the things under them."""
from dataclasses import dataclass

from . import texts


@dataclass(frozen=True)
class Heading:
    key: str
    title: str
    note: str
    size: int


def lines(items):
    out = []
    for safe, title, note in ((True, texts.SAFE_HEADING, texts.SAFE_NOTE), (False, texts.CHECK_HEADING, texts.CHECK_NOTE)):
        part = [item for item in items if item.safe == safe]
        if part:
            out.append(Heading(title, title, note, sum(item.size for item in part)))
            out += part
    return out
