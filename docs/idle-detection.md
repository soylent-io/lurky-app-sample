# Idle detection

`lurky_platform::idle` reports how long the user has been away from the keyboard and pointer, and when the computer sleeps, wakes, locks or unlocks. The app doesn't use it yet; it's a building block for features such as pausing work while the user is away.

- `idle_source(threshold)` returns an `IdleSource`; `idle_time()` reads the time since the last input on demand. Poll it only while you need it (e.g. every 30 s), so an idle app keeps no timer.
- `watch_session(on_event)` calls back with `SessionEvent::{Sleep, Wake, Lock, Unlock}`. Dropping the returned `SessionWatch` stops the events on macOS and Windows; on Linux they stop with the process. On macOS call it on the main thread (events arrive there); from another thread it fails.
- `FakeIdle` is an `IdleSource` for tests: `set` the idle time it reports.

## Sources

| OS | Idle time | Sleep / wake | Screen lock |
|---|---|---|---|
| macOS | `CGEventSourceSecondsSinceLastEventType` | `NSWorkspace` will-sleep / did-wake | `com.apple.screenIsLocked` / `…Unlocked` |
| Windows | `GetLastInputInfo` | `WM_POWERBROADCAST` | `WM_WTSSESSION_CHANGE` |
| Linux, Wayland | `ext-idle-notify-v1` (KDE Plasma, sway, Hyprland, COSMIC…), then GNOME Mutter `IdleMonitor`, then `org.freedesktop.ScreenSaver` (D-Bus) | logind `PrepareForSleep` | logind session `Lock` / `Unlock` and `LockedHint` |
| Linux, X11 | XScreenSaver extension, then the D-Bus sources above | same | same |

On Wayland the compositor reports idleness only once `threshold` has passed, so idle time reads as zero before that; pass the threshold you will compare against.

When no idle source works (e.g. a Wayland compositor without `ext-idle-notify-v1` and no D-Bus idle interface), `idle_source` returns every source's reason, joined with `; `. Sleep and lock events don't depend on it.
