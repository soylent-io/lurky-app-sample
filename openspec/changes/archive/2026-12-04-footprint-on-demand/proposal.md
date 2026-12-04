## Why

Size checks in CI and release builds were removed (`cargo xtask size-report` is gone); the specs still say the footprint is measured and reported.

## What Changes

- Footprint is measured only on demand with `cargo xtask footprint`; CI and release builds measure no sizes.

## Capabilities

### New Capabilities

### Modified Capabilities
- `app-shell`: footprint measured on demand.

## Impact

`openspec/config.yaml`, `openspec/specs/app-shell/spec.md`.
