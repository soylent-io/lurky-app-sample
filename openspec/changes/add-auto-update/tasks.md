# Tasks

## 1. Signing key and manifest

- [x] 1.1 Embed `packaging/update-signing.pub` through `build.rs`: without the file updates are unavailable, an unreadable file fails the build; fixture signatures of both key types verify
- [x] 1.2 `cargo xtask update-manifest`: find the installers, sign, write and check `latest.json`; unit tests with throwaway keys
- [x] 1.3 `release.yml`: fail early when the key file is there but the secret is not, sign in `publish`, upload the manifest
- [x] 1.4 `scripts/gen-update-key.sh`; key storage, backup and rotation in `docs/release.md`
- [ ] 1.5 Maintainer: generate the key pair, upload the secrets and commit `packaging/update-signing.pub`
- [ ] 1.6 Verify on a pre-release tag that the draft contains a manifest that verifies for every installer

## 2. Check and download

- [x] 2.1 Versions, manifest, signature verification, fetch and download; unit tests with wiremock
- [x] 2.2 Schedule and the settings `auto_update_check` and `skipped_version`; unit tests with paused time
- [x] 2.3 Install kind (macOS bundle, Windows MSI, Linux deb/rpm, development build); unit tests with fakes

## 3. User interaction

- [x] 3.1 "Check for Updates…" in the macOS app menu and the tray menu, notification, update window; `update()` and `iced_test` tests for every state
- [x] 3.2 Automatic-check toggle and "Check for Updates…" in the main window

## 4. Platform install

- [x] 4.1 macOS: mount, copy, check the signature and Team ID, exchange bundles, relaunch, open the dmg when not replaceable; unit tests with a fake host
- [x] 4.2 Windows: start `msiexec` as the last step of quitting; `InstallDir` and the relaunch action in `main.wxs`; unit tests
- [x] 4.3 Linux: offer the release page, never download; unit tests

## 5. Docs

- [x] 5.1 `docs/updates.md`, linked from README; install, menu bar, release and troubleshooting docs updated

## 6. Manual checks between two test releases (maintainer)

- [ ] 6.1 macOS: `/Applications` and `~/Applications`, and as a non-admin user (dmg opens)
- [ ] 6.2 Windows, without admin rights: the new version replaces the old one and starts; a cancelled or failed upgrade leaves the old version installed and starts it again
- [ ] 6.3 Linux: Ubuntu (deb) and Fedora (rpm) offer the release page
