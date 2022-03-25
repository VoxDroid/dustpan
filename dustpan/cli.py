"""The command line."""
import argparse
import os
import sys
import time

from . import __version__, advice, ages, biggest, paths, places, report, sizes, windows
from .clean import Cleaner
from .disk import Disk
from .examine import Examiner, Find
from .guard import Guard
from .log import Log
from .measure import measure
from .pick import pick
from .recycle import recycle
from .remove import remove
from .rules import RULES, SAFE, Look
from .scan import scan, scan_homes
from .table import columns, shorten


def parser():
    top = argparse.ArgumentParser(prog="dustpan", description="Find what eats a Windows drive, and clean only what you confirm.")
    top.add_argument("--version", action="version", version=__version__)
    commands = top.add_subparsers(dest="command", metavar="command")

    def add(name, text, run):
        command = commands.add_parser(name, help=text, description=text)
        command.set_defaults(run=run)
        return command

    def looks(command):
        command.add_argument("paths", nargs="*", help="folders to look in; without any, your own folder with its temp files, caches and downloads")
        command.add_argument("--min", type=size, default=sizes.read("10 MB"), metavar="SIZE", help="smallest size to show (10 MB)")
        command.add_argument("--older", type=age, default=0, metavar="AGE", help="only what is unchanged for this long: 30d, 6m, 1y")
        command.add_argument("--each", action="store_true", help="do not take small things of one kind together")

    looks(add("scan", "Show what could be cleaned. Changes nothing.", do_scan))
    looks(command := add("clean", "Show the same list, let you choose from it, and clean that.", do_clean))
    command.add_argument("--permanent", action="store_true",
                         help="delete for good instead of recycling; only for what is marked safe")
    command = add("top", "Show what takes the most space in a folder.", do_top)
    command.add_argument("path", nargs="?", default=".")
    command.add_argument("--min", type=size, metavar="SIZE", help="smallest size to show (a fiftieth of the whole)")
    add("rules", "List what can be cleaned, the evidence it needs and the source.", do_rules)
    command = add("why", "Explain why a folder would or would not be offered.", do_why)
    command.add_argument("path")
    return top


def size(text):
    try:
        return sizes.read(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(error) from None


def age(text):
    try:
        return ages.read(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(error) from None


def full(path):
    return paths.tidy(os.path.realpath(path))


def examiner_for(args):
    return Examiner(Disk(), Guard(places.from_system()), time.time(), getattr(args, "older", 0))


def look_around(examiner, args):
    """(rows to show, how many smaller ones are hidden, the folder all paths are in)"""
    roots = []
    for root in map(full, args.paths or [examiner.guard.places.profile]):
        why = examiner.guard.closed(root)
        if why:
            raise SystemExit(f"Not looking in {report.visible(root)}: {why}.")
        if not os.path.isdir(paths.wide(root)):
            raise SystemExit(f"There is no folder {report.visible(root)}.")
        roots.append(root)
    found = {}
    for root in roots:
        for item in scan(examiner, root, Progress()):
            found[paths.key(item.path)] = item
    if not args.paths:
        for item in scan_homes(examiner, Progress()):
            found[paths.key(item.path)] = item
    Progress.clear()
    rows = report.rows([item for item in found.values() if isinstance(item, Find)], args.each)
    big = [row for row in rows if row.size >= args.min]
    return big, rows, roots[0] if len(roots) == 1 else ""


def show(examiner, rows, everything, base):
    """Print the list and what is not in it."""
    if base:
        print(f"In {report.visible(base)}:\n")
    print("\n".join(report.table(rows, examiner.now, base)) or "Nothing to clean.")
    hidden = [row for row in everything if row not in rows]
    if hidden:
        print(f"\n{len(hidden)} smaller ({report.total(hidden)}) not shown; --min 0 shows them.")


class Progress:
    """Shows on a terminal which folder is being read."""
    last = 0.0

    def __call__(self, folder):
        now = time.monotonic()
        if sys.stderr.isatty() and now - Progress.last > 0.2:
            Progress.last = now
            print("\r" + shorten(report.visible(folder), 70).ljust(75), end="", file=sys.stderr, flush=True)

    @staticmethod
    def clear():
        if sys.stderr.isatty():
            print("\r" + " " * 76 + "\r", end="", file=sys.stderr, flush=True)


def show_caches(examiner, least):
    """Caches that dustpan leaves to their own tool."""
    found = []
    for cache, entry in advice.present(examiner.disk, examiner.guard.places):
        Progress()(entry.path)
        found.append((measure(examiner.disk, entry).size, cache))
    Progress.clear()
    cells = [[sizes.show(size), cache.title, cache.command] for size, cache in sorted(found, key=lambda pair: -pair[0]) if size >= least]
    if cells:
        print("\nNot cleaned by dustpan, these commands do it:")
        print("\n".join("    " + line for line in columns(cells, right=(0,))))


def do_scan(args):
    examiner = examiner_for(args)
    rows, everything, base = look_around(examiner, args)
    show(examiner, rows, everything, base)
    if not args.paths:
        show_caches(examiner, args.min)
    if rows:
        print(f"\n{report.total(rows)} in all. Nothing was changed; clean lets you choose from this list.")
    return 0


def do_clean(args):
    if not sys.stdin.isatty() or not sys.stdout.isatty():
        raise SystemExit("Cleaning needs a person at the keyboard. Use scan to only look.")
    if windows.is_admin():
        raise SystemExit("Please run this without administrator rights. Nothing it cleans needs them.")
    examiner = examiner_for(args)
    rows, everything, base = look_around(examiner, args)
    show(examiner, rows, everything, base)
    if not rows:
        return 0
    chosen = choose(rows, args.permanent, base)
    if not chosen:
        print("Nothing was changed.")
        return 0
    cleaner = Cleaner(examiner, Log(paths.join(examiner.guard.places.local, "dustpan")), recycle, remove)
    left = bin_used = 0
    for row in chosen:
        results = cleaner.clean(row.finds, args.permanent, Progress())
        Progress.clear()
        failed = [(find, result) for find, result in zip(row.finds, results) if not result.done]
        left += len(failed)
        bin_used += any(result.text == "recycled" for result in results)
        word = "done" if not failed else "part" if len(failed) < len(row.finds) else "left"
        print(f"{word}  {row.where(base)}" + (f", {len(failed):,} of them stayed" if word == "part" else ""))
        moved = [pair for pair in failed if "it is now" in pair[1].text]     # these must not be missed
        rest = [pair for pair in failed if pair not in moved]
        for find, result in moved + rest[:5]:
            print(f"      {report.short(find.path, base)}: {result.text}")
        if len(rest) > 5:
            print(f"      and {len(rest) - 5:,} more, see {report.visible(cleaner.log.path)}")
    if bin_used:
        print("\nThe space of recycled things comes back when you empty the Recycle Bin.")
    return 1 if left else 0


def choose(rows, permanent, base):
    """Ask which ones, show them again, and ask for the word that means yes."""
    try:
        chosen = [rows[n - 1] for n in pick(input("\nWhich numbers? (like 1 3-5, Enter for none) "), len(rows))]
    except ValueError as error:
        raise SystemExit(f"{error}. Nothing was changed.") from None
    gone = [row for row in chosen if permanent and row.rule.level == SAFE]
    kept = [row for row in chosen if row not in gone]
    for part, text in ((kept, "This goes to the Recycle Bin:"), (gone, "This is DELETED FOR GOOD:")):
        if part:
            print(f"\n{text}")
            print("\n".join(report.chosen(part, base)))
    if not chosen:
        return []
    word = f"{'delete' if gone else 'recycle'} {sum(len(row.finds) for row in chosen)}"
    return chosen if input(f"\n{report.total(chosen)} in all. Type '{word}', the number of things, to go on: ").strip().lower() == word else []


def do_top(args):
    root = full(args.path)
    whole = biggest.tree(Disk(), root, Progress())
    Progress.clear()
    least = args.min if args.min is not None else max(whole.size // 50, 1)
    cells = [[sizes.show(whole.size), report.visible(root)]]
    cells += [[sizes.show(size), "  " * (level + 1) + report.visible(name) + ("\\" if folder else "")]
             for level, name, size, folder in biggest.lines(whole, least)]
    print("\n".join(columns(cells, right=(0,))))
    print(f"\nEverything of at least {sizes.show(least)}.")
    if whole.locked:
        print(f"{whole.locked} folders could not be read and are not counted.")
    return 0


def do_rules(args):
    print("\n".join(report.rules(RULES)))
    return 0


def do_why(args):
    examiner, path = examiner_for(args), full(args.path)
    homes = [(rule, rule.home(examiner.guard.places)) for rule in RULES if rule.home]
    fitting = [rule for rule, home in homes if home and paths.key(paths.parent(path) if rule.each else path) == paths.key(home)]
    never = "" if fitting else examiner.guard.closed(path)
    if never:
        print(f"It stays: {never}.")
        for cache in advice.CACHES:
            if paths.within(path, cache.path(examiner.guard.places)):
                print(f"{cache.title} empties it with: {cache.command}")
        return 0
    if not os.path.lexists(paths.wide(path)):
        raise SystemExit(f"There is nothing at {report.visible(path)}.")
    look = Look(examiner.disk, path)
    for rule in RULES:
        # A rule without a name has an opinion only when its evidence is there.
        if not rule.home and (rule.fits(paths.name(path)) if rule.names else os.path.isdir(paths.wide(path)) and rule.seen(look)):
            fitting.append(rule)
    answers = [examiner.examine(rule, path) for rule in fitting]
    for answer in answers:
        if isinstance(answer, Find):
            print(f"It may go: {answer.rule.title}, {sizes.show(answer.measure.size)}. To get it back: {answer.rule.rebuild}.")
            return 0
    for left in answers:
        print(f"It stays: {left.why} ({left.rule.title}).")
    if not answers:
        never = examiner.guard.refuse(path) or examiner.guard.linked(examiner.disk, path)
        print(f"It stays: {never or 'dustpan does not know what this is'}.")
    return 0


def main(argv=None):
    if sys.platform != "win32":
        raise SystemExit("dustpan only works on Windows.")
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="backslashreplace")
    windows.show_cloud_files()
    args = parser().parse_args(argv)
    if not args.command:
        parser().print_help()
        return 0
    try:
        return args.run(args)
    except (KeyboardInterrupt, EOFError) as error:
        print(f"\nStopped. {error}".rstrip(), file=sys.stderr)
        return 130
    except OSError as error:
        where = f": {report.visible(paths.narrow(error.filename))}" if isinstance(error.filename, str) else ""
        print(f"{error.strerror or error}{where}", file=sys.stderr)
        return 1
    except places.NoPlaces as error:
        print(error, file=sys.stderr)
        return 1
