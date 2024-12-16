"""Runs the reference implementation for differential.rs. Reads one JSON job from
standard input; the folder of the reference is the first argument."""
import json
import sys

sys.path.insert(0, sys.argv[1])

from dustpan import paths  # noqa: E402


def text(value):
    return [paths.tidy(value), 
            paths.parent(value), paths.name(value), paths.join("C:\\a\\b", value), paths.key(value)]


job = json.load(sys.stdin)
json.dump({"texts": [text(value) for value in job["texts"]]}, sys.stdout)
