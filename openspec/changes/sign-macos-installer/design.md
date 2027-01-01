# Design

## Context

`scripts/package-macos.sh` signs when the `APPLE_*` variables are set (environment first, then the main clone's `.env`), in a temporary keychain, and notarizes and staples the `.dmg`. `release.yml` runs it for both architectures. Without credentials it signs ad hoc and adds `-unsigned`.

## Goals / Non-Goals

**Goals:**
- A final release cannot ship an unsigned or un-notarized macOS disk image.
- The app opens without extra Gatekeeper prompts, also offline, from the disk image and after being copied to Applications.
- Every signed artifact is checked in the run that produced it, and only the configured team's signature passes.

**Non-Goals:**
- Mac App Store, App Sandbox, a universal binary, `.pkg` installers.

## Decisions

### Notarize and staple the `.app` and the `.dmg`
With only the `.dmg` stapled, Gatekeeper looks the copied app up online at its first launch, and the updater copies the bundle too. Order: sign the `.app`, notarize a zip of it, staple it, build the `.dmg` from it, sign, notarize and staple that. Two submissions per architecture, 30 minutes at most each.

### Hardened runtime, no entitlements
The app needs no runtime exceptions. Verification asserts that there are no entitlements, so adding one is a deliberate change.

### Intermediate certificate
An exported `.p12` often holds only the leaf certificate. The script imports the Developer ID G2 intermediate (from apple.com/certificateauthority, checked against a pinned SHA-256). The import fails when the `.p12` had it, which is ignored. The keychain is in the search list for the run; deleting it takes it out, also when two builds run at once.

### Team ID
`APPLE_TEAM_ID` is a repository variable (`.env` locally), not a file in the repository. Signing uses only that team's identity, and verification requires it.

### Release gate
`package-macos.sh --require-signed` fails before cargo runs and names the missing variables, never values. `release.yml` adds it for tags without `-`.

### Verification
`scripts/verify-macos.sh` reports every failed check, not only the first. It matches `source=Notarized Developer ID` in `spctl`'s output, not the exit code, which is 0 when assessments are disabled. The parsing is in `scripts/lib/macos-signing.sh` and tested with recorded outputs.

### Certificate expiry
Signatures have a timestamp and stay valid after the certificate expires, so expiry matters only when signing: a warning within 60 days, a failure afterwards. The identity is looked up without `find-identity -v`, which would hide an expired one.

## Risks / Trade-offs

- [Notarization slow or rejected] → timeout and the notary's log in the job output; the draft is created only when every build succeeds.
- [The checks depend on the output of Apple's tools] → a changed format fails the build.
- [Leaked `.p12` or `.p8`] → revoke and replace (`docs/release.md`).
