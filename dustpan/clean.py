"""Cleans one find, after looking at it all over again."""
from dataclasses import dataclass

from .examine import Left
from .rules import SAFE


@dataclass(frozen=True)
class Result:
    done: bool
    text: str


class Cleaner:
    def __init__(self, examiner, log, recycle):
        self.examiner, self.log, self._recycle = examiner, log, recycle

    def clean(self, find):
        """Recycle one find. Never raises for what goes wrong on the disk."""
        now = self._again(find)
        if now:
            return Result(False, now)
        try:
            self.log.add("recycling", find)
            self._recycle(find.path)
        except OSError as error:
            return Result(False, str(error))
        self.log.add("recycled", find)
        return Result(True, "recycled")

    def _again(self, find):
        """The reason this find is no longer what was shown, or ''."""
        now = self.examiner.examine(find.rule, find.path)
        if isinstance(now, Left):
            return now.why
        if now.identity != find.identity or now.measure != find.measure:
            return "it changed after you saw it"
        return ""
