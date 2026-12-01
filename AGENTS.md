# Agent rules

Lurky is a minimal native desktop app template in Rust + iced: `crates/lurky-core` (settings, directories, launch options, worker), `crates/lurky-platform` (single instance, start at login, macOS hooks), `crates/lurky-app` (iced app, UI, theme, logging; binary `lurky`), `xtask` (`cargo xtask footprint`), `docs/` (troubleshooting, footprint). Specs and changes live in `openspec/` (OpenSpec; see `openspec/config.yaml` and `openspec/references/architecture.md`); plan new work as an OpenSpec change (`/opsx:propose`).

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

## Running the app

- Set `LURKY_BACKGROUND=1` when launching the app so windows open without taking focus.
- Open a focused window only when the maintainer must look or act, and say so first.
- Quit every instance you started.
