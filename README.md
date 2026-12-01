# Lurky - Sample App

A minimal native menu-bar-style desktop app template in Rust and [iced](https://iced.rs) 0.14 (tiny-skia renderer). Start from it when you need a small, always-running desktop app.

- `iced::daemon`: closing the window destroys it, the process keeps running; Quit via button, Cmd+Q / Ctrl+Q; macOS Dock click reopens the window.
- Settings in TOML, written atomically; a corrupt file is moved aside and defaults are used.
- Single instance over a local socket: a second launch shows the running instance's window.
- Start at login (macOS LaunchAgent, Windows Run key, Linux XDG autostart).
- System / Light / Dark theme.
- Daily rolling log files, 7 kept.
- `cargo xtask footprint`: binary size, RSS and idle CPU against [footprint targets](footprint-targets.md).

## Layout

| Crate | Contents |
|---|---|
| `crates/lurky-core` | settings, directories, launch options, background worker |
| `crates/lurky-platform` | single instance, start at login, macOS hooks |
| `crates/lurky-app` | iced app, UI, theme, logging; binary `lurky` |
| `xtask` | `cargo xtask footprint` |

Planning lives in `openspec/` ([OpenSpec](https://github.com/Fission-AI/OpenSpec)): main specs in `openspec/specs/`, shared architecture in `openspec/references/architecture.md`, and the archived change that built this foundation in `openspec/changes/archive/`.

## Prerequisites

Rust 1.100 (pinned in `rust-toolchain.toml`; `rustup` installs it).

- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio Build Tools with the "Desktop development with C++" workload.
- **Linux**: a C toolchain, `pkg-config` and the X11/Wayland development headers, e.g. on Debian/Ubuntu:

  ```bash
  sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev
  ```

## Build and run

```bash
cargo run -p lurky-app
```

```bash
cargo build --release
```

The release binary is `target/release/lurky`. For a throwaway instance next to your real one, set `LURKY_PROFILE_DIR=<dir>`; `LURKY_BACKGROUND=1` opens the window without taking focus (macOS). See [docs/troubleshooting.md](docs/troubleshooting.md) for file locations and env vars.

## Checks

```bash
cargo fmt --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
cargo test --workspace
```

```bash
cargo xtask footprint
```

See [docs/footprint.md](docs/footprint.md) for the measured baselines.

## License

[MIT](LICENSE)
