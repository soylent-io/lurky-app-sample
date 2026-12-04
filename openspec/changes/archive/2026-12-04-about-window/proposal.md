## Why

About shown over the main window brings that window up just to show the version, and blocks it meanwhile. "Open window" is also the main action but sits below the status line.

## What Changes

- Tray menu: "Open Lurky" first, then the status line, "About Lurky" (no "…") and Quit.
- About opens its own small "About Lurky" window with a Close button; the main window stays as it is.
- The app tracks windows by kind (`WindowKind`: main, About), so templates can add more.

## Capabilities

### New Capabilities

### Modified Capabilities
- `app-shell`: tray menu items and About window.

## Impact

`crates/lurky-app` (`app.rs`, `tray.rs`, `ui/`, `lib.rs`), `docs/menu-bar.md`, README.
