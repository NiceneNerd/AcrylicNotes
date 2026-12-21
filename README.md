# Acrylic Notes

*A lightweight, Obsidian-compatible Markdown notes app written in Rust.*

## ⚠️🛑🚨 VIBE-CODED SLOP WARNING 🚨🛑⚠️

This software is **almost entirely** produced by LLMs. As I have long said, AI
agents are very curious tools: it's like having a highly talented assistant with
ADD and substance abuse issues. So why do I use them? Well, they can accomplish
quite a bit, even if poorly, and my condition of life no longer permits me quite
so much time for involved programming projects as I once had. In particular, I
have an excellent wife, seven children, several chickens (fewer every week,
though), and an honestly-more-than-full-time job as a humanities teacher at a
classical Christian school. I love this life and render thanks to God for it
daily, but it does put limits on how much code I can crank out.

Thus, clankers to the rescue. They can do an awful lot in the time it would take
for me to research and implement new projects on my own. I can't say the quality
is great (not that the quality of my own work has always been stellar; just look
at [BCML](https://github.com/NiceneNerd/BCML)), but I can say that I usually
know enough about what's going on to make sure it's not a **complete** mess.

Do be suspicious of this work. Feel free to add human review. You don't have to
trust the clankers. My only assurance is that, if I bothered posting a README,
it probably means the output was good enough to satisfy my own daily use.

---

An Obsidian vault is a folder of Markdown notes, attachments, and a small
`.obsidian/` directory. Reading and editing it should leave the files as the
source of truth. Acrylic Notes opens an existing vault in place and renders
Obsidian's Markdown flavor: wikilinks, embeds, callouts, tags, footnotes, YAML
frontmatter, and math. It edits notes through an atomic save path that keeps
untouched bytes intact, and it never writes into `.obsidian/`.

The project has three frontends over one UI-free core and one Markdown
pipeline: a native GUI for Linux and Windows, a read-only web server, and a
small command-line tool for indexing and link lookup.

## Why?

Is there a need for another notes app? Yes, for a narrower job than a full
knowledge base. A vault of plain Markdown files does not need a graph view or
a plugin system to be useful, and Acrylic Notes leaves both out on purpose;
anyone who wants them can open the same vault in Obsidian. The project aims
at the daily loop: open a vault, find a note, edit it, follow a link, preview
the result, and leave the files plain on disk.

The GUI and the web server render from the same Markdown IR, so the web view
does not reimplement Obsidian syntax. The CLI exposes the same index, link
resolver, and backlink lookup to scripts.

- Opens an existing Obsidian vault in place. Notes, attachments, frontmatter,
  and line endings stay on disk as the user wrote them.
- Renders Obsidian Markdown: wikilinks with aliases, headings, and block
  references; embeds with a depth limit and cycle detection; callouts;
  footnotes; inline and nested tags; YAML frontmatter; math; `==highlight==`;
  tasks; tables; and comments. Raw HTML renders as plain text in the GUI.
- Four view modes from the same document: live preview (the default), split,
  source editor with Markdown highlighting, and reading view.
- File tree, tabs, fuzzy quick switcher, backlinks panel, outline, tag list,
  and vault-wide search.
- Daily notes follow the vault's `.obsidian/daily-notes.json` when present.
- Safe saves: write to a temporary file in the same directory, then rename;
  check mtime, size, and hash before saving to catch external edits; and
  leave `.obsidian/` untouched.
- Glass backdrop where the platform supports it. On Linux Wayland, the app
  requests blur through `ext-background-effect-v1` and keeps its surfaces
  translucent; compositors without the protocol show no blur, and X11 gets
  an opaque window. On Windows, it tries Mica (Windows 11, build 22000+),
  then Acrylic, then plain blur, then an opaque window.
- Read-only web server with server-rendered HTML and no JavaScript. It binds
  to `127.0.0.1` by default, requires an auth token by default, confines
  every path to the vault root, and sanitizes raw HTML.
- CLI for `index`, `resolve`, and `backlinks`, read-only over a vault.

## Prerequisites

- For the GUI: Linux or Windows. macOS is untested. On Linux, glass needs a
  Wayland compositor that implements `ext-background-effect-v1`; X11 gets an
  opaque window. On Windows, Mica needs Windows 11 (build 22000+), with
  Acrylic and plain blur as fallbacks.
- Prebuilt releases need no other tools. Build requirements are in
  [Building from Source](#building-from-source).

## Usage

### GUI

Start the app from the workspace:

```sh
cargo run -p acrylic
```

On first launch, enter the path to a vault folder and press **Open vault**.
Later launches reopen the last vault from
`$XDG_CONFIG_HOME/acrylic-notes/settings.json`. Note text keeps its own
reading surface; glass applies to the sidebar, tabs, and dialog chrome.

### Read-only web server

Serve the last-used GUI vault on `127.0.0.1:8177` with a generated token:

```sh
cargo run -p acrylic-web
```

Serve a specific vault on another port:

```sh
cargo run -p acrylic-web -- ~/Notes --port 9000
```

The startup line prints the URL and token
(`http://127.0.0.1:8177/?token=...`). Pass the token as `?token=...` or as an
`Authorization: Bearer ...` header. Other flags:

- `--bind ADDR` sets the listen address (default `127.0.0.1`).
- `--port N` sets the port (default `8177`).
- `--token T` uses a fixed token instead of a generated one.
- `--no-auth` disables auth, and the server refuses it on a non-loopback
  bind; use `--token` to expose the vault on a network.
- `--view-folder PATH` limits the view to one vault-relative folder and its
  subfolders; notes outside it are neither listed nor reachable.

The web server never writes to the vault. The last-used vault comes from the
GUI settings file, with a read-only fallback to the pre-rename
`vault-handoff` directory.

### CLI

`acrylic-cli` is a read-only command-line view of the same vault core:

```sh
# List notes, attachments, and tags.
cargo run -p acrylic-core --bin acrylic-cli -- index /path/to/vault

# Resolve a link target as if it came from a note.
cargo run -p acrylic-core --bin acrylic-cli -- resolve /path/to/vault \
  "notes/Welcome.md" "Getting Started"

# List notes that link to a note.
cargo run -p acrylic-core --bin acrylic-cli -- backlinks /path/to/vault \
  "notes/Getting Started.md"
```

`resolve` prints the resolved vault path and exits `0`, or prints
`unresolved: <target>` and exits `1`. `backlinks` prints `(none)` and exits
`1` when nothing links to the note.

## Building from Source

Each tagged release publishes prebuilt archives for Linux x86_64 and Windows
x86_64 on the
[releases page](https://github.com/NiceneNerd/AcrylicNotes/releases), with
SHA-256 checksums and shell and PowerShell installers. The archives are named
`acrylic` (GUI), `acrylic-web` (web server), and `acrylic-core` (CLI, binary
`acrylic-cli`).

To build from source, you need:

- Rust 1.100 or newer. Every workspace crate uses edition 2021.
- For the GUI: `git` and network access, because `libcosmic` and `iced` come
  from git forks. On Debian and Ubuntu, install `libxkbcommon-dev` (the
  package CI installs) with `sudo apt install libxkbcommon-dev`.
- The UI-free crates, the web server, and the CLI need only Rust. Plain
  `cargo` commands skip the `acrylic` package because it is outside
  `default-members`.

The first GUI build fetches the `libcosmic` and `iced` forks from git and
compiles the toolkit; later GUI builds are incremental.

```sh
# GUI
cargo build --release -p acrylic

# Read-only web server
cargo build --release -p acrylic-web

# CLI
cargo build --release -p acrylic-core --bin acrylic-cli
```

The binaries land in `target/release/` as `acrylic`, `acrylic-web`, and
`acrylic-cli`. Plain `cargo build --release` builds the default members only
(the GUI is outside `default-members`); use `--workspace` to build
everything including the GUI. Windows cross-compilation helpers live in
`xtask`: run `cargo run -p xtask -- help`, or see `AGENTS.md` for the
commands.

## Contributing

File bugs and feature requests on the
[issue tracker](https://github.com/NiceneNerd/AcrylicNotes/issues). Pull
requests are welcome; read [AGENTS.md](AGENTS.md) before changing code, and
check [COMPAT.md](COMPAT.md) for Obsidian behaviors that are confirmed
against the real app versus still assumptions.

Run the checks that CI runs before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace --no-fail-fast
cargo test -p acrylic
```

On Linux, clippy and the GUI tests need `libxkbcommon-dev`. Include the
platform, reproduction steps, and a sample note or fixture when a bug
involves rendering or link resolution.

Source lives at
[AcrylicNotes on GitHub](https://github.com/NiceneNerd/AcrylicNotes).

## License

This software is licensed under the terms of the GNU General Public License,
version 3 or later.
