"""Walk through folders and collect what the rules recognise."""
from .ages import DAY
from .examine import Find
from .rules import RULES, Look

# Never looked into: what is in there belongs to whatever made it.
SEALED = {".git", "node_modules"}


def scan(examiner, root, progress=lambda folder: None, found=lambda find: None, cancelled=lambda: False):
    """Everything below `root` that a rule applies to, as Finds and Lefts.

    `found` is told about each Find as soon as it is known. Once `cancelled()`
    is true no further folder is looked into.
    """
    disk, guard, out = examiner.disk, examiner.guard, []
    rules = [rule for rule in RULES if not rule.home]
    todo = [(root, None)]
    while todo and not cancelled():
        path, beside = todo.pop()
        if guard.closed(path):
            continue
        progress(path)
        try:
            inside = disk.listing(path)
        except OSError:
            continue
        look = Look(disk, path, inside, beside)
        match = None
        for rule in rules:
            if not rule.fits(name_of(path)):
                continue
            if not rule.names and not rule.seen(look):
                continue        # a rule for any name is silent until the evidence is there
            answer = examiner.examine(rule, path, look)
            if isinstance(answer, Find):
                match = answer
                break
            out.append(answer)
        if match:
            out = [left for left in out if left.path != path] + [match]
            found(match)
            continue
        if name_of(path).lower() in SEALED or any(e.name.lower() == "pyvenv.cfg" for e in inside):
            continue
        todo.extend((e.path, inside) for e in reversed(sorted(inside, key=lambda e: e.name.lower())) if e.folder and not e.link)
    return out


def name_of(path):
    return path.rstrip("\\").rsplit("\\", 1)[-1]


def scan_homes(examiner, progress=lambda folder: None, found=lambda find: None, cancelled=lambda: False):
    """The rules that are about one known place, such as the temp folder."""
    out = []
    for rule in RULES:
        home = rule.home(examiner.guard.places) if rule.home else ""
        if not home:
            continue
        try:
            there = examiner.disk.look(home)
            if there is None:
                continue
            spots = sorted(examiner.disk.listing(home), key=lambda e: e.path.lower()) if rule.each else [there]
        except OSError:
            continue
        # A temp folder can hold tens of thousands of things, nearly all of them too new.
        newest = examiner.now - max(rule.days, examiner.days) * DAY
        for entry in spots:
            if rule.each and (entry.changed > newest or not rule.seen(Look(examiner.disk, entry.path))):
                continue
            if cancelled():
                return out
            progress(entry.path)
            out.append(examiner.examine(rule, entry.path))
            if isinstance(out[-1], Find):
                found(out[-1])
    return out
