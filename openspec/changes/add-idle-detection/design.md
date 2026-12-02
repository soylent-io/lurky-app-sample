## Context

OS layer only: no idle policy, prompts or settings in the app.

## Goals / Non-Goals

Goals: idle time and session events on macOS, Windows, Linux; pure mappers unit-tested. Non-goals: an idle policy, UI or settings in the app; notifications.

## Decisions

- **Poll idle time, push session events.** Idle time is a cheap on-demand read; sleep and lock only exist as events.
- **Wayland needs the threshold up front.** `ext-idle-notify-v1` only says "idle after N ms", so `idle_source` takes the threshold and back-dates the idle start by it.
- **Linux fallback chain.** Wayland: ext-idle-notify, Mutter, freedesktop ScreenSaver; X11: XScreenSaver, then the D-Bus ones. The error lists every reason.
- **Windows: hidden top-level window on its own thread.** Message-only windows don't get power broadcasts; the handler lives in that thread's thread-local.
- **One dispatch shape.** Every backend has `idle_source` and `watch_session`; `mod.rs` picks one with `use … as sys`. `FakeIdle` is the public test double.
- **logind filters by our session**, falling back to all sessions when `GetSessionByPID` fails.

## Risks / Trade-offs

- Windows and Linux code isn't compiled here (only the macOS target is installed); CI builds it.
- Linux adds `zbus`, `x11rb` and the Wayland crates; most are already in the lock file through winit and ksni.
- The Linux logind watcher thread ends only with the process, and its match rule takes every logind signal (filtered in `event_for`).
- Errors are `String`s with the OS reason, as in the original; a typed error can come with the first consumer.
