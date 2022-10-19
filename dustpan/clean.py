"""Cleans what was chosen, after looking at it all over again."""
from dataclasses import dataclass

from .examine import Left
from .interrupt import Held
from .rules import SAFE
from .remove import Stopped, aside_name
from .together import NO_TURN, Together

MANY = 10       # from here on, things from one folder go to the bin as one
STOPPED_BEFORE = "stopped before it"


@dataclass(frozen=True)
class Result:
    done: bool
    text: str
    moved: bool = False     # not done, and it is not at its path any more
    tried: bool = True      # the history has a line about it


def reason(error):
    """What to say about an error; some come without words."""
    return str(error) or type(error).__name__


class _Held(Held):
    """Holds Ctrl+C back, and the window's Stop counts as `stopped` too."""

    def __init__(self, cancelled):
        self._cancelled = cancelled
        super().__init__()

    @property
    def stopped(self):
        return self._pressed or self._cancelled()

    @stopped.setter
    def stopped(self, value):
        self._pressed = value


class Cleaner:
    def __init__(self, examiner, log, recycle, remove, together=None):
        self.examiner, self.log, self._recycle, self._remove = examiner, log, recycle, remove
        self._together = together       # it moves folders itself, so a made-up disk brings its own

    def clean(self, finds, permanent=False, progress=lambda path: None, cancelled=lambda: False):
        """[Result] for finds of one rule. Never raises for what goes wrong on the disk.

        `cancelled` stops things that go together; for others, the caller asks between two.
        """
        if len(finds) >= MANY and finds[0].rule.each:
            return self._clean_together(finds, progress, cancelled)
        results = []
        for find in finds:
            try:
                progress(find.path)
                results.append(self._clean_one(find, permanent))
            except Exception as error:      # the answers so far must not be lost
                results.append(Result(False, reason(error), self.moved(find)))
        return results

    def _clean_together(self, finds, progress, cancelled):
        together = (self._together or Together)(self.examiner.disk, self._recycle, self._again, progress)
        logged = False
        with _Held(cancelled) as held:      # until the log says what happened
            try:
                self.log.add("recycling", finds, "together, by way of a folder called dustpan and a number")
                logged = True
                answers = together.clean(finds, held)
            except Exception as error:      # what already has an answer keeps it
                known = together.answers if logged else {}
                answers = {find.path: known.get(find.path, reason(error)) for find in finds}
            if cancelled():                 # they were put back because of the Stop
                answers = {path: STOPPED_BEFORE if why in (NO_TURN, "stopped") else why
                           for path, why in answers.items()}
            self._note("recycled", [find for find in finds if not answers[find.path]])
            for find in finds:
                if answers[find.path]:
                    self._note("stayed", [find], answers[find.path])
        if held.stopped and not cancelled():
            stuck = [why for why in answers.values() if "it is now" in why]
            raise Stopped(f"{len(stuck)} things could not go back: {stuck[0]}" if stuck else "")
        results = []
        for find in finds:
            why = answers[find.path]
            results.append(Result(not why, why or "recycled", bool(why) and self.moved(find), logged))
        return results

    def _clean_one(self, find, permanent):
        now = self._again(find)
        if now:
            return Result(False, now, self.moved(find), tried=False)
        # What is not made again by itself only ever goes to the bin.
        permanent = permanent and find.rule.level == SAFE
        doing, done = ("deleting", "deleted") if permanent else ("recycling", "recycled")
        try:
            if permanent:
                # Written down first: after a power cut the history knows where the rest is.
                aside = aside_name(find.path)
                self.log.add(doing, [find], "by way of " + aside)
                self._remove(self.examiner.disk, find.path, find.identity, aside)
            else:
                self.log.add(doing, [find])
                self._recycle(find.path)
        except KeyboardInterrupt as error:
            finished = getattr(error, "done", False) or not permanent and self.examiner.disk.look(find.path) is None
            self._note(done if finished else "stopped", [find], str(error))
            raise
        except Exception as error:
            self._note("failed", [find], reason(error))
            return Result(False, reason(error), self.moved(find))
        self._note(done, [find])
        return Result(True, done)

    def _note(self, how, finds, note=""):
        """Log something that already happened; a full disk must not hide it."""
        try:
            if finds:
                self.log.add(how, finds, note)
        except Exception:
            pass

    def moved(self, find):
        """Whether it is no longer at its path. When that cannot be seen, it counts as there."""
        disk = self.examiner.disk
        try:
            return disk.look(find.path) is None or disk.identity(find.path) != find.identity
        except OSError:
            return False

    def _again(self, find):
        """The reason this find is no longer what was shown, or ''."""
        now = self.examiner.examine(find.rule, find.path)
        if isinstance(now, Left):
            return now.why
        if now.identity != find.identity or now.measure != find.measure:
            return "it changed after you saw it"
        return ""
