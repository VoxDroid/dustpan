"""Walk through folders and collect what the rules recognise."""
from .examine import Find
from .rules import RULES, Look

# Never looked into: what is in there belongs to whatever made it.
SEALED = {".git", "node_modules"}


def scan(examiner, root):
    """Everything below `root` that a rule applies to, as Finds and Lefts."""
    disk, guard, out = examiner.disk, examiner.guard, []
    rules = RULES
    todo = [(root, None)]
    while todo:
        path, beside = todo.pop()
        if guard.closed(path):
            continue
        try:
            inside = disk.listing(path)
        except OSError:
            continue
        look = Look(disk, path, inside, beside)
        found = None
        for rule in rules:
            if not rule.fits(name_of(path)):
                continue
            answer = examiner.examine(rule, path, look)
            if isinstance(answer, Find):
                found = answer
                break
            out.append(answer)
        if found:
            out = [left for left in out if left.path != path] + [found]
            continue
        if name_of(path).lower() in SEALED or any(e.name.lower() == "pyvenv.cfg" for e in inside):
            continue
        todo.extend((e.path, inside) for e in reversed(sorted(inside, key=lambda e: e.name.lower())) if e.folder and not e.link)
    return out


def name_of(path):
    return path.rstrip("\\").rsplit("\\", 1)[-1]
