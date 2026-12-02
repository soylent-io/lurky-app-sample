## 1. Port

- [x] 1.1 `lurky_platform::idle` with macOS, Windows and Linux backends and their unit tests
- [x] 1.2 Dependencies in `crates/lurky-platform/Cargo.toml`
- [x] 1.3 `docs/idle-detection.md`, README, AGENTS.md, architecture reference

## 2. Verification

- [ ] 2.1 CI builds and tests on Windows and Linux
- [ ] 2.2 Manual check on each OS with a consumer: idle time grows while away; sleep/wake and lock/unlock reach the callback (macOS, Windows, Linux Wayland and X11)
