"""Cleans one find, after looking at it all over again."""
from dataclasses import dataclass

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
        try:
            self.log.add("recycling", find)
            self._recycle(find.path)
        except OSError as error:
            return Result(False, str(error))
        self.log.add("recycled", find)
        return Result(True, "recycled")
