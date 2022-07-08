"""What the review step shows and what cleaning is then told to do."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Plan:
    items: tuple                # safe ones first, the largest first within each

    @property
    def size(self):
        return sum(item.size for item in self.items)


@dataclass(frozen=True)
class Outcome:
    """What happened to one file or folder."""
    item: object
    find: object
    done: bool
    text: str


def summary(outcomes):
    """(how many went, how many stayed, bytes that went to the bin)"""
    went = [o for o in outcomes if o.done]
    return len(went), len(outcomes) - len(went), sum(o.find.measure.size for o in went)
