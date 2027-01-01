# Architecture

Shared decisions every change builds on. Changes reference this file instead of restating it.

## Stack

| Concern | Choice | Why |
|---|---|---|
| Language | Rust stable (pinned in `rust-toolchain.toml`) | Small native binary, no runtime |
| UI | iced 0.14 (`iced::daemon`, `tiny-skia` software renderer, `tokio` feature) | MIT, Elm architecture (testable `update`), redraws only on change, app runs with zero windows; software renderer avoids GPU driver memory |
| Async | `tokio` via iced's executor | One runtime, no extra thread |
| Config | TOML in the platform config dir (`directories` crate) | Human-readable, non-secret settings |
| Logging | `tracing` + rolling file appender in the platform data dir | Diagnostics without a console |
| Single instance | `interprocess` local socket (Unix domain socket / Windows named pipe) | Forwards activation from a second launch to the running instance |
| HTTP | `reqwest` with rustls and ring (update check and download) | No OpenSSL, no C/CMake toolchain beyond `cc` |
| Updates | Signed manifest on GitHub Releases, `minisign-verify`, own install steps | Trust is a public key in the app; no helper program |
| Start at login | `auto-launch` (LaunchAgent, `HKCU\...\Run`, XDG autostart) | One crate for all three OSes |

Rejected: Tauri/Electron (webview memory), Slint (GPL or attribution-bound royalty-free license), egui (non-native look, per-frame redraw). Accepted iced trade-off: pre-1.0 API churn, handled by pinning versions and upgrading in dedicated changes.

## Workspace layout

```
lurky-app-sample/
├── Cargo.toml                 # workspace
├── crates/
│   ├── lurky-core/            # settings, directories, launch options, background worker, updates
│   ├── lurky-platform/        # single instance, start at login, tray icon, idle detection, notifications, update install, macOS hooks
│   └── lurky-app/             # binary `lurky`: iced UI (src/ui/*.rs), theme, logging, app lifecycle
├── xtask/                     # `cargo xtask footprint`, `update-manifest`
└── docs/                      # troubleshooting, footprint
```

Dependency direction: `lurky-app` → `lurky-core`, `lurky-platform`; `lurky-core` depends on no UI or platform crate.

## Threads

- **Main thread**: iced/winit event loop; `update` and `view` run here (required on macOS for windows and the app menu).
- **Async work**: iced's tokio executor runs the core worker (a long-lived `Subscription` stream) and one-off tasks (`Task::perform`).
- UI → core: `Command` values over a `tokio::sync::mpsc` channel whose sender the core subscription hands to the app on start. Core → UI: `Message::State(AppState)` snapshots from that subscription.
- OS callbacks (single-instance messages, tray icon and menu, macOS Dock reopen) are forwarded into channels consumed by `Subscription`s, becoming ordinary `Message`s.
- The tray icon is created on the main thread (macOS and Windows deliver its events through the event loop). On Linux the KSNI backend (no GTK) runs on its own D-Bus thread.
- Idle time is read on demand (no timer); sleep and lock events come through callbacks: macOS on the main thread, Windows from a hidden window's thread, Linux from a logind (system bus) thread.
- Windows are opened/closed with `window::open`/`window::close`; closing destroys the window and its renderer surface.
- Iced version upgrades (pre-1.0, breaking) are done as dedicated changes, pinned to exact minor versions in the meantime.

## Testing strategy

Unit tests wherever possible; everything below runs in `cargo test` on macOS, Windows and Linux without a display.

| Layer | How it is tested |
|---|---|
| Core logic (settings load/save/recovery, directory resolution, launch options, theme mapping) | Pure functions with table-driven unit tests; injected base directories and env lookups |
| Time-dependent logic | Inject a clock and use `tokio::time::pause()`; no real sleeps in unit tests |
| UI | `update()` unit tests (Elm architecture) and `iced_test` headless view tests |
| Platform adapters (single instance, autostart, macOS hooks) | Thin adapters behind traits; raw OS values go through pure mapper functions that are unit-tested; fakes record calls for app-level tests |
| OS-only behavior (login items across log-out/in, Dock reopen, window focus) | Manual checklist in the PR, always in addition to the unit tests above |
