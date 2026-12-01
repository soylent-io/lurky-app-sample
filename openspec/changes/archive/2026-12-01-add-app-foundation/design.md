# Design

## Context

Greenfield repository. Stack, crate layout and threading model are fixed in `openspec/references/architecture.md`; this change implements the skeleton of that layout. Motivation: see proposal.md.

## Goals / Non-Goals

**Goals:**
- A launchable app on macOS, Windows and Linux that later changes extend without restructuring.
- Footprint targets that can be measured locally and in CI.

**Non-Goals:**
- Tray / menu bar icon.
- Installers and auto-update.

## Decisions

### Window lifecycle: destroy on close, keep process
The app is an `iced::daemon`, which keeps running with zero windows. Closing the main window issues `window::close`, destroying the window and its surface. This releases renderer memory and keeps the "no window open" memory target reachable. Alternative: `hide()` — rejected, keeps GPU/renderer buffers alive.

There is no tray icon to reopen the window from, so a relaunch (single-instance activation) reopens it. On macOS, clicking the Dock icon (`applicationShouldHandleReopen`) also reopens it.

### Style per OS
Use iced's built-in `Light`/`Dark` themes. The theme setting (`system`, `light`, `dark`; default `system`) picks one; with `system` the OS mode is read via `dark-light` off the UI thread when a window opens or gains focus (no timer while no window is open; until the first read, iced follows the system theme itself); spacing and font sizes tuned per OS in one `ui::style` module. Alternative: a fully custom theme per OS — rejected for v1, iced does not imitate native controls anyway.

### Renderer
`tiny-skia` software renderer only (iced built without the `wgpu` feature): no GPU driver memory, works in VMs and remote desktops, enough for small forms and lists. Alternative: `wgpu` — measured in task 4.4; adopted only if tiny-skia misses the frame budget on 4K displays.

### Command channel
Core runs as a `Subscription::run` stream on iced's tokio executor. On start it emits `Message::CoreReady(Sender<Command>)`; afterwards it emits `Message::State(AppState)` snapshots. Commands now: `Ping`, `SaveSettings` (the worker is the only settings writer; changes made before `CoreReady` are sent once it arrives) and `Quit`; later changes add variants. Alternative: a separate OS thread with its own runtime — rejected, a second runtime and a cross-thread bridge for no gain.

### Single instance
A named local socket (`interprocess` crate: Unix domain socket in the runtime dir / Windows named pipe) keyed by app id. First instance listens; a second instance connects, sends `Activate`, exits with code 0. The socket also accepts `CloseWindow`, which `cargo xtask footprint` uses instead of a timer. Stale socket files are removed when connect fails. Alternative: lock file only — rejected, cannot forward the activation.

### Settings
`Settings` struct (serde, all fields `#[serde(default)]`) stored at `<config_dir>/settings.toml` (layout of `directories::ProjectDirs` with qualifier `com`, org `example`, app `lurky`; app id `com.example.lurky`). Unknown keys are ignored. A file that fails to parse is renamed to `settings.toml.corrupt-<timestamp>` and defaults are used; a notice is logged. Writes are atomic (write temp + rename).

### Autostart
`auto-launch` crate: LaunchAgent plist on macOS, `HKCU\...\Run` on Windows, XDG autostart `.desktop` on Linux. The setting is the source of truth; on startup the app reconciles the OS registration with it.

### Logging
`tracing-appender` daily rolling file in `<data_dir>/logs/`, keeping 7 files; level from `RUST_LOG`, default `info`. Secrets are never logged; settings contain no secrets.

### Footprint measurement
`cargo xtask footprint` launches the release binary in background mode, waits 10 s, samples RSS and CPU with `sysinfo`, then closes the window and samples again. The numbers are targets from `footprint-targets.md`, not limits: the tool reports them, warns on a miss and exits 0; nothing fails a test or build. On macOS it also reports `phys_footprint` (`proc_pid_rusage`, Activity Monitor's "Memory"), because macOS RSS is dominated by shared AppKit/system-framework pages.

### Background launch (dev/test)
`LURKY_BACKGROUND=1` opens the main window without taking focus, so measurement and smoke runs don't catch the developer's keystrokes. iced 0.14 does not expose winit's `active` window flag, so on macOS the app records the frontmost app before starting and re-activates it once the window is open. Windows and Linux: not supported (Wayland lets the compositor decide anyway).

## Risks / Trade-offs

- [tiny-skia too slow on very large/HiDPI windows] → windows are small; measured in task 4.4, `wgpu` feature as fallback.
- [iced pre-1.0 API breaks on upgrade] → pin `iced` to one minor version; upgrades are separate changes.
- [Memory varies by GPU driver] → targets measured on reference machines; documented in `docs/footprint.md`.
- [Wayland: window activation from a second instance may be ignored by the compositor] → accepted; window is still created and raised where allowed.

## Open Questions

- None. The app is named "Lurky - Sample App" (short name `lurky`, app id `com.example.lurky`).
