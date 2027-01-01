# Agent rules

Lurky is a minimal native desktop app template in Rust + iced: `crates/lurky-core` (settings, directories, launch options, worker, updates), `crates/lurky-platform` (single instance, start at login, tray icon, idle detection, notifications, update install, macOS hooks), `crates/lurky-app` (iced app, UI, theme, logging; binary `lurky`), `xtask` (`cargo xtask footprint`, `update-manifest`), `packaging/` and `scripts/` (installers, icons, release signing), `docs/` (troubleshooting, footprint, CI, menu bar, idle detection, install, updates, release). Specs and changes live in `openspec/` (OpenSpec; see `openspec/config.yaml` and `openspec/references/architecture.md`); plan new work as an OpenSpec change (`/opsx:propose`).

## Workflow per change

1. Implement.
2. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` must pass.
3. Simplify the change's code (reuse, clarity, efficiency); re-run the tests.
4. Review the diff for bugs, fix every real finding, re-run the tests. Repeat until a review finds no new real findings, for at most 5 rounds; if real findings remain after round 5, ask the maintainer whether to run more rounds. A finding already examined and rejected as not real, with the reason recorded in the session report, does not count again.

## Git

- Never push or force-push without the maintainer's explicit approval for that push.
- A commit made with an AI tool ends with an `Assisted-by:` trailer naming it, e.g. `Assisted-by: Claude Opus 5.5`. `Co-Authored-By` is only for a human co-author.

## Testing

- Unit tests wherever possible: keep logic in pure functions or behind traits with fakes (clock, filesystem, process launcher, OS integrations).
- Manual checks only for OS behavior that can't be simulated, and always alongside a unit test.
- Footprint numbers in `footprint-targets.md` are targets, not limits: `cargo xtask footprint` warns, never fails.

### API keys for tests

Secrets live only in `.env` in the **main clone** (git-ignored; template: `dot.env`, copied with `cp dot.env .env`). Worktrees do not copy it: `lurky_core::test_env` (feature `test-support`) finds it via `git rev-parse --path-format=absolute --git-common-dir` (its parent directory is the main clone), falling back to a `.env` in the current worktree. Only API spikes and `#[ignore]`d contract tests use these keys (`cargo test -- --ignored`); `require_env!` skips them with a message naming the missing keys. Never print, log, commit or copy the values.

## Running the app

- Set `LURKY_BACKGROUND=1` when launching the app so windows open without taking focus.
- Open a focused window only when the maintainer must look or act, and say so first.
- Quit every instance you started.
