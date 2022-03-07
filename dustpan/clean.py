"""Cleans what was chosen, after looking at it all over again."""
from dataclasses import dataclass

from .examine import Left
from .rules import SAFE
from .remove import Stopped
from .together import Together

MANY = 10       # from here on, things from one folder go to the bin as one


@dataclass(frozen=True)
class Result:
    done: bool
    text: str


class Cleaner:
    def __init__(self, examiner, log, recycle, remove):
        self.examiner, self.log, self._recycle, self._remove = examiner, log, recycle, remove

    def clean(self, finds, permanent=False, progress=lambda path: None):
        """[Result] for finds of one rule. Never raises for what goes wrong on the disk."""
        results = {}
        if len(finds) >= MANY and finds[0].rule.each:
            ready = []
            for find in finds:
                progress(find.path)
                why = self._again(find)
                if why:
                    results[find.path] = Result(False, why)
                else:
                    ready.append(find)
            if ready:
                results.update(self._clean_together(ready))
        else:
            for find in finds:
                progress(find.path)
                results[find.path] = self._clean_one(find, permanent)
        return [results[find.path] for find in finds]

    def _clean_together(self, finds):
        together = Together(self.examiner.disk, self._recycle, self._again)
        try:
            self.log.add("recycling", finds)
            answers = together.clean(finds)
        except OSError as error:
            answers = {find.path: str(error) for find in finds}
        self._note("recycled", [find for find in finds if not answers[find.path]])
        for find in finds:
            if answers[find.path]:
                self._note("failed", [find], answers[find.path])
        if together.stopped:
            stuck = [why for why in answers.values() if "it is now" in why]
            raise Stopped(f"{len(stuck)} things could not go back: {stuck[0]}" if stuck else "")
        return {path: Result(not why, why or "recycled") for path, why in answers.items()}

    def _clean_one(self, find, permanent):
        now = self._again(find)
        if now:
            return Result(False, now)
        # What is not made again by itself only ever goes to the bin.
        permanent = permanent and find.rule.level == SAFE
        doing, done = ("deleting", "deleted") if permanent else ("recycling", "recycled")
        try:
            self.log.add(doing, [find])
            if permanent:
                self._remove(self.examiner.disk, find.path, find.identity)
            else:
                self._recycle(find.path)
        except KeyboardInterrupt as error:
            finished = getattr(error, "done", False) or not permanent and self.examiner.disk.look(find.path) is None
            self._note(done if finished else "stopped", [find], str(error))
            raise
        except OSError as error:
            self._note("failed", [find], str(error))
            return Result(False, str(error))
        self._note(done, [find])
        return Result(True, done)

    def _note(self, how, finds, note=""):
        """Log something that already happened; a full disk must not hide it."""
        try:
            self.log.add(how, finds, note)
        except OSError:
            pass

    def _again(self, find):
        """The reason this find is no longer what was shown, or ''."""
        now = self.examiner.examine(find.rule, find.path)
        if isinstance(now, Left):
            return now.why
        if now.identity != find.identity or now.measure != find.measure:
            return "it changed after you saw it"
        return ""
