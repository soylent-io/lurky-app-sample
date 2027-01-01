# Tasks

## 1. Signing

- [x] 1.1 `scripts/lib/signing.sh` and `scripts/lib/macos-signing.sh`, with tests in `crates/lurky-app/tests/signing_scripts.rs`
- [x] 1.2 `package-macos.sh`: `--require-signed`, intermediate certificate, expiry check, notarized and stapled `.app`
- [x] 1.3 `scripts/verify-macos.sh`; checked on an `-unsigned` build
- [x] 1.4 `release.yml`: release gate and verification step

## 2. Docs

- [x] 2.1 Apple setup, renewal, rotation and the release gate in `docs/release.md`; checking the signature in `docs/install.md`

## 3. End to end (maintainer)

- [ ] 3.1 Set up the credentials (`docs/release.md`) and run `scripts/push-ci-settings.sh`
- [ ] 3.2 A release candidate: both `.dmg` files signed, notarized and verified
- [ ] 3.3 On a Mac that never ran the app: copy it from the downloaded `.dmg` and launch it offline
