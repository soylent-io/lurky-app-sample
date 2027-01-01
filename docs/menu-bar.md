# Menu bar and tray

Lurky lives in the macOS menu bar, the Windows notification area and the Linux status area. Closing the main window keeps it running there; **Quit** is in the tray menu (and Cmd-Q / Ctrl+Q while the Lurky window is focused).

## Menu

| Item | Does |
|---|---|
| Open Lurky | Opens or focuses the main window |
| Summary | `Ready`, or `Settings not saved` after a failed save (not clickable) |
| About Lurky | Opens the small About window (version and licenses); the main window stays as it is |
| Check for Updates… | Looks for a newer version; **Update to \<version\>…** once one was found, see [Updates](updates.md) |
| Quit | |

About and Quit are only in the tray menu; without a tray icon (Linux with no tray host) they are at the bottom of the main window.

Clicking the icon: macOS opens the menu on any click. Windows and Linux open the main window on a left (primary) click and the menu on a right click.

## Status

The icon has a red badge (template glyph dot on macOS) while the settings could not be saved; the tooltip says `Lurky - Sample App — Ready` or `… — Settings not saved`. This is a sample: `crates/lurky-app/src/status.rs` derives the status from app state, and the platform layer can also show text next to the icon (macOS title, Linux label on hosts that draw labels).

Icons are committed PNGs in `packaging/icons/tray/` (macOS: black template glyphs, 36 px; Windows and Linux: color, 32 px), rendered by `scripts/render-tray-icons` (needs `rsvg-convert` and `python3`). The tray adds no timers: menu and status change only with app state, and clicks arrive through event handlers.

## macOS: Menu bar only

**Menu bar only** in the main window (on by default): no Dock icon while no Lurky window (main, About or updates) is open. While one is open, Lurky is in the Dock and the app switcher. Turned off, the Dock icon stays while Lurky runs. With the setting on, launching Lurky shows only the menu bar icon; with it off, the main window opens at launch.

## Linux

The tray uses the StatusNotifierItem protocol over D-Bus (`ksni`, no GTK):

- **KDE Plasma**, and most other desktops with a system tray: works out of the box.
- **GNOME**: needs the [AppIndicator and KStatusNotifierItem Support](https://extensions.gnome.org/extension/615/appindicator-support/) extension (preinstalled on Ubuntu as "Ubuntu AppIndicators"). Restart Lurky after enabling it.

Without a tray host at startup, Lurky runs as a normal window app: the main window opens, closing it quits, the log records `running without a tray icon` with the reason "no tray host", and the window shows how to enable a tray.
