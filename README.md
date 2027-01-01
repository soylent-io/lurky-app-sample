# Lurky - Sample App

A minimal native menu-bar-style desktop app template in Rust and [iced](https://iced.rs) 0.14 (tiny-skia renderer). Start from it when you need a small, always-running desktop app.

- `iced::daemon`: closing the window destroys it, the process keeps running in the tray (without a tray, closing quits); Quit via the tray menu (a button without a tray), Cmd+Q / Ctrl+Q; macOS Dock click reopens the window.
- Tray / menu bar icon with a status icon and menu (Open Lurky, About Lurky, Check for Updates…, Quit); macOS "Menu bar only" mode without a Dock icon. See [docs/menu-bar.md](docs/menu-bar.md).
- Settings in TOML, written atomically; a corrupt file is moved aside and defaults are used.
- Single instance over a local socket: a second launch shows the running instance's window.
- Idle time and sleep / wake / screen lock events (platform layer, not used by the app yet). See [docs/idle-detection.md](docs/idle-detection.md).
- Start at login (macOS LaunchAgent, Windows Run key, Linux XDG autostart).
- System / Light / Dark theme.
- Daily rolling log files, 7 kept.
- `cargo xtask footprint`: binary size, RSS and idle CPU against [footprint targets](footprint-targets.md).
- Updates: a daily check of a signed manifest on GitHub Releases; installs itself on macOS and Windows after a click. See [docs/updates.md](docs/updates.md).
- Installers: `.dmg`, per-user `.msi`, `.deb` and `.rpm`, optionally signed, built by a tag-driven release workflow. See [docs/install.md](docs/install.md) and [docs/release.md](docs/release.md).

## Layout

| Crate | Contents |
|---|---|
| `crates/lurky-core` | settings, directories, launch options, background worker, update manifest and download |
| `crates/lurky-platform` | single instance, start at login, tray icon, idle detection, notifications, installing updates, macOS hooks |
| `crates/lurky-app` | iced app, UI, tray menu and status, theme, logging; binary `lurky` |
| `xtask` | `cargo xtask footprint`, `cargo xtask update-manifest` |

Planning lives in `openspec/` ([OpenSpec](https://github.com/Fission-AI/OpenSpec)): main specs in `openspec/specs/`, shared architecture in `openspec/references/architecture.md`, and the archived change that built this foundation in `openspec/changes/archive/`.

## Prerequisites

Rust 1.100 is pinned in `rust-toolchain.toml`. Install it with [rustup](https://rustup.rs); the pinned toolchain then installs automatically on the first `cargo` command in the repository:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

If another Rust is installed too (Homebrew, MacPorts, a distribution package), `~/.cargo/bin` must come first in `PATH`, e.g. as the last line of `~/.zprofile` or `~/.bashrc`:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

`which cargo` then prints `~/.cargo/bin/cargo`, and `rustup show` in the repository shows the pinned toolchain as active.

Tools used by the checks and CI (see [docs/ci.md](docs/ci.md)):

```bash
cargo install --locked cargo-nextest cargo-deny
```

Optional: [actionlint](https://github.com/rhysd/actionlint) and [ShellCheck](https://www.shellcheck.net) to lint the GitHub workflows and shell scripts (e.g. `brew install actionlint shellcheck`), and the other platforms' targets to run clippy for them from any OS (check only; building and testing needs that OS or CI). Run it in the repository so the targets go to the pinned toolchain:

```bash
rustup target add x86_64-pc-windows-msvc x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin
```

System packages per OS:

- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio Build Tools with the "Desktop development with C++" workload.
- **Linux**: a C toolchain, `pkg-config` and the X11/Wayland development headers, e.g. on Debian/Ubuntu:

  ```bash
  sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev
  ```

  CI installs the full list in `.github/actions/linux-deps/action.yml`.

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

See [docs/footprint.md](docs/footprint.md) for the measured baselines and [docs/ci.md](docs/ci.md) for the CI jobs and their local equivalents.

## License

[MIT](LICENSE)
