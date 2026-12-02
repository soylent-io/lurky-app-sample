# Troubleshooting

## Logs

Daily rolling files named `lurky.YYYY-MM-DD.log`; at most 7 are kept.

| OS | Log directory |
|---|---|
| macOS | `~/Library/Application Support/com.example.lurky/logs/` |
| Windows | `%APPDATA%\example\lurky\data\logs\` |
| Linux | `$XDG_DATA_HOME/lurky/logs/` (default `~/.local/share/lurky/logs/`) |

The level defaults to `info`. Override it with `RUST_LOG`, e.g. `RUST_LOG=debug` or `RUST_LOG=info,lurky_app=debug` (`debug` on `lurky_app` logs every UI message). Logs never contain secrets.

## Settings

`settings.toml`, plain TOML, no secrets.

| OS | Settings file |
|---|---|
| macOS | `~/Library/Application Support/com.example.lurky/settings.toml` |
| Windows | `%APPDATA%\example\lurky\config\settings.toml` |
| Linux | `$XDG_CONFIG_HOME/lurky/settings.toml` (default `~/.config/lurky/settings.toml`) |

Missing keys take their defaults and unknown keys are ignored. A file that cannot be parsed is renamed to `settings.toml.corrupt-<Unix seconds>`, the app starts with defaults and logs a warning. Delete the settings file to reset everything.

## Start at login

The setting is the source of truth: on every start the app re-creates or removes the OS entry to match it.

| OS | Entry |
|---|---|
| macOS | `~/Library/LaunchAgents/com.example.lurky.plist` |
| Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `com.example.lurky` |
| Linux | `~/.config/autostart/com.example.lurky.desktop` |

## Tray icon

The icon sits in the macOS menu bar, the Windows notification area or the Linux status area. Its menu has Open and Quit; on Windows and Linux a left click opens the window.

On Linux the icon uses the StatusNotifierItem D-Bus protocol (KDE, Xfce, most panels). Stock GNOME shows it only with an AppIndicator extension. Without a host the app logs `tray icon unavailable` or shows no icon; launch `lurky` again to open the window.

## Single instance

A second launch hands over to the running instance (which shows its window) and exits. The running instance listens on:

| OS | Socket |
|---|---|
| macOS | `~/Library/Application Support/com.example.lurky/instance.sock` |
| Windows | named pipe `\\.\pipe\com.example.lurky-<user SID>.sock` |
| Linux | `$XDG_RUNTIME_DIR/com.example.lurky.sock`; without `XDG_RUNTIME_DIR` (e.g. some `ssh`/`su` sessions) `~/.local/share/lurky/instance.sock`, so such a session does not see an instance running in the desktop session |

A socket file left behind by a crash is detected and replaced on the next start.

On Windows, pipe names are machine-wide. If the pipe belongs to a process of another user, the app ignores it and starts without the single-instance check; the log then contains `single-instance check failed, continuing` with `instance pipe belongs to another user`.

## Development environment variables

For tests and measurements only.

| Variable | Effect |
|---|---|
| `LURKY_PROFILE_DIR=<dir>` | Keeps settings (`<dir>/config`), logs (`<dir>/data/logs`) and the single-instance socket (`<dir>/instance.sock`; a pipe named after the dir on Windows) inside `<dir>`, and leaves OS login items untouched. Lets a test instance run next to your real one; it shows its own tray icon. |
| `LURKY_BACKGROUND=1` | Opens the main window without taking focus: on macOS the app hands focus back to the previously active app once the window is shown. Not supported on Windows and Linux (iced does not expose winit's `active` flag; on Wayland the compositor decides anyway). |

`cargo xtask footprint` sets both; the integration tests use `LURKY_PROFILE_DIR`. A running instance also accepts `close-window` on its socket (Unix: `echo close-window | nc -U <socket>`), which `cargo xtask footprint` uses to close the window.
