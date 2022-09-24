# Dustpan

Finds what eats a Windows drive, and cleans only what you confirm.

It looks for big folders that can be made again: Rust builds, `node_modules`,
Python environments, download caches, old temp files and the like.

    > dustpan scan D:\work

    In D:\work:

    Safe to clean, the tool that made it makes it again:
    1   8.4 GB  Rust build    3 days ago    kettle\target
    2   612 MB  npm packages  2 months ago  site\node_modules

    Have a look first, only you know if you need it:
    3   2.1 GB  Python venv   1 year ago    old\plotter\.venv

    2 smaller (9.3 MB) not shown; --min 0 shows them.

    11.1 GB in all. Nothing was changed; clean lets you choose from this list.

## Install

It needs Windows and Python 3.9 or newer. In this folder:

    pip install .

Without installing, use `python -m dustpan` in place of `dustpan`.

## Use

    dustpan scan                  what could be cleaned; changes nothing
    dustpan clean                 the same list, and you choose from it
    dustpan top D:\               what takes the most space, cleanable or not
    dustpan why D:\app\target     why a folder may go, or stays
    dustpan rules                 everything it knows, with evidence and source

`scan` and `clean` take folders to look in. Without any they look through your
own user folder, with its temp files, crash dumps, download caches and old
installers. `scan` then also lists caches that have a command of their own,
like `pip cache purge`.

- `--min 100MB` hides everything smaller. The default is 10 MB.
- `--older 30d` only shows what has not changed for that long.
- `--each` gives every small thing a line of its own. Otherwise small temp files,
  crash dumps and Python caches are taken together.

`clean` asks which numbers you want, shows them again, and goes on only when
you type the words it asks for. What you chose goes to the Recycle Bin, so the
space comes back when you empty that. With `--permanent` it is deleted for
good, but only what is listed as safe; the rest still goes to the Recycle Bin.

## The window

    python -m dustpan.app

`--demo` works on a made-up computer that exists only in memory. Nothing on the
real disk is read or changed, so it is safe to try everything, also cleaning.

- **Look in** is empty at first. Scan then looks through your user folder, the
  temp folder, crash dumps, download caches and old installers. With a folder
  in the field it looks in that one only. Rows appear while it looks.
- The list is in two parts. **Safe to clean** is what the tool that made it
  makes again. **Look first** is what only you know about.
- The column at the left shows every thing as a layer, as thick as it is big.
  The frame shows which part the list is showing; click to scroll there.
- The pane at the right shows what lies in and around the folder, which names
  told Dustpan what it is, what was checked and how to get it back.
- **Review** lists what goes where. Nothing happens before the button there.
  Things go to the Recycle Bin. Deleting for good is only offered for safe
  things and asks a second time.
- Caches with a command of their own are listed with that command. Dustpan
  does not touch them.

## Keys

| Key | Does |
| --- | --- |
| F5 | scan |
| Space | pick or release the row |
| Ctrl+A | pick or release everything safe |
| Enter | to the details |
| Ctrl+Enter | review |
| Ctrl+F | filter |
| Ctrl+L | to the folder field |
| Ctrl+C | copy, in the details and in any text |
| Esc | back: out of the details, clear the filter, stop the scan |

### Pictures

    python -m dustpan.app --shot results.png --state results --scale 1.5

States: start, scanning, results, details, picked, review, done, empty, error.

## What it will not do

A name alone is never enough: a `target` folder without a `Cargo.toml` next to
it stays, and so does anything that git has files of. Windows, installed
programs, OneDrive, application data, and your Documents, Desktop and similar
folders themselves are refused. Links and junctions are never followed.

To keep a folder out of it, put an empty file called `.dustpan-keep` in it.

[docs/safety.md](docs/safety.md) has all the checks, and
[docs/rules.md](docs/rules.md) says why the rules are the way they are.

## Good to know

- Hard links are counted once for every name, so a `node_modules` made by pnpm
  looks bigger than what cleaning it gives back.
- `%LOCALAPPDATA%\dustpan\history.jsonl` lists everything that was cleaned.
- Cleaning does not work with administrator rights, from a script, on USB
  sticks or on network drives. That is on purpose.

## Tests

    python -m unittest

`tests/cases` has small cases in plain text, one on each line: what is on the
disk, and what must be offered. `tests/test_cases.py` explains the words.

The few tests that use the real Recycle Bin take their own things
out again, and only run when `DUSTPAN_TEST_RECYCLE` is set.

The window tests run without a screen and need pytest:

    pip install .[test]
    python -m pytest

## License

MIT, see [LICENSE](LICENSE). PyQt5 itself is under the GPL v3 or a commercial
license; that applies when the window is passed on together with it.
