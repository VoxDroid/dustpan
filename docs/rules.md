# The rules

`dustpan rules` prints the exact evidence and the source of each rule. This
page says why they are the way they are.

*Safe* means that the tool which made the folder makes it again. *Look first*
means that you probably do not need it, but only you can know.

**Rust `target`** needs `Cargo.toml` next to it and cargo's `.rustc_info.json`
in it. Plenty of folders are called `target`, so the name says little.

**`node_modules`** needs a lock file next to it, because without one an install
may bring other versions back. It also needs the note that npm, Yarn or pnpm
leaves in it. Installed programs that carry their own `node_modules` rarely
have both, and `resources\app` is left alone anyway.

**Python venvs** are *look first*: something may have been installed by hand
that no requirements file mentions.

**.NET `obj`** is offered, **`bin`** is not: programs that run from there often
keep their data next to themselves.

**Unity's `Library`** can be made again, but importing a big project takes
hours. **Unreal's `Intermediate`** is offered, never `Saved`, which has
autosaves in it. **Godot's `.godot`** is left alone because it can hold export
credentials.

**Rust and CMake builds with any name** are recognised by what the tools leave
in them. A CMake folder is only offered when its sources are somewhere else,
and when nothing in it is older than the build.

**Temp files** are offered when nothing in them was written for 7 days, the
limit that Windows' own Disk Cleanup uses. **Crash dumps** must be 7 days old
as well, **installers** in Downloads 90 days.

**uv, pnpm, pip and other caches** are only listed. uv says outright that
nobody else may change its cache, and the pnpm store is shared by all
projects, so dustpan prints their command and leaves the rest to you.
