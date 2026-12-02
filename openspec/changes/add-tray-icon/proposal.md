# Proposal

## Why

With the main window closed, Lurky has no visible presence: the only ways back are a relaunch or (macOS) the Dock icon. A tray / menu bar icon is the usual home for an always-running utility and was left out of the foundation as a non-goal.

## What Changes

- Tray icon (macOS menu bar, Windows notification area, Linux StatusNotifierItem) with tooltip and a menu: "Open Lurky", separator, "Quit Lurky".
- Open shows and focuses the main window (same path as a second launch); Quit is the same as the Quit button.
- Windows and Linux: left click on the icon opens the window; the menu is on right click. macOS: the menu opens on click.
- A newly opened main window takes focus, so a window opened from the tray on macOS is not left behind the active app.
- Icon drawn in code (eye in a disc); a template image on macOS so it follows the menu bar's light/dark look.

## Capabilities

### New Capabilities

- `app-tray`: tray / menu bar icon, its menu and click behavior.

### Modified Capabilities

None.

## Impact

- New dependency `tray-icon` 0.27 (re-exports `muda` for menus), Linux backend `ksni` (D-Bus, no GTK). Adds `objc2-app-kit` 0.3 next to winit's 0.2 on macOS, and `png`.
- `lurky-platform`: new `tray` module. `lurky-app`: tray wiring in `run()`, icon artwork in `ui::tray_icon`, `ui::NAME`.
- Docs: README, AGENTS.md, `docs/troubleshooting.md`, `docs/footprint.md` (new baseline).
- Architecture: `openspec/references/architecture.md` updated: tray events join the existing OS-event channel; on Linux KSNI adds a D-Bus thread and tray-icon a menu-watcher thread.
