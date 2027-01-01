# Proposal

## Why

`scripts/package-macos.sh` signs and notarizes the `.dmg`, but the `.app` copied out of it has no ticket of its own, nothing checks the result with Gatekeeper, and a final release without credentials silently ships `-unsigned` disk images.

## What Changes

- Release policy: a final tag `vX.Y.Z` fails each macOS build before compiling when signing credentials are incomplete; release candidates and local builds may still be unsigned.
- Notarization and stapling of the `.app` as well as the `.dmg`.
- The Developer ID G2 intermediate certificate is imported into the temporary keychain.
- Verification after packaging, locally and in CI: signature, hardened runtime, timestamp, Team ID, no entitlements, Gatekeeper's verdict and the stapled tickets.
- Certificate expiry warning (60 days) and failure (expired) when signing, with a rotation guide.
- Docs: Apple setup, renewal and rotation in `docs/release.md`; how users check the signature in `docs/install.md`.

## Capabilities

### New Capabilities

- `macos-signing`: which macOS release artifacts are signed and notarized, and how that is verified.

### Modified Capabilities

None.

## Impact

- `scripts/package-macos.sh`, new `scripts/verify-macos.sh`, `scripts/lib/macos-signing.sh` and `scripts/lib/signing.sh` (the checks of the signing variables, moved from `package.sh`).
- New committed file: `packaging/macos/DeveloperIDG2CA.cer` (public Apple intermediate).
- `.github/workflows/release.yml`, `docs/release.md`, `docs/install.md`.
- Tests: `crates/lurky-app/tests/signing_scripts.rs` runs the bash helpers on Unix.
