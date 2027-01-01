# Updates

Lurky looks for a newer version 30 seconds after it starts and then once a day. When there is one, it shows a notification, and **Check for Updates…** in the tray menu becomes **Update to \<version\>…**. Without a tray icon the update window opens instead.

To look yourself: **Check for Updates…** in the tray menu, in the main window, or on macOS in the app menu.

| Button | Does |
|---|---|
| Install and restart | Downloads the update, checks it, replaces Lurky and starts the new version |
| Later | Closes the window; the tray menu still offers the update |
| Skip this version | No more notifications for this version; a check by hand still finds it |
| Open release page (Linux) | Opens the download page |

Closing the window during the download cancels it.

**Check for updates automatically** in the main window (on by default) turns the daily check off. A check downloads two small files from the GitHub release page and sends nothing about you.

## Per system

| System | How |
|---|---|
| macOS | Replaces the app where it is installed. If your user may not change that folder, or another user installed the app, Lurky opens the disk image: quit Lurky and drag the new version onto Applications |
| Windows | Runs the new `.msi` with a progress bar, without administrator rights. If that fails, the old version starts again |
| Linux | Opens the release page: install the new `.deb` or `.rpm` with your package manager, see [Install](install.md#linux-x86_64) |

Updates work for copies installed from a release. A development build or a copy unpacked by other tools reports "Updates are not available".

## Security

Every update is signed with a key that only the maintainer and the release workflow have; its public half is built into the app. Lurky installs nothing with a missing or wrong signature, wherever it was downloaded from. On macOS it also requires the new app to have the same Apple developer signature as the running one.

The address of the releases is the `repository` in the root `Cargo.toml`; a fork changes it and makes its own key. Without a key, builds offer no updates.

Making a signed release: [Release](release.md#update-signing).
