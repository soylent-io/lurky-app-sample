# Proposal

## Why

Every later change needs a running native app to build on: a workspace, a window, settings, logging and a background runtime. Fixing these first, with footprint targets measured from day one, keeps the "small, no webview" goal visible.

## What Changes

- Cargo workspace with the crates from `openspec/references/architecture.md` (`lurky-core`, `lurky-platform`, `lurky-app`) plus `xtask`.
- Pinned toolchain (`rust-toolchain.toml`) and shared lints.
- `lurky-app` binary: iced main window shell (`iced::daemon`) following the OS light/dark theme, and the UI↔core command channel skeleton on iced's tokio executor.
- Closing the main window destroys it; the process keeps running until the user quits.
- Single instance: a second launch focuses the running instance and exits.
- TOML settings in the platform config directory with defaults and recovery from a corrupt file; autostart-at-login toggle; theme setting (`system`/`light`/`dark`) with a picker in the main window.
- `tracing` logging to a rolling file in the platform data directory.
- Footprint targets (binary size, RSS, idle CPU), measured and reported by a tool.

## Capabilities

### New Capabilities

- `app-shell`: application lifecycle — launch, main window open/close, quit, single instance, logging, theme, footprint targets.
- `app-settings`: persisted user settings — location, defaults, corrupt-file recovery, theme, autostart at login.

### Modified Capabilities

None.

## Impact

- New repository content: `Cargo.toml` workspace, `crates/*`, `xtask/`, `rust-toolchain.toml`, `crates/lurky-app/src/ui/`, `footprint-targets.md`, `docs/`.
- Dependencies: `iced` (features `tokio`, `tiny-skia`, no default `wgpu`), `dark-light`, `tokio`, `tracing`, `tracing-subscriber`, `tracing-appender`, `directories`, `serde`, `toml`, `auto-launch`, `interprocess`; `sysinfo` in `xtask`.
