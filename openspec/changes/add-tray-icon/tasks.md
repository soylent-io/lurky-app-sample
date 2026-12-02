# Tasks

## 1. Platform tray (lurky-platform)

- [x] 1.1 Add `tray-icon` 0.27 (`default-features = false`, `ksni`) to the workspace; verify `cargo build --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass on macOS
- [x] 1.2 Add `tray::install` (menu Open / separator / Quit, tooltip, icon, template on macOS, menu on left click only on macOS) and the `RemoveOnDrop` guard; verify unit tests for menu-id mapping and click-to-open rules

## 2. App wiring (lurky-app)

- [x] 2.1 Draw the icon in `ui::tray_icon`; verify the unit test for disc, eye cut-out and pupil pixels
- [x] 2.2 Install the tray in iced's boot and map `TrayEvent` to `Message::Activate` / `Message::Quit`; hold `RemoveOnDrop` in `run()`; verify the mapping unit test and that the app starts without a `tray icon unavailable` warning on macOS
- [x] 2.3 Focus every newly opened main window (not in background launches); verify the updated `App` unit tests
- [x] 2.4 Document the tray in README, AGENTS.md and `docs/troubleshooting.md` (Linux StatusNotifier host note); verify the docs match the behavior

## 3. Platform verification

- [ ] 3.1 Manual (macOS): icon visible in light and dark menu bar; Open with the window closed shows it in front of the active app; Quit exits with code 0
- [ ] 3.2 Manual (Windows): left click opens the window, right click shows the menu, no stale icon after Quit
- [ ] 3.3 Manual (Linux, KDE or GNOME with AppIndicator extension): icon and menu work; startup time with the tray is not noticeably longer; without a host the app still starts
- [ ] 3.4 Run `cargo xtask footprint` on each OS and record the results in `docs/footprint.md`
  - macOS done (5.2 MB, 49.4 / 44.2 MB RSS, 0.01 % CPU); Windows and Linux open.
