"""What the review step shows and what cleaning is then told to do."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Plan:
    items: tuple                # safe ones first, the largest first within each
    permanent: bool = False     # delete the safe ones for good

    @property
    def to_bin(self):
        return [item for item in self.items if not (self.permanent and item.safe)]

    @property
    def for_good(self):
        return [item for item in self.items if self.permanent and item.safe]

    @property
    def size(self):
        return sum(item.size for item in self.items)

    @property
    def things(self):
        """Files and folders, counting each of those taken together."""
        return sum(item.count for item in self.items)


@dataclass(frozen=True)
class Outcome:
    """What happened to one file or folder."""
    item: object
    find: object
    done: bool
    text: str
    forever: bool = False
    moved: bool = False     # not done, and it is not at its path any more
    tried: bool = True      # the history has a line about it


def summary(outcomes):
    """(how many went, how many stayed, bytes that went to the bin, bytes freed)"""
    went = [o for o in outcomes if o.done]
    return (len(went), len(outcomes) - len(went),
            sum(o.find.measure.size for o in went if not o.forever),
            sum(o.find.measure.size for o in went if o.forever))
