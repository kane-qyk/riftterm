# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project state

This repo is the scaffolding for **riftterm** — a cross-platform terminal / remote-connection client (product name **NetLite**) built in **Rust** with the **GPUI** GUI framework. Cargo workspace is initialised: root `Cargo.toml` + `Cargo.lock`, `rust-toolchain.toml`, and implemented crates `riftterm-app` (window bootstrap) and `riftterm-terminal` (GPUI-free VT core, unit tested). The full 9-crate layout from the plan (`riftterm-core`, `-ssh`, `-sftp`, `-local`, `-config`, `-platform`, plus `-ui`) is added incrementally by milestone — do not create empty crates up front.

## Build & release

Built with **Cargo**; release artifacts are named `NetLite` (`NetLite.exe` on Windows).

Build-environment notes:
- `~/.cargo/config` points crates.io at an **aliyun mirror**. For commands that need the real index, add `--registry crates-io` (e.g. `cargo search … --registry crates-io`).
- `gpui-kit` resolves to **0.8.1** on the mirror (the index advertises 0.9.0). Pin `gpui-kit = "0.8"`.

- Build (release): `cargo build --release --target <triple>`
- CI matrix (`.github/workflows/release.yml`) builds four targets via `dtolnay/rust-toolchain@stable`:
  - `x86_64-pc-windows-msvc` (Windows, no extra deps)
  - `x86_64-unknown-linux-gnu` — needs `libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev libxkbcommon-x11-dev`
  - `x86_64-apple-darwin` and `aarch64-apple-darwin` — need `brew install openssl`
- Releases trigger on pushed `v*.*.*` tags (manual dispatch also supported). The `release` job creates a GitHub release from commit history and uploads per-platform assets.

## Workspace layout

`[workspace] members` in root `Cargo.toml`. Dependency direction must flow inward: protocol/core crates never depend on UI; terminal core never depends on GPUI.

| Crate | Role | Status |
|-------|------|--------|
| `riftterm-app` | Application shell / window bootstrap (M0 spike live here) | done |
| `riftterm-terminal` | GPUI-free VT100/ANSI terminal core: `Terminal` wraps `vt100`, exposes `Grid`/`GridCell`/`Color` snapshots; unit tested | done |
| `riftterm-ui` | GPUI views. **M3 done**: `TerminalView` renders a `Grid` via a styled run per visible cell (per-cell ANSI fg/bg, wide/CJK, inverse). Needs: shell/sidebar/tabs/sftp/settings views (later) | done |
| `riftterm-core` | Session manager, workspace, events, actions, config | later |
| `riftterm-ssh` | `russh` client, channel, auth, pty, reconnect, forwarding | later |
| `riftterm-sftp` | SFTP client, transfers, transfer queue | later |
| `riftterm-local` | PTY backend trait + Windows ConPTY / Unix PTY | later |
| `riftterm-config` | TOML config model, loader, storage | later |
| `riftterm-platform` | clipboard, keyring, window | later |

Terminal pipeline: host `feed(bytes)` → poll `visible_grid()` each frame → GPUI view maps `Grid` cells to glyphs. `vt100` keeps each character in its own cell (wide/CJK chars span 2 cols, col N is a skipped continuation); blank cells normalise to `" "`.

## GUI conventions

This is a **gpui-kit** application: one dependency, the `gpui-kit` crate. GPUI is `use gpui_kit::*;`; layers are `gpui_kit::component` (styled components), `gpui_kit::base` (unstyled behavior), `gpui_kit::assets` (icons), `gpui_kit::platform`. Bootstrap:

```rust
gpui_kit::application()
    .with_assets(gpui_kit::assets::Assets)
    .run(|cx| {
        gpui_kit::init(cx);                       // first, before anything else
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| AppView::new(window, cx))
        }).expect("failed to open window");
    });
```

Two **normative guides** hold the rules this project assumes — read the guide file itself before any UI/architecture decision, never answer from memory or a similar file:

- **Design Guides** — skill `gpui-kit-design-guides` (`references/design-guides.md`). Read fully before designing/redoing any screen; mandatory Design-review checklist before finishing.
- **Coding Guides** — skill `gpui-kit` (`references/coding-guides.md`). Read before crate layering, state ownership, `RenderOnce` vs `Entity<T>`, `ElementId`, public API, naming, testing.

Coding non-negotiables: **never invent an API** (search current source for the real signature); **one dependency** (`gpui-kit` alone); **framework owns behavior, application owns presentation** (no colors/layout in `gpui-base`, no interaction in app styling); repeated elements need domain-derived `ElementId`s not list indexes; no `pub` fields across the framework seam (builders + readers); spell `Context` out (`cx` is GPUI's). A quick-reference skill (`.claude/skills/gpui-kit/`) catalogs every component and the per-mechanism GPUI reference files.

For UI work, the older `.claude/skills/gpui-event/` (mouse bubbling, `stop_propagation()` inside the listener, overlay/blur-close) and `gpui-scroll/` (scroll needs a *determined* `h()`, `overflow_hidden()` on parent) skills still hold.

Testing: **UI integration testing** renders real components headless via `#[gpui_kit::test]` + `gpui_kit::test` (see `.claude/skills/gpui-kit/references/gpui/test.md`).

## Conventions

- `LICENSE` is Apache-2.0.
- CI release notes strip `build:`/`doc:`-prefixed commit messages.
- Commit/PR attribution lines are mandated in the global CLAUDE.md — include them.
