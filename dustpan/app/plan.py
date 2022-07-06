"""What cleaning did to each file and folder."""
from dataclasses import dataclass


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
