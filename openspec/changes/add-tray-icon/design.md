# Design

## Context

The app is an `iced::daemon`; OS events (second launch, macOS Dock/Quit) arrive on other threads and reach the app through one futures channel that boot turns into a task stream (see `openspec/references/architecture.md`). iced does not own a tray API, and winit's event loop is the only loop on macOS and Windows.

## Goals / Non-Goals

**Goals:**
- One tray icon with Open / Quit, mapped onto the existing `Activate` / `Quit` messages; no tray-specific lifecycle in `App`.
- Unit-testable mapping logic; OS calls kept in `lurky-platform`.

**Non-Goals:**
- Hiding the Dock icon (accessory activation policy) or Windows taskbar button.
- Dynamic menu content, badges or per-state icons.
- A setting to hide the tray icon.

## Decisions

- **tray-icon + muda** (Tauri's crates). Mature on all three platforms and usable with an event loop we don't own: event handlers are global callbacks, forwarded into the app channel. Alternatives: raw `NSStatusItem` / `Shell_NotifyIcon` / D-Bus code per OS (much more unsafe code to maintain).
- **Linux backend `ksni`** instead of the default GTK AppIndicator: no GTK and no `libappindicator` system packages, and it runs its own D-Bus thread, so no GTK loop next to winit. Trade-off: GNOME needs an AppIndicator/StatusNotifier extension either way.
- **Created in iced's boot, on the main thread.** macOS and Windows require the icon on the thread running the event loop. The `TrayIcon` handle is not `Send`, so it lives in a thread-local in `lurky-platform`; `run()` holds a `RemoveOnDrop` guard that drops it after the event loop ends, because thread-locals are not dropped at process exit and Windows would leave a stale icon until hovered. On macOS a Quit through `applicationShouldTerminate:` exits inside AppKit; the system removes status items with the process.
- **Click behavior per platform.** macOS convention: menu on click. Windows/Linux convention: left click opens the window, right click shows the menu (`menu_on_left_click` false; KSNI reports activation as a left click).
- **Focus on new windows.** winit 0.30 makes a new macOS window key without activating the app, so a window opened from the tray could sit behind the active app. `App` now focuses every newly opened main window (except background launches), which activates the app.
- **Icon drawn in code** (anti-aliased eye in a disc, 36 px at 2x on macOS, 32 px elsewhere): no binary asset and no image decoder in the app. Artwork and brand color live in `lurky-app` (`ui::tray_icon`); `lurky-platform` only decides size, scale and the macOS template flag.

## Risks / Trade-offs

- [Linux build untested on this machine; only the macOS target is installed] → Compile and run on Linux (and Windows) before archiving; tasks 3.x.
- [KSNI setup runs D-Bus calls on the main thread during boot; a stuck session bus delays the first window] → Measure on Linux; if noticeable, build the icon on a spawned thread (KSNI does not need the main thread).
- [Footprint: extra crates and threads] → New baseline in `docs/footprint.md`; targets are warnings only.
- [tray-icon keeps the first click handler (`OnceLock`)] → `install` is documented as call-once.
