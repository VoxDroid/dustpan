# Dustpan

Finds what eats a Windows drive, and cleans only what you confirm.

It looks for things that can be made again, such as Rust `target` folders,
`node_modules` and tool caches, and shows how big they are. It needs Python
3.9 or newer and nothing else.

## Use

    python -m dustpan scan                    what could be cleaned; changes nothing
    python -m dustpan clean                   the same list, and you choose from it
    python -m dustpan top D:\                 what takes the most space, cleanable or not
    python -m dustpan why D:\app\target       why a folder may go, or stays
    python -m dustpan rules                   everything it knows, with evidence and source

`scan` and `clean` take folders to look in. Without any they look through your
own user folder, with its temp files, crash dumps, download caches and old
installers. `scan` then also lists caches that have a command of their own,
like `pip cache purge`.

- `--min 100MB` hides everything smaller. The default is 10 MB.
- `--older 30d` only shows what has not changed for that long.
- `--each` gives every small thing a line of its own.

`clean` asks which numbers you want, shows them again, and goes on only when
you type the words it asks for. What you chose goes to the Recycle Bin, so the
space comes back when you empty that. With `--permanent` it is deleted for
good, but only what is listed as safe; the rest still goes to the Recycle Bin.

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

## License

MIT, see [LICENSE](LICENSE).
