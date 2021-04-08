"""Walk through folders and collect what the rules recognise."""
from .rules import RULES, Look


def scan(examiner, root):
    """Everything below `root` that a rule applies to, as Finds and Lefts."""
    disk, out = examiner.disk, []
    rules = RULES
    todo = [root]
    while todo:
        path = todo.pop()
        inside = disk.listing(path)
        look = Look(disk, path, inside)
        for rule in rules:
            if rule.fits(name_of(path)):
                out.append(examiner.examine(rule, path, look))
        todo.extend(e.path for e in reversed(sorted(inside, key=lambda e: e.name.lower())) if e.folder)
    return out


def name_of(path):
    return path.rstrip("\\").rsplit("\\", 1)[-1]
