# The rules

`python -m dustpan rules` prints the exact evidence and the source of each
rule. This page says why they are the way they are.

*Safe* means that the tool which made the folder makes it again. *Look first*
means that you probably do not need it, but only you can know.

## Rust `target`

Needs `Cargo.toml` next to it and cargo's `.rustc_info.json` in it. Plenty of
folders are called `target`, so the name says little.

## `node_modules`

Needs a `package.json` and a lock file next to it, because without a lock file
an install may bring other versions back. It also needs the note that npm, Yarn
or pnpm leaves in it. Programs that ship with their own `node_modules` do not
have all three.

Workspaces put links to your own packages in here. Dustpan does not follow them.

## Python

`__pycache__` may only hold `.pyc` files. The caches of pytest, mypy and tox need a `CACHEDIR.TAG`, a small file that says "this is a cache"
(https://bford.info/cachedir/).

Virtual environments are *look first*: something may have been installed by
hand that no requirements file mentions.

## .NET `obj`, but not `bin`

`obj` needs a project file next to it and `project.assets.json` in it. `bin` is
left alone: programs that run from there often keep their data next to
themselves.

## Maven and Gradle

Maven's `target` needs `pom.xml` and one of the folders Maven's own plugins
write. For Gradle only the project cache `.gradle` is offered. Its `build`
folder has no mark that proves where it came from.

## Next.js, SvelteKit and Dart

`.next`, `.svelte-kit` and `.dart_tool` need the project files next to them and
a file that only their tool writes.

## Unity and Unreal

Unity's `Library` can be made again, but importing a big project takes hours,
so it is *look first*. For Unreal only `Intermediate` is offered, never
`Saved`, which has autosaves in it.

## Folders with any name

Some build folders have a name you gave them. Cargo and CMake leave enough
behind to recognise them anyway. A CMake folder is only offered when its
sources are somewhere else and still exist.

## Known places

- **Temp folder**: things in which nothing was written for 7 days, the limit
  that Windows' own Disk Cleanup uses.
- **Crash dumps**: 7 days old, and really a dump.
- **Old installers**: `.msi` files, and programs with *setup* or *installer* in
  their name, directly in Downloads and unchanged for 90 days.
- **npm and cargo**: the download caches. Both tools say they fetch again what
  is missing.

## Caches that are only shown

`python -m dustpan caches` lists caches that have their own command for this.
The pnpm store is shared by all projects. Dustpan prints the command and leaves the rest to you.
