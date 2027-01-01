# Release

`.github/workflows/release.yml` builds every installer for a `v<version>` tag and creates a **draft** GitHub Release. Nothing is public until a maintainer publishes the draft.

## Procedure

1. Set the version in the root `Cargo.toml` (`[workspace.package] version`), run `cargo check` so `Cargo.lock` follows, and merge that to `main`. A version is `X.Y.Z` or, for a release candidate, `X.Y.Z-rcN` (e.g. `0.2.0-rc1`).
2. Tag the merge commit and push the tag (needs push rights):
   ```bash
   git tag v<version> && git push origin v<version>
   ```
3. The workflow runs:
   - `verify-version`: the tag must equal `v` + the app version (`scripts/check-version-tag.sh`), and the [update key](#update-signing) must have its secret, otherwise nothing is built.
   - `build`: GitHub-hosted runners build `lurky_<version>_macos_arm64.dmg`, `…_macos_x86_64.dmg`, `…_windows_x86_64.msi`, `…_linux_x86_64.deb` and `…_linux_x86_64.rpm` (`-unsigned` added where signing credentials are missing; see [Signing settings](#signing-settings)). Both `.dmg` files are built on Apple Silicon (`macos-latest`), x86_64 cross-compiled; `package-macos.sh` checks the binary's architecture, and `scripts/verify-macos.sh` checks the signatures, notarization and stapled tickets and writes them to the job summary.
   - `publish`: signs the installers for the app's updater (`latest.json` and `latest.json.minisig`), writes `SHA256SUMS`, checks it, and creates the draft release with generated notes. It runs only when every build succeeded.
   - Release candidates: the draft is marked **pre-release**. The macOS bundle and the MSI carry `X.Y.Z` (they accept only numbers), so the final `X.Y.Z` MSI installs over the candidate (and, the other way round, a candidate MSI also installs over the final without a downgrade warning); `.deb` and `.rpm` use `X.Y.Z~rcN`, which sorts before `X.Y.Z`. File names keep `X.Y.Z-rcN`.
4. Open the draft under Releases, check the assets and notes, and click **Publish**. Installed apps find a final release from then on; they ignore pre-releases.

A failed run leaves no release. Fix the cause, delete the tag (`git push --delete origin v<version>`, `git tag -d v<version>`) and tag again.

Push the tag with git; don't create the release on GitHub's Releases page. A tag made there also starts the workflow, whose last step then fails because the release already exists.

## Signing settings

A final tag `vX.Y.Z` needs the macOS settings: without them the macOS builds fail before compiling, and no release is created. Otherwise signing is optional: without credentials the workflow still succeeds and produces `-unsigned` installers. Release candidates are signed whenever the credentials exist.

Secrets are GitHub Actions secrets; identifiers (*italic*) are repository variables, since they are useless without the secrets. All names come from `dot.env`.

| Platform | Settings (all needed) | Effect |
|---|---|---|
| macOS | `APPLE_CERTIFICATE_P12`, `APPLE_CERTIFICATE_PASSWORD` (empty if the `.p12` has no password), `APPLE_API_KEY_P8`, *`APPLE_TEAM_ID`*, *`APPLE_API_KEY_ID`*, *`APPLE_API_ISSUER`* | Developer ID signature with hardened runtime, notarization, tickets stapled to the app and the `.dmg` |
| Windows, preferred | `AZURE_CLIENT_SECRET`, *`AZURE_TENANT_ID`*, *`AZURE_CLIENT_ID`*, *`AZURE_TRUSTED_SIGNING_ENDPOINT`*, *`AZURE_TRUSTED_SIGNING_ACCOUNT`*, *`AZURE_CERTIFICATE_PROFILE`* | `lurky.exe` and `.msi` signed with Azure Artifact Signing (formerly Trusted Signing) |
| Windows, fallback | `WINDOWS_PFX_BASE64`, `WINDOWS_PFX_PASSWORD` | Same, with a `.pfx` code-signing certificate |

Fill them in the main clone's `.env` (`cp dot.env .env`) and upload with:

```bash
scripts/push-ci-settings.sh
```

It sets the names in its `SECRETS` list as Actions secrets and those in `VARIABLES` (non-secret settings, read in workflows as `vars.NAME`) as repository variables, deleting a same-named old secret.

Linux packages are not signed.

### macOS signing setup

Once, with the Account Holder's Apple account. The names are those of `dot.env`:

1. Enroll in the [Apple Developer Program](https://developer.apple.com/programs/enroll/) ($99 a year). Users see the developer's name: an individual's own name, or the name of an organization, which has to be a legal entity with a D-U-N-S number.
2. [Membership details](https://developer.apple.com/account#MembershipDetailsCard) shows the Team ID: `APPLE_TEAM_ID`. It is public, part of every signature.
3. Keychain Access → Certificate Assistant → Request a Certificate From a Certificate Authority: save the request to disk. Then [Certificates](https://developer.apple.com/account/resources/certificates/list) → **+** → **Developer ID Application**, with the profile type **G2 Sub-CA**; upload the request, download the certificate and open it.
4. In Keychain Access → login → My Certificates, export the certificate with its private key as `.p12`, with a strong password: `APPLE_CERTIFICATE_P12` is `openssl base64 -A -in cert.p12`, `APPLE_CERTIFICATE_PASSWORD` the password.
5. [App Store Connect](https://appstoreconnect.apple.com/access/integrations/api) → Users and Access → Integrations → App Store Connect API → Team Keys: generate a key with the Developer role. The page shows `APPLE_API_ISSUER` and `APPLE_API_KEY_ID`. The `.p8` file can be downloaded only once: `APPLE_API_KEY_P8` is `openssl base64 -A -in AuthKey_XXXX.p8`.
6. Keep the `.p12`, its password and the `.p8` in a password manager, outside this repository.
7. Add calendar reminders for the yearly membership renewal and for 60 days before the certificate expires (Certificates shows the date).

If the membership lapses, released apps keep working, but nothing new can be signed or notarized. The API key does not expire.

**Replacing the certificate.** Signing warns from 60 days before it expires and fails afterwards. Released apps stay valid, since their signatures have a timestamp. Repeat steps 3, 4 and 6, run `scripts/push-ci-settings.sh` and tag a release candidate. Don't revoke the old certificate unless its private key was stolen: macOS may then refuse the apps already released with it. If the API key leaks, revoke it in App Store Connect and create a new one.

To check a downloaded image (on a Mac): `APPLE_TEAM_ID=<Team ID> scripts/verify-macos.sh <file>.dmg`.

## Update signing

Installed apps take an update only if it is signed with the key whose public half, `packaging/update-signing.pub`, was built into them ([Updates](updates.md)). This is separate from the signatures above. Without that file, builds offer no updates and releases get no `latest.json`.

Make the key once, with minisign 2:

```bash
scripts/gen-update-key.sh
```

It asks for a password, keeps the secret key in `~/.config/lurky-dev/update-key`, writes `packaging/update-signing.pub` (commit it) and uploads the secrets `UPDATE_SIGNING_KEY` and `UPDATE_SIGNING_KEY_PASSWORD` (not set when the password is empty). Keep the secret key file and its password in two safe places outside this repository (a password manager, an offline copy): when the key is lost, every user has to install the next version by hand.

To check a release by hand: `minisign -V -p packaging/update-signing.pub -m latest.json -x latest.json.minisig` (minisign 2; during a [key change](#update-signing) with `update-signing-old.pub`).

**Changing the key**, while you still have the old one:

1. Move the old key folder away and keep the old public key next to the new one: `git mv packaging/update-signing.pub packaging/update-signing-old.pub`. Run `scripts/gen-update-key.sh --no-upload` and commit both files.
2. Make a final release. Its apps accept both keys, but it is still signed with the old one, the only one installed apps know; the workflow sees this from `update-signing-old.pub`.
3. Delete `update-signing-old.pub` and upload the new key and its password as the secrets (`gh secret set UPDATE_SIGNING_KEY < <key file>`, `gh secret set UPDATE_SIGNING_KEY_PASSWORD`). Later releases are signed with the new key and accept only that one. An app that skipped the release of step 2 has to be updated by hand.

If the key is stolen, whoever has it can sign an update that installed apps accept. Make a new key at once, without step 2, and tell users to install the new version by hand.

### Testing an update between release candidates

Start the older candidate with `LURKY_UPDATE_URL` set to the newer one's `latest.json`. It has to be reachable without signing in, so publish the pre-release, or serve its files yourself. On Windows the installer starts the new version, which may then run without `LURKY_UPDATE_URL` and a `LURKY_PROFILE_DIR` you set.

## Building installers locally

The packaging scripts read the same variables from the environment, or else from the main clone's `.env`, so a local build is signed whenever the credentials are there. Certificate passwords are passed to `security`/`signtool` as arguments, visible to other users of the machine while signing runs: sign only on a machine you don't share. Output goes to `dist/`. Build Linux packages with the script, not plain `cargo deb` (it writes the Debian changelog first).

`scripts/dist.sh` builds the release binaries on the Linux build host `acola-builder-linux` through acola (`~/bin/acola`): all four platforms, or the ones given (`scripts/dist.sh windows macos-arm64`). `.acola` keeps `target/` there, and only the binaries come back, to `dist/target/<triple>/release/`. To package one on a Mac: `CARGO_TARGET_DIR=dist/target scripts/package-macos.sh --target aarch64-apple-darwin --no-build`. Linux packages build on the host and land in `dist/`: `~/bin/acola acola-builder-linux -- sh -c '. ~/.acola/env/profile; scripts/package-linux.sh'`.

| OS | Command | Needs |
|---|---|---|
| macOS | `scripts/package-macos.sh --target aarch64-apple-darwin` (or `x86_64-apple-darwin`) | Xcode command-line tools; `rustup target add` for the other architecture |
| Windows (Git Bash) | `scripts/package-windows.sh --install-wix` (installs the pinned WiX once) | .NET SDK; Windows SDK `signtool` for signing |
| Linux | `scripts/package-linux.sh` | `cargo install --locked cargo-deb@3.8.0 cargo-generate-rpm@0.21.1` (versions as in `release.yml`), `dpkg-dev` |

Icons are generated from `packaging/icons/lurky.svg` and committed; after changing the SVG, run `scripts/render-icons` on macOS (needs `rsvg-convert`).
