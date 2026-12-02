## Why

With a tray icon, About and Quit in the main window duplicate the tray menu and crowd the window.

## What Changes

- About and Quit buttons in the main window only when there is no tray icon; otherwise they're in the tray menu ("About Lurky…", "Quit").
- Dialogs open over the window through a `modal` helper in `ui`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `app-shell`: where About and Quit are offered.

## Impact

`crates/lurky-app` (`ui/mod.rs`, `app.rs`, `tray.rs`), `docs/menu-bar.md`, README.
