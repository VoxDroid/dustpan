# Dustpan

Finds what eats a Windows drive, and cleans only what you confirm. This is the
window on top of the command line tool; both use the same engine, and only the
engine decides what may go and removes it.

## Start

It needs Windows and Python 3.9 or newer. In this folder:

    python -m venv .venv
    .venv\Scripts\python -m pip install .
    .venv\Scripts\python -m dustpan.app

`--demo` works on a made-up computer that exists only in memory. Nothing on the
real disk is read or changed, so it is safe to try everything, also cleaning.

## The window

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

## What it will not do

It does not clean with administrator rights, on sticks or network drives, or
anything the engine refuses. [docs/safety.md](docs/safety.md) has all the
checks and [docs/rules.md](docs/rules.md) says why the rules are as they are.
Everything that was cleaned is listed in
`%LOCALAPPDATA%\dustpan\history.jsonl`.

The command line is still there: `python -m dustpan scan`.

## Pictures

    python -m dustpan.app --shot results.png --state results --scale 1.5

States: start, scanning, results, details, picked, review, done, empty, error.

## Tests

    .venv\Scripts\python -m pip install .[test]
    .venv\Scripts\python -m pytest

The window tests run without a screen. The few engine tests that use the real
Recycle Bin only run when `DUSTPAN_TEST_RECYCLE` is set.

## License

MIT, see [LICENSE](LICENSE). PyQt6 itself is under the GPL v3 or a commercial
license; that applies when the window is passed on together with it.
