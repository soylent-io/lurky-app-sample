## Why

Always-running desktop apps often need to know when the user is away: no input for a while, the computer sleeping, or the screen locking. Lurky has no such building block yet.

## What Changes

- New `lurky_platform::idle`: `IdleSource` (time since the last keyboard or pointer input) and `watch_session` (sleep, wake, lock, unlock callbacks); no idle policy in the app.
- Linux: Wayland `ext-idle-notify-v1`, X11 XScreenSaver and D-Bus fallbacks; logind for sleep and lock.
- New `docs/idle-detection.md`. The app doesn't use the module yet.

## Capabilities

### New Capabilities
- `idle-detection`: idle time and sleep / wake / lock / unlock events from the OS.

### Modified Capabilities

## Impact

- `crates/lurky-platform`: new `idle` module; deps `block2` and more `objc2-foundation` features (macOS), more `windows-sys` features (Windows), `zbus`, `x11rb`, `wayland-client`, `wayland-protocols` (Linux).
- Docs: README, AGENTS.md, `openspec/references/architecture.md`, `docs/idle-detection.md`.
