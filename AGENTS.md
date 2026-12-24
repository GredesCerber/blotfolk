# Blotfolk («Кляксики»)

A native Windows desktop app in Rust that shows Claude Code subagents as small pixel
creatures living in a world: an office or a D&D guild hall, switched with one button.
It is an add-on to the owner's public Claude Code playbook. Unofficial and independent:
not affiliated with Anthropic.

Current goal, plan, decisions and next steps: [docs/STATUS.md](docs/STATUS.md). Read it first.

## Hard rules

- **Watching is read only.** The app reads `~/.claude/projects` and `~/.claude/sessions/*.json`. It
  never writes there, never changes Claude settings or hooks, never opens the `*.key` files.
- **One file of its own,** only through `crates/app/src/memory.rs`: `%LOCALAPPDATA%\Blotfolk\blotfolk.json`,
  numbers and names of roles, never names of projects or chats. Not with `--demo` or `--home`. A file
  of a later version is never changed, a damaged one is set aside. Any new field, role, world or
  language in it needs a new version: an older exe drops what it does not know.
- **Acting only on a click of the person,** and only through `crates/app/src/open.rs`: the two
  `claude://` forms built there, `https://` pages, files shown in Explorer, `claude attach <id>`
  in a terminal of its own for a background session. Never start, stop or
  approve anything else, never answer a permission request, never loosen a permission mode.
- **No network at all.** No HTTP client, telemetry or update check in the dependency tree.
- **Privacy.** Prompt, command and file texts are never kept in memory after parsing and never
  shown: only project and chat names, role, the short task description, the kind of action, tool
  name, model, times and token counts. The one exception is the last message of an agent or chat:
  read by `crates/claude/src/said.rs` on a click, dropped when the sheet closes, never in pictures.
- **No real data in the repository:** no transcripts, project names, user names or local
  paths in tests, fixtures, screenshots or examples. Everything there is made up.
- **The logic does not know the world on screen.** `guild-core` and `guild-claude` must not
  mention an office or a tavern. Both worlds get the same state and the same geometry.
- Art is our own, made in code. Do not copy the Claude character or its proportions.

## Layout

A Cargo workspace; an arrow means "uses".

```
app (window, panels, demo, replay) -> claude, office, dnd
office, dnd (the two worlds)       -> kit -> core, gfx
claude (transcripts -> events)     -> core
```

| Path | What |
| --- | --- |
| `crates/core/src/event.rs` | The one set of events every source produces |
| `crates/core/src/model.rs` | State built from events: chats, agents, counters, experience |
| `crates/core/src/layout.rs` | Geometry shared by both worlds: floors, stairs, numbered spots |
| `crates/core/src/stage.rs` | Actors: who walks where and why. No drawing, no clock |
| `crates/claude/` | Incremental reader of `~/.claude`; the only place that knows the transcript format |
| `crates/gfx/` | Canvas, own pixel font (`src/font/glyphs.txt`), PNG and GIF output |
| `crates/kit/` | The creatures and their poses, bubbles, scene order, the `World` trait, preview stages |
| `crates/office/`, `crates/dnd/` | The worlds: rooms, outfits, monster, words, panel colours |
| `crates/app/src/app.rs`, `ui/` | State of the window, input, panels; works without a window |
| `crates/app/src/open.rs`, `report.rs` | Everything that leaves the window; the last message made readable |
| `crates/app/src/host.rs` | The window (winit + softbuffer), frame pacing |
| `crates/app/src/memory.rs`, `keeper.rs` | What is remembered between starts; when it is written |
| `crates/app/src/demo/` | The made-up story of `--demo` |
| `docs/STYLE.md` | Style guide for all drawings |

## Build and test

```powershell
pwsh -File scripts/check.ps1     # fmt, clippy, tests; under 2 minutes; the Stop hook runs it
cargo run --release -- --demo    # made-up data
cargo run --release              # this computer's agents
cargo run --release -- --demo --world dnd --shot out.png   # draw to a file, no window
```

- Rust is pinned in `rust-toolchain.toml`. Run cargo from PowerShell on Windows: Git Bash's
  `link` shadows the MSVC linker.
- Full CI: `scripts/ci.sh` (adds `cargo deny check`); GitHub Actions runs it for
  every push to `main` and every pull request.
- Pictures for the README come only from `--demo` with `--shot` / `--gif`.
- After a change of dependencies: `node scripts/licences.mjs` (needs Node), the CI compares.
- **A release** needs the owner's yes each time, it is public. Write `docs/releases/<version>.md`, raise the
  version in `Cargo.toml`, wait for a green CI on `main`, push the tag `v<version>`. GitHub builds the
  exe from the tag and makes a draft; try that very exe, then publish the draft. Never replace files of a
  published release: installers have its checksum.

- Looking at a world while drawing it: `cargo run -p guild-office --example look_office -- <folder>`
  (same for `dnd`); the floor plan: `cargo run -p guild-kit --example plan -- <file.png>`.
- Never judge drawings by the code: render, enlarge and look at the picture.

## Conventions

- The program, its package and the window are called Blotfolk, in Russian «Кляксики». The inner crates keep
  the prefix `guild-`: they are never published. The repository folder on the owner's laptop is
  still `agent-guild`.
- Code, comments, commits in English (Conventional Commits). The interface has Russian and
  English; add both strings when adding UI text.
- The transcript format is internal to Claude Code and may change: parsing is tolerant,
  a missing field means "unknown", a bad line is skipped, nothing panics.
