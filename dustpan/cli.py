"""The command line."""
import argparse
import os
import sys
import time

from . import __version__, paths, places, report
from . import sizes
from .disk import Disk
from .examine import Examiner, Find
from .guard import Guard
from .scan import scan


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
        command.add_argument("--min", type=size, default=sizes.read("1 MB"), metavar="SIZE", help="smallest size to show (1 MB)")

    looks(command := add("scan", "Show what could be cleaned. Changes nothing.", do_scan))
    return top


def size(text):
    try:
        return sizes.read(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(error) from None


def full(path):
    return paths.tidy(os.path.abspath(path))


def examiner_for(args):
    return Examiner(Disk(), Guard(places.from_system()), time.time())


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
        for item in scan(examiner, root):
            if isinstance(item, Find):
                out[paths.key(item.path)] = item
    found = [f for f in out.values() if f.measure.size >= args.min]
    return sorted(found, key=lambda f: (-f.measure.size, f.path.lower()))


def do_scan(args):
    examiner = examiner_for(args)
    found = look_around(examiner, args)
    print("\n".join(report.finds(found, examiner.now)) or "Nothing to clean.")
    if found:
        print(f"\n{report.total(found)}. Nothing was changed.")
    return 0


def main(argv=None):
    if sys.platform != "win32":
        raise SystemExit("dustpan only works on Windows.")
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="backslashreplace")
    args = parser().parse_args(argv)
    return args.run(args)
