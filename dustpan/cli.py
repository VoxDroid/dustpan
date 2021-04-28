"""The command line."""
import argparse
import os
import time

from . import paths, places, report
from .disk import Disk
from .examine import Examiner, Find
from .guard import Guard
from .scan import scan


def parser():
    top = argparse.ArgumentParser(prog="dustpan", description="Find what eats a Windows drive, and clean only what you confirm.")
    top.add_argument("path", help="the folder to look in")
    return top


def full(path):
    return paths.tidy(os.path.abspath(path))


def examiner_for(args):
    return Examiner(Disk(), Guard(places.from_system()), time.time())


def look_around(examiner, args):
    """All finds below the folder that was asked for."""
    return [item for item in scan(examiner, full(args.path)) if isinstance(item, Find)]


def do_scan(args):
    examiner = examiner_for(args)
    found = look_around(examiner, args)
    print("\n".join(report.finds(found, examiner.now)) or "Nothing to clean.")
    return 0


def main(argv=None):
    return do_scan(parser().parse_args(argv))
