# Proposal

## Why

A menu-bar app runs for weeks without being reopened, so users rarely notice new versions. An app made from this template needs a way to bring fixes to its users that a compromised download host cannot abuse.

## What Changes

- Update check shortly after startup, every 24 hours while running, and on demand ("Check for Updates…" in the macOS app menu, the tray menu and the main window).
- A signed manifest `latest.json` published with each GitHub Release, listing per-platform artifact URLs, sizes and signatures.
- minisign verification of both the manifest and the downloaded artifact; anything unverified is discarded.
- Per-platform install, after the user confirms:
  - macOS: download the `.dmg`, verify it, replace the `.app` bundle and relaunch.
  - Windows: download the `.msi`, verify it, quit and run `msiexec`, which starts the new version.
  - Linux (`.deb`/`.rpm`): offer the release page; the package manager owns installed files.
- Settings: automatic checks on/off; "Skip this version".
- `release.yml` signs the artifacts and publishes `latest.json`.
- Without `packaging/update-signing.pub` (as now) builds offer no updates.

## Capabilities

### New Capabilities

- `auto-update`: discovering, verifying, offering and installing new application versions on each platform.

### Modified Capabilities

- `app-shell`: the tray menu has an update item; the macOS app menu offers "Check for Updates…".

(`app-settings` gains new keys, but its requirements are unchanged.)

## Impact

- `lurky-core`: `update` module (versions, manifest, verification, download). `lurky-platform`: install kind and install steps per OS, notifications, app menu item. `lurky-app`: update state, window, menu items, settings. `xtask`: `update-manifest`.
- `packaging/windows/main.wxs`: records the install folder, relaunch action.
- `.github/workflows/release.yml`: signs and uploads `latest.json`; new secrets `UPDATE_SIGNING_KEY`, `UPDATE_SIGNING_KEY_PASSWORD`.
- Dependencies: `reqwest`, `rustls`, `serde_json`, `minisign-verify`, `notify-rust` (macOS, Windows), `open`, `rustix` (macOS), `windows-registry` (Windows) in the app; `minisign` in xtask.
