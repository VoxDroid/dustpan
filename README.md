# Dustpan

Finds what eats a Windows drive, and cleans only what you confirm. This is the
window on top of the command line tool; both use the same engine, and only the
engine decides what may go and removes it.

## Start

It needs Windows 10 or 11 and Python 3.9 or newer. In this folder:

    python -m venv .venv
    .venv\Scripts\python -m pip install .
    .venv\Scripts\python -m dustpan.app

`--demo` works on a made-up computer that exists only in memory. Nothing on the
real disk is read or changed, so it is safe to try everything, also cleaning.

## The window

- **What can go**: Scan looks through your user folder, the temp folder, crash
  dumps, download caches and old installers, or through the one folder you give
  it. Lines appear while it looks.
- The list is in two parts. **Safe to clean** is what the tool that made it
  makes again. **Look first** is what only you know about.
- The column at the left is a core sample: every thing is a layer as thick as
  it is big, with a rock pattern for its kind and a ribbon that leads to its
  line.
- The panel at the right shows what lies in and around the current thing, which
  names told Dustpan what it is, what was checked and how to get it back.
- Space puts a thing in the pan at the bottom. **Review before it goes** shows
  what goes where; things can still be taken out there. They go to the Recycle
  Bin. Deleting for good is only offered for safe things and asks a second time.
- **What fills the drive** adds up the whole drive, also what Dustpan never
  cleans, and goes down folder by folder. The free part is in the core as well.
  A folder with things that can go says how much, and is drawn as that kind
  when it is most of it.
- The button at the top right follows Windows, or stays light or dark.

## Keys

| Key | Does |
| --- | --- |
| F5 | scan, or add the drive up again |
| Space | put the line in the pan or take it out |
| Ctrl+A | the same for everything safe |
| Enter | open a folder of the drive, else to the details |
| Backspace, Alt+Up | one folder up |
| Ctrl+Enter | review |
| Ctrl+F | filter |
| Ctrl+L | to the folder field |
| Ctrl+1, Ctrl+2 | the two views |
| Esc | one step back |

## What it will not do

It does not clean with administrator rights, on sticks or network drives, or
anything the engine refuses. [docs/safety.md](docs/safety.md) has all the
checks and [docs/rules.md](docs/rules.md) says why the rules are as they are.
Everything that was cleaned is listed in
`%LOCALAPPDATA%\dustpan\history.jsonl`.

The command line is still there: `python -m dustpan scan`.

## Pictures

    python -m dustpan.app --shot drive.png --state drive --dark --scale 1.5

States: start, scanning, results, details, picked, review, done, empty, error,
drive.

## Tests

    .venv\Scripts\python -m pip install .[test]
    .venv\Scripts\python -m pytest

The window tests run without a screen. The few engine tests that use the real
Recycle Bin only run when `DUSTPAN_TEST_RECYCLE` is set.

## License

MIT, see [LICENSE](LICENSE). PyQt6 itself is under the GPL v3 or a commercial
license; that applies when the window is passed on together with it.
