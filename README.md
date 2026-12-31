<h1 align="center">Dustpan</h1>

<p align="center">Shows what has settled on a Windows drive, says why it can go, and removes only what you pick.</p>

<p align="center">
  <a href="https://github.com/VoxDroid/dustpan/actions/workflows/ci.yml"><img src="https://github.com/VoxDroid/dustpan/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-engine-dea584" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00" alt="Svelte 5">
</p>

![What can go, with what proves it](docs/screenshots/results-dark.png)

Builds, packages, caches and old temp files pile up in layers. Dustpan draws them the way a geologist draws a
drill core: every layer is as thick as the thing is big, and every kind has its own rock.

## Features

- **What can go.** Looks through your user folder: Rust, Node, Python, .NET, Maven, CMake, Next.js, Unity and
  Unreal leftovers, download caches, old temp files, crash dumps and installers.
- **Why.** Nothing is offered because of its name. A `target` folder needs a `Cargo.toml` next to it and the note
  cargo leaves in it, and git must not have files of it. You see the files that prove it.
- **Review.** What you pick is looked at again before anything moves. It goes to the Recycle Bin unless you decide
  otherwise, and what changed in the meantime stays.
- **What fills the drive.** The whole drive as cores side by side. Coloured veins show how much of each folder can go.
- **Keyboard first, light and dark.**
- **Command line.** The same engine as a tool for scripts.

## Screenshots

All of them show the made-up computer of demo mode.

| | |
|---|---|
| ![Start](docs/screenshots/start-dark.png) Start | ![Picked](docs/screenshots/picked-dark.png) Picking |
| ![Review](docs/screenshots/review-dark.png) Review before cleaning | ![Done](docs/screenshots/done-dark.png) What went and what stayed |
| ![Drive](docs/screenshots/drive-dark.png) What fills the drive | ![Drive, light](docs/screenshots/drive-light.png) Light theme |
| ![Results, light](docs/screenshots/results-light.png) Results, light | ![Keys](docs/screenshots/keys-dark.png) Keys |

## Safety

Windows, installed programs, OneDrive, application data and your own Documents, Desktop and so on are refused.
Links and junctions are never followed. [docs/safety.md](docs/safety.md) has every check, and
[docs/rules.md](docs/rules.md) has every rule.

Try it without any risk. This runs on a made-up computer and reads and changes nothing on your disk:

```powershell
dustpan-app --demo
```

## Build from source

You need Rust (stable), Node 24 or newer with pnpm, and the C++ build tools of Visual Studio.

```powershell
pnpm install
pnpm tauri build
```

The installer lands in `target/release/bundle/nsis`. For development, `pnpm tauri dev`.

## Command line

```powershell
cargo run -p dustpan-cli --release -- scan
```

| Command | What it does |
|---|---|
| `scan` | list what can go, without touching anything |
| `clean` | pick, review and remove |
| `top` | show what takes the most space in a folder |
| `rules` | list what can be cleaned, the evidence it needs and the source |
| `why` | explain why a folder would or would not be offered |

Run any of them with `--help` for its options.

## Layout

| Folder | What is in it |
|---|---|
| `crates/dustpan-core` | the engine: rules, guard, scan, cleaning |
| `crates/dustpan-cli` | the command line |
| `src-tauri` | the window's side of the engine |
| `src` | the window (Svelte 5); the drill core drawing is in `src/lib/strata` |

## Tests

```powershell
cargo test --workspace
pnpm test
pnpm coverage
cargo llvm-cov --workspace --summary-only
```

| Coverage | Lines | Functions | Statements or regions | Branches |
|---|---|---|---|---|
| Window (Svelte, TypeScript) | 99.9% | 99.6% | 99.8% | 92.5% |
| Engine, command line, app (Rust) | 94.5% | 93.1% | 94.2% | 87.8% |

What is left is mostly code that only runs against the real thing: the Recycle Bin, Explorer, the console and the
running window. The tests never remove anything outside folders they made themselves.

Dustpan began as a Python command line tool, got a PyQt5 window, moved to PyQt6 and was then rewritten in Rust with
a Tauri window. The history keeps all of it. See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security problems go to [SECURITY.md](SECURITY.md).

## License

MIT, see [LICENSE](LICENSE).
