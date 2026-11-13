# Dustpan

Shows what has settled on a Windows drive, says why it can go, and removes only what you pick.

Builds, packages, caches and old temp files pile up in layers. Dustpan draws them the way a geologist draws a
drill core: every layer is as thick as the thing is big, and every kind has its own rock.

![What can go, with three things picked](docs/picked.png)

## What it does

- **What can go.** Looks through your user folder in a few seconds: Rust, Node, Python, .NET, Maven, CMake, Next.js,
  Unity and Unreal leftovers, download caches, old temp files, crash dumps and installers.
- **Why.** Nothing is offered because of its name. A `target` folder needs a `Cargo.toml` next to it and the note that
  cargo leaves in it, and git must not have files of it. You see the files that prove it.
- **Review.** What you pick is looked at again before anything moves. It goes to the Recycle Bin, unless you decide
  otherwise, and what changed in the meantime stays.
- **What fills the drive.** The whole drive as cores side by side. Coloured veins show how much of each folder can go.

Windows, installed programs, OneDrive, application data and your own Documents, Desktop and so on are refused. Links
are never followed. [docs/safety.md](docs/safety.md) has every check.

## Try it without a risk

    dustpan-app --demo

runs on a made-up computer. Nothing on your disk is read or changed.

## Build

You need Rust, Node with pnpm, and the C++ build tools of Visual Studio.

    pnpm install
    pnpm tauri build

The same engine is also a command line tool: `cargo run -p dustpan-cli --release -- scan`.

    crates/dustpan-core   the engine: rules, guard, scan, cleaning
    crates/dustpan-cli    the command line
    src-tauri             the window's side of the engine
    src                   the window: Svelte 5, one canvas library in src/lib/strata

## Tests

    cargo test --workspace
    pnpm test

## License

MIT, see [LICENSE](LICENSE).
