"""Runs the reference implementation for differential.rs. Reads one JSON job from
standard input; the folder of the reference is the first argument."""
import contextlib
import io
import json
import re
import sys

sys.path.insert(0, sys.argv[1])

from dustpan import ages, cli, paths, pick, sizes, table  # noqa: E402
from dustpan.places import Places  # noqa: E402


def reworded(text):
    """The two places where the port words things differently, on purpose."""
    text = re.sub(r"no a folder (.+?) beside it", r"no folder \1 next to it", text)
    text = re.sub(r"no a folder (.+?) in it", r"no folder \1 in it", text)
    return text.replace(" beside it", " next to it")


def command(home, words):
    local = home + "\\AppData\\Local"
    here = Places(profile=home, local=local, keep={"profile": home, "documents": home + "\\Documents"},
                  data=(home + "\\AppData",), downloads=home + "\\Downloads")
    cli.places.from_system = lambda: here
    out = io.StringIO()
    out.reconfigure = lambda **_: None
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        try:
            code = cli.main(words)
        except SystemExit as stop:
            code = 1
            print(stop.code)
    return [code, reworded(out.getvalue())]


def answer(function, *args):
    try:
        return str(function(*args))
    except ValueError:
        return "refused"


def text(value):
    return [paths.tidy(value), str(paths.odd(value)), str(paths.depth(value)), str(paths.lettered(value)),
            paths.parent(value), paths.name(value), paths.join("C:\\a\\b", value), paths.key(value),
            str(paths.within(value, "D:\\a")), answer(sizes.read, value), answer(ages.read, value),
            answer(pick.pick, value, 9).replace("[", "").replace("]", "").replace(",", ""),
            table.shorten(value, 8)]


job = json.load(sys.stdin)
json.dump({"commands": [command(home, words) for home, words in job["commands"]],
           "texts": [text(value) for value in job["texts"]]}, sys.stdout)
