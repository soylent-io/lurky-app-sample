# Install

Downloads are on the Releases page of the repository. File names follow `lurky_<version>_<os>_<arch>[-unsigned].<ext>`. An `-unsigned` file was built without code-signing credentials: it works, but the OS warns before the first launch (see below).

To check a download, put it next to `SHA256SUMS` from the same release:

```bash
sha256sum -c SHA256SUMS --ignore-missing
```

On macOS use `shasum -a 256 -c SHA256SUMS --ignore-missing`. On Windows, compare the output of `Get-FileHash <file>` with the line in `SHA256SUMS`.

Settings and logs live in your user data folders and are kept on uninstall (see [troubleshooting](troubleshooting.md)).

## macOS (12 or later)

1. Download `lurky_<version>_macos_arm64.dmg` (Apple silicon) or `…_macos_x86_64.dmg` (Intel).
2. Open the `.dmg` and drag **Lurky - Sample App** onto **Applications**.
3. Start it from Applications or Launchpad. From then on it [updates itself](updates.md).

**Unsigned build (`-unsigned.dmg`, only for release candidates):** macOS blocks the first launch ("cannot be opened because Apple cannot check it for malicious software"). In Finder, right-click (or Control-click) the app in Applications, choose **Open**, then **Open** again. On macOS 15 and later, if there is no Open button: try to open the app once, then go to **System Settings → Privacy & Security**, click **Open Anyway** next to the message about Lurky, and confirm. This is needed only once.

**Check the signature (optional):** files without `-unsigned` are signed and notarized by Apple, and so is the app, which also starts offline. In Terminal:

```bash
spctl -a -vv "/Applications/Lurky - Sample App.app"
```

It prints `accepted`, `source=Notarized Developer ID` and, at the end of the `origin` line, the developer's Team ID in brackets. An unsigned build is `rejected`.

```bash
codesign -dv "/Applications/Lurky - Sample App.app"
```

It shows the same Team ID as `TeamIdentifier`; an unsigned build has `Signature=adhoc`. The Team ID is the same in every version.

**Uninstall:** quit the app and move it from Applications to the Trash. Turn off **Start at login** in the app's settings first, or the login item stays behind (see [troubleshooting](troubleshooting.md#start-at-login)).

## Windows (10/11, x64)

1. Download `lurky_<version>_windows_x86_64.msi`.
2. Run it. It installs for your user only, to `%LOCALAPPDATA%\Programs\Lurky`, and needs no administrator rights.
3. Start **Lurky - Sample App** from the Start menu.

Lurky [updates itself](updates.md). A newer `.msi` also replaces the installed version; Installed apps keeps one entry.

**Unsigned build (`-unsigned.msi`):** Microsoft Defender SmartScreen shows "Windows protected your PC". Click **More info**, then **Run anyway**.

**Uninstall:** Settings → Apps → Installed apps → Lurky - Sample App → Uninstall. Turn off **Start at login** in the app's settings first, or the login item stays behind (see [troubleshooting](troubleshooting.md#start-at-login)).

## Linux (x86_64)

Debian 12+, Ubuntu 22.04+ and derivatives:

```bash
sudo apt install ./lurky_<version>_linux_x86_64.deb
```

Fedora 40+ (openSUSE: best effort, package names may differ):

```bash
sudo dnf install ./lurky_<version>_linux_x86_64.rpm
```

The package installs `/usr/bin/lurky`, the desktop entry (**Lurky - Sample App** in the application launcher), icons and AppStream metadata, and pulls in the runtime libraries.

Remove it with `sudo apt remove lurky` or `sudo dnf remove lurky`. Turn off **Start at login** in the app's settings first, or the login item stays behind (see [troubleshooting](troubleshooting.md#start-at-login)).

Lurky tells you about [new versions](updates.md); install them the same way.

Packages are not signed yet; they will be once there is a package repository.
