# AGENTS.md — Acrylic Notes

Guidance for coding agents working in this repository. Read this before touching code,
alongside `HANDOFF.md` and `COMPAT.md`.

## 1. Project identity

**Acrylic Notes** is a lightweight, Obsidian-compatible Markdown notes app written in Rust.
It opens an existing Obsidian vault and renders notes, wikilinks, tags, footnotes,
callouts, embeds, etc. Graph view and the plugin system are intentionally not planned
as part of the lightweight goals.

Three layers; only the last depends on a GUI toolkit:

1. `acrylic-core` — scan, watch, index, resolve, frontmatter, atomic writes, CLI.
2. `acrylic-md` — comrak parse + Obsidian extensions → IR (`Doc`/`Block`/`Inline`). The IR
   is the contract between frontends: an IR→HTML renderer (web) and an IR→widgets
   renderer (GUI) both consume `Doc`.
3. Frontends: `acrylic` (libcosmic GUI, built on Linux and Windows) and `acrylic-web`
   (axum, server-rendered HTML, no JS). Glass lives in the small `acrylic-glass` crate
   behind a `Backdrop` trait.

## 2. Repository layout (workspace)

`Cargo.toml` workspace members:

| Member | Purpose |
| --- | --- |
| `crates/acrylic-app` | GUI-free application kernel (state, commands, effects, view models). |
| `crates/acrylic-platform` | Platform service contracts (traits + DTOs). |
| `crates/acrylic-platform-linux` | Linux adapters (xdg-open, Wayland glass probe). |
| `acrylic-glass` | Backdrop trait + per-OS impls. |
| `acrylic-core` | UI-free vault. |
| `acrylic-md` | Markdown pipeline. |
| `acrylic` | libcosmic GUI and main `acrylic` binary (libcosmic from the NiceneNerd fork; Linux and Windows). |
| `acrylic-web` | Read-only web server. |
| `xtask` | Maintenance tasks. |

`default-members` excludes `acrylic` (the GUI; libcosmic and iced come from the
NiceneNerd git forks), so plain `cargo` commands build/test the UI-free layers
only. Use `--workspace` for the whole tree.

Other top-level: `docs/`, `tests/fixtures/` (shared mini-vaults), `feature-split-test/`,
`.cargo/config.toml`, `Cross.toml`, `COMPAT.md`, `HANDOFF.md`.

## 3. Architecture rules (do not violate)

- Files are the source of truth. Never re-serialize what the user did not edit. Keep
  frontmatter bytes verbatim (parse a copy). Preserve line endings (CRLF vs LF). Write
  atomically (temp file in same dir, then rename). Detect external modification before
  save (mtime/size/hash).
- Never write into `.obsidian/`. Read it selectively (attachment folder, link format,
  daily-notes settings). Keep app UI state in the OS config dir.
- Index in memory, rebuilt at startup, kept fresh by a `notify` watcher. No database in v1.
- `acrylic-core` and `acrylic-md` must stay free of GUI dependencies.
- `acrylic-app` must never depend on libcosmic, iced, windows, windows-reactor, HWND/COM
  types, or any frontend message enum.
- Platform services cross `acrylic-platform` traits only: DTOs are plain data, signatures
  are synchronous, every fallible op returns an explicit `Result`.
- Avoid a webview for rendering.

## 4. Build / test / lint commands

Toolchain: Rust 1.100 (no rust-toolchain pin checked in; CI uses `dtolnay/rust-toolchain@stable`).

- Format: `cargo fmt --all -- --check` (CI). libcosmic and iced are git
  dependencies, so `cargo fmt --all` only formats this workspace (keep fork
  edits rustfmt-clean in the forks). The historical gate uses a subset:
  `cargo fmt -p acrylic-glass -p acrylic-core -p acrylic-md -p acrylic -p acrylic-web`.
- Clippy: `cargo clippy --workspace -- -D warnings`
  (cross-target: `cargo clippy --target x86_64-pc-windows-gnu -p acrylic-core -p acrylic-md -p acrylic-app -p acrylic-platform --tests -- -D warnings`).
- Tests (UI-free): `cargo test --workspace --no-fail-fast` (default members exclude `acrylic`).
- Tests including GUI: `cargo test -p acrylic` (needs network/git).
- Windows cross-compile shared crates:
  `cargo check --tests --target x86_64-pc-windows-gnu -p acrylic-core -p acrylic-md -p acrylic-app -p acrylic-platform`.

xtask (`cargo run -p xtask -- <cmd>`):

- `check-shared` / `test-shared` / `test-linux` / `build-linux`
- `test-windows-core [target]`
- `test-windows-native [target]` (real Windows over SSH)

Binaries:

- `cargo run -p acrylic-core --bin acrylic-cli -- index|resolve|backlinks <dir> ...`
- `cargo run -p acrylic-web -- [VAULT_PATH] [--port N] [--bind ADDR] [--token T] [--no-auth]`
- `cargo run -p acrylic` (libcosmic GUI; Linux and Windows)

Windows cross tooling: `cross` (Docker, `:main` windows-gnu image) or local mingw + wine
(`.cargo/config.toml` sets linker/runner). `Cross.toml` pins the windows-gnu image to `:main`.

## 5. Platform notes

- Linux: libcosmic with `wayland` feature; glass via Wayland `ext-background-effect-v1`
  (compositor-dependent; X11 probes Opaque).
- Windows: the same libcosmic app builds with `winit` and `accesskit` dropped;
  Mica/Acrylic via the libcosmic fork's backdrop layer (DWM material + DX12
  DirectComposition transparent surface); requires Windows 11 for glass.
- macOS: untested (no machine/SDK).
- libcosmic comes from the `NiceneNerd/libcosmic` fork, branch `acrylicnotes`
  (upstream `pop-os/libcosmic` master plus the Windows-only backdrop and
  overlay patches). Its iced crates come from `NiceneNerd/iced`, branch
  `acrylicnotes` (upstream `pop-os/iced` master plus the iced_wgpu transparency
  patch). Scheduled sync workflows in both forks merge upstream `master` only
  when the merge is clean and the Linux + Windows build checks pass, then push
  `acrylicnotes`. `Cargo.lock` pins the commits; refresh on purpose with
  `cargo update -p libcosmic -p iced` and re-test.
  Per-target feature selection: `wayland` on Linux, `winit` elsewhere.
- Image decoding: iced is built with `image-without-codecs`; remote images are text
  placeholders; local raster read from disk with a per-path `Handle` cache.
- Key versions: Rust 1.100, comrak 0.59, axum 0.8, nucleo 0.5.

## 6. Testing conventions

- Test-first/evidence-first: every behavior claim needs a test or a command output;
  otherwise label it as an assumption in `COMPAT.md`.
- Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` before reporting done.
- Fixtures in `tests/fixtures/` are golden data: copy to a temp dir before mutating;
  changing a fixture requires updating golden expectations in the same commit with a rationale.
- `acrylic-md/tests/golden/` holds input `.md` → expected `.html` pairs; regenerate with
  `UPDATE_EXPECT=1`.
- The NFD-filename test is `#[cfg_attr(windows, ignore)]` (Wine rejects combining chars).
- Windows builds the same libcosmic GUI; cross-target checks run under `cargo
  xtask test-windows-core`. Real rendering/IME/DPI/packaging verification on
  Windows is user-side only.

## 7. Configuration & paths

- App settings: `$XDG_CONFIG_HOME/acrylic-notes/settings.json` (pretty, atomic tmp+rename,
  corrupt/missing → defaults, unknown keys ignored, per-change load-modify-store).
  The pre-rename `vault-handoff` directory is migrated (copied) on first GUI load;
  `acrylic-web` reads it as a read-only fallback.
- Vault's `.obsidian/daily-notes.json` drives daily notes; `.obsidian/app.json`
  `strictLineBreaks` is honored at render time.
- `last_vault` is restored on startup if the dir exists.
- `acrylic-web` defaults to the GUI's last-used vault.

## 8. Compatibility / behavior reference

- `COMPAT.md` — confirmed Obsidian behaviors vs. assumptions (footnote numbering, tag
  indexing, ambiguous basename resolution, aliases don't resolve links, escaped wikilinks,
  no links in math, raw HTML literal, block refs, tag boundaries, heading anchors,
  math vs currency, sanitization, embed depth 3, etc.).
- `HANDOFF.md` — original architecture decisions, milestones M0–M6, working rules.

## 9. Agent-specific guidance

- Prefer editing shared crates (`acrylic-app`, `acrylic-core`, `acrylic-md`, `acrylic-platform`) so
  both frontends benefit; frontend shells should only orchestrate.
- When adding behavior, add to `acrylic_app` view models/reducer and update the shell.
- Keep the `acrylic-md` IR stable; renderers consume `Doc`.
- Web security: every user-controlled path goes through the single guard (`..`/dotfile
  rejection + canonicalize + must stay in vault root); CSP + `nosniff`; raw HTML through
  ammonia sanitization.
- Link rewriting on rename uses `acrylic-md::link_spans` / `rewrite_link_targets`
  (span-preserving; skips frontmatter, code, math, raw HTML).
- Do not claim native Windows verification via Wine; real-Windows checks are user-side.
- Never modify files in a test vault except through the app's own save path under test.
- When blocked on something only the user can check (real Obsidian behavior, a Windows/macOS
  machine), stop and list the exact question.