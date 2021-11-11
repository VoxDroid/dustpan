"""The command line."""
import argparse
import os
import shutil
import sys
import time

from . import __version__, paths, places, report, settings, windows
from . import sizes
from . import ages
from . import biggest
from . import advice
from .measure import measure
from .clean import Cleaner
from .disk import Disk
from .examine import Examiner, Find
from .guard import Guard
from .log import Log
from .pick import pick
from .recycle import recycle
from .remove import remove
from .rules import RULES
from .rules import SAFE
from .scan import scan, scan_homes
from .table import bar
from .table import columns
from .table import shorten


def parser():
    top = argparse.ArgumentParser(prog="dustpan", description="Find what eats a Windows drive, and clean only what you confirm.")
    top.add_argument("--version", action="version", version=__version__)
    commands = top.add_subparsers(dest="command", required=True)

    def add(name, text, run):
        command = commands.add_parser(name, help=text, description=text)
        command.set_defaults(run=run)
        return command

    def looks(command):
        command.add_argument("paths", nargs="*", help="folders to look in; without any, your own folder")
        command.add_argument("--spots", action="store_true",
                             help="also the temp folder, caches, crash dumps and old installers (always on without a path)")
        command.add_argument("--min", type=size, default=sizes.read("1 MB"), metavar="SIZE", help="smallest size to show (1 MB)")
        command.add_argument("--older", type=age, default=0, metavar="AGE", help="only what is unchanged for this long: 30d, 6m, 1y")

    looks(command := add("scan", "Show what could be cleaned. Changes nothing.", do_scan))
    command.add_argument("--json", action="store_true", help="for other programs")
    looks(command := add("clean", "Choose what to clean. Without --apply it only shows the list.", do_clean))
    command.add_argument("--apply", action="store_true", help="really clean, after you choose and confirm")
    command.add_argument("--permanent", action="store_true",
                         help="delete for good instead of recycling; only for what is marked safe")
    command = add("top", "Show what takes the most space in a folder.", do_top)
    command.add_argument("path", nargs="?", default=".")
    command.add_argument("--count", type=int, default=15, help="how many lines (15)")
    add("drives", "Show how full the built-in drives are.", do_drives)
    add("caches", "Show caches that their own tools should empty, and how.", do_caches)
    add("rules", "List what can be cleaned, the evidence it needs and the source.", do_rules)
    command = add("why", "Explain why a folder would or would not be offered.", do_why)
    command.add_argument("path")
    add("history", "List what was cleaned before.", do_history)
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
    here = places.from_system()
    guard = Guard(here, settings.leave_list(here))
    for path in guard.leave:
        if not os.path.exists(paths.wide(path)):
            print(f"leave.txt: there is no {report.visible(path)}.", file=sys.stderr)
    return Examiner(Disk(), guard, time.time(), getattr(args, "older", 0))


def look_around(examiner, args):
    """All finds for the paths that were asked for, biggest first."""
    out = {}
    for root in [full(p) for p in args.paths] or [examiner.guard.places.profile]:
        why = examiner.guard.closed(root)
        if why:
            print(f"Not looking in {report.visible(root)}: {why}.", file=sys.stderr)
            continue
        if not os.path.isdir(paths.wide(root)):
            print(f"There is no folder {report.visible(root)}.", file=sys.stderr)
            continue
        for item in scan(examiner, root, Progress()):
            if isinstance(item, Find):
                out[paths.key(item.path)] = item
    if args.spots or not args.paths:
        for item in scan_homes(examiner):
            if isinstance(item, Find):
                out[paths.key(item.path)] = item
    Progress.clear()
    found = [f for f in out.values() if f.measure.size >= args.min]
    return sorted(found, key=lambda f: (-f.measure.size, f.path.lower()))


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


def do_scan(args):
    examiner = examiner_for(args)
    found = look_around(examiner, args)
    if args.json:
        print(report.as_json(found))
        return 0
    print("\n".join(report.finds(found, examiner.now)) or "Nothing to clean.")
    if found:
        print(f"\n{report.total(found)}. Nothing was changed.")
    return 0


def do_clean(args):
    examiner = examiner_for(args)
    found = look_around(examiner, args)
    print("\n".join(report.finds(found, examiner.now)) or "Nothing to clean.")
    if not found:
        return 0
    if not args.apply:
        print(f"\n{report.total(found)}. This was only a look; add --apply to choose what goes.")
        return 0
    chosen = choose(found, args.permanent)
    if not chosen:
        print("Nothing was changed.")
        return 0
    cleaner = Cleaner(examiner, Log(settings.folder(examiner.guard.places)), recycle, remove)
    results = []
    for find in chosen:
        examiner.guard = Guard(examiner.guard.places, settings.leave_list(examiner.guard.places))
        results.append(cleaner.clean(find, args.permanent))
        print(f"{'done' if results[-1].done else 'LEFT'}  {report.visible(find.path)}  ({results[-1].text})")
    if any(r.text == "recycled" for r in results):
        print("\nThe space of recycled things comes back when you empty the Recycle Bin.")
    return 0 if all(r.done for r in results) else 1


def choose(found, permanent):
    """Ask which ones, show them again, and ask for the word that means yes."""
    if not sys.stdin.isatty() or not sys.stdout.isatty():
        raise SystemExit("Cleaning needs a person at the keyboard.")
    if windows.is_admin():
        raise SystemExit("Please run this without administrator rights. Nothing it cleans needs them.")
    try:
        chosen = [found[n - 1] for n in pick(input("\nWhich numbers? (like 1 3-5, Enter for none) "), len(found))]
    except ValueError as error:
        raise SystemExit(f"{error}. Nothing was changed.") from None
    gone = [f for f in chosen if permanent and f.rule.level == SAFE]
    kept = [f for f in chosen if f not in gone]
    for part, text in ((kept, "This goes to the Recycle Bin:"), (gone, "This is DELETED FOR GOOD:")):
        if part:
            print(f"\n{text}")
            print("\n".join(report.finds(part, time.time())))
    if not chosen:
        return []
    word = f"{'delete' if gone else 'recycle'} {len(chosen)}"
    return chosen if input(f"\n{report.total(chosen)}. Type '{word}' to go on: ").strip().lower() == word else []


def do_top(args):
    disk, root = Disk(), full(args.path)
    found = biggest.folders(disk, root)
    whole = sum(m.size for _, m in found)
    print(f"{report.visible(root)}: {sizes.show(whole)}\n")
    print("\n".join(report.shares([(e.name + ("\\" if e.folder else ""), m.size) for e, m in found[:args.count]], whole)))
    locked = sum(m.locked for _, m in found)
    if locked:
        print(f"\n{locked} folders could not be read and are not counted.")
    files = biggest.files(disk, root, args.count)
    if files:
        print("\nBiggest files:")
        print("\n".join(report.shares(files, whole)))
    return 0


def do_drives(args):
    for root in windows.drives():
        try:
            space = shutil.disk_usage(root)
        except OSError:
            continue
        print(f"{root}  {bar(space.used, space.total, 30)}  {sizes.show(space.free)} free of {sizes.show(space.total)}")
    return 0


def do_caches(args):
    disk = Disk()
    found = [(cache, measure(disk, entry).size) for cache, entry in advice.present(disk, places.from_system())]
    rows = [[sizes.show(size), cache.title, cache.command] for cache, size in sorted(found, key=lambda pair: -pair[1])]
    print("\n".join(columns(rows, right=(0,))) or "None found.")
    if rows:
        print("\nDustpan does not touch these. The command on the right empties each one.")
    return 0


def do_rules(args):
    print("\n".join(report.rules(RULES)))
    return 0


def do_why(args):
    examiner, path = examiner_for(args), full(args.path)
    said = False
    for rule in RULES:
        home = rule.home(examiner.guard.places) if rule.home else ""
        if rule.home:
            there = paths.parent(path) if rule.each else path
            if not home or paths.key(there) != paths.key(home):
                continue
        elif not rule.fits(paths.name(path)):
            continue
        answer = examiner.examine(rule, path)
        if isinstance(answer, Find):
            print(f"{rule.key}: would be offered, {sizes.show(answer.measure.size)}")
            said = True
        elif rule.names or not answer.why.startswith("missing"):
            print(f"{rule.key}: stays, {answer.why}")
            said = True
    if not said:
        print("No rule is about this.")
    return 0


def do_history(args):
    lines = Log(settings.folder(places.from_system())).lines()
    rows = [[line["time"], line["how"], sizes.show(line["size"]), report.visible(line["path"])] for line in lines]
    print("\n".join(columns(rows, right=(2,))) or "Nothing was cleaned yet.")
    return 0


def main(argv=None):
    if sys.platform != "win32":
        raise SystemExit("dustpan only works on Windows.")
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="backslashreplace")
    windows.show_cloud_files()
    args = parser().parse_args(argv)
    try:
        return args.run(args)
    except (KeyboardInterrupt, EOFError) as error:
        print(f"\nStopped. {error}".rstrip(), file=sys.stderr)
        return 130
    except (places.NoPlaces, ValueError, OSError) as error:
        print(f"dustpan: {error}", file=sys.stderr)
        return 1
