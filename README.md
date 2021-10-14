# Dustpan

Finds what eats a Windows drive, and cleans only what you confirm.

It looks for things that can be made again, such as Rust `target` folders,
`node_modules` and tool caches, and shows how big they are. It needs Python
3.9 or newer and nothing else.

## Use

    python -m dustpan scan D:\work        what could be cleaned there
    python -m dustpan clean D:\work       the same list, still changes nothing
    python -m dustpan clean D:\work --apply

Only the last one can clean. It shows a numbered list, you type the numbers,
it shows your choice again, and it goes on only when you type the words it
asks for. What you chose goes to the Recycle Bin.

Without a folder it looks through your own user folder, and also at the temp
folder, crash dumps, old installers in Downloads and the npm and cargo caches.

- `--min 100MB` hides everything smaller (1 MB if you say nothing).
- `--older 30d` only shows what has not changed for that long.
- `scan --json` prints the list for other programs.
- `clean --apply --permanent` deletes for good. Only things marked *safe* are
  deleted; what is marked *look first* still goes to the Recycle Bin.

Other commands:

    python -m dustpan top C:\ --count 20  what takes the most space, cleanable or not
    python -m dustpan drives              how full the drives are
    python -m dustpan rules               every rule, its evidence and its source
    python -m dustpan why D:\app\target   why a folder is offered, or is not
    python -m dustpan caches              caches to empty with their own tool
    python -m dustpan history             what was cleaned before

## What it will not do

Dustpan never cleans because of a name alone. A `target` folder without a
`Cargo.toml` next to it stays, and so does anything that git has files of.
Windows, installed programs, OneDrive, application data and your
Documents, Desktop and similar folders themselves are refused. Links and
junctions are never followed. [docs/safety.md](docs/safety.md) has all of it,
[docs/rules.md](docs/rules.md) what each rule is about.

To keep a folder out of it, put an empty file called `.dustpan-keep` in it, or
write its path in `%LOCALAPPDATA%\dustpan\leave.txt`, one on each line.

## Good to know

- Looking through a whole user folder can take some minutes, because every
  size is added up.
- The space comes back when you empty the Recycle Bin, not before.
- Hard links are counted once for every name, so a `node_modules` made by pnpm
  looks bigger than what cleaning it gives back.
- Cleaning does not work with administrator rights, from a script, on USB
  sticks or on network drives. That is on purpose.

## Tests

    python -m unittest

## License

MIT, see [LICENSE](LICENSE).
