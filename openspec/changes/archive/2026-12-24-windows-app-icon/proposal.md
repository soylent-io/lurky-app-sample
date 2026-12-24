## Why

On Windows the app icon shows only in the tray and on the MSI's own shortcut. Shortcuts that point at `lurky.exe` and running windows show the generic icon: the exe has none, winit registers its window class without one, and iced sets at most the small one. The tray menu also separates "Open Lurky" from the status line it belongs with.

## What Changes

- `crates/lurky-app/build.rs` embeds `packaging/icons/lurky.ico` and version info with `winresource` when the target is Windows, cross-builds included (they need `llvm-rc` on the build host).
- Each window gets the 32 px icon at creation, then big and small icons at the window's DPI once open; a DPI change sets them again.
- Tray menu: the status line moves into the first section, under "Open Lurky".

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `app-shell`: adds the Windows icon; "Open Lurky" and the status line form the tray menu's first section.

## Impact

- `crates/lurky-app` (`build.rs`, `Cargo.toml`, `src/app.rs`, `src/tray.rs`, `tests/packaging.rs`), `crates/lurky-platform/src/windows.rs`. The icon has no effect on macOS or Linux builds.
