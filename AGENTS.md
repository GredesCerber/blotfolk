# agent-guild (working name)

A native Windows desktop app in Rust that shows Claude Code subagents as small pixel
creatures living in a world: an office or a D&D guild hall, switched with one button.
It is an add-on to the owner's public Claude Code playbook. Unofficial and independent:
not affiliated with Anthropic.

Current goal, plan, decisions and next steps: [docs/STATUS.md](docs/STATUS.md). Read it first.

## Hard rules

- **Read only.** The app reads `~/.claude/projects` and `~/.claude/sessions/*.json`. It never
  writes there, never changes Claude settings or hooks, never opens the `*.key` files.
- **No network at all.** No HTTP client, telemetry or update check in the dependency tree.
- **Privacy.** Prompt, reply, command and file texts are never kept in memory after
  parsing and never shown: only role, the short task description, the kind of action,
  model, times and token counts.
- **No real data in the repository:** no transcripts, project names, user names or local
  paths in tests, fixtures, screenshots or examples. Everything there is made up.
- **The logic does not know the world on screen.** `event`, `source`, `model` and `sim`
  must not import `theme` or mention an office or a tavern. Themes get the same state.
- Art is our own, made in code. Do not copy the Claude character or its proportions.

## Layout

| Path | What |
| --- | --- |
| `src/event.rs` | The one set of events every source produces |
| `src/source/` | Where events come from: `claude` (transcripts on disk), `demo` (made-up), `replay` (a finished run) |
| `src/model.rs` | Event-sourced state: chats, agents, counters, experience. No drawing, no clock of its own |
| `src/sim.rs` | Actors on a stage: who walks where and in which pose. Knows abstract places only |
| `src/gfx/` | Software canvas, sprites, pixel font, PNG and GIF output |
| `src/theme/` | The two worlds: layout, background, props, words |
| `src/ui/` | Panels: counters, filter, card, history, replay bar |
| `src/app.rs` | State + input + one `render`; works without a window |
| `src/host.rs`, `src/main.rs` | The window (winit + softbuffer), frame pacing, command line |

## Build and test

```powershell
pwsh -File scripts/check.ps1     # fmt, clippy, tests; under 2 minutes; the Stop hook runs it
cargo run --release -- --demo    # made-up data
cargo run --release              # this computer's agents
cargo run --release -- --demo --world dnd --shot out.png   # draw to a file, no window
```

- Rust is pinned in `rust-toolchain.toml`. Run cargo from PowerShell on Windows: Git Bash's
  `link` shadows the MSVC linker.
- Full CI: `scripts/ci.sh` (adds `cargo deny check`).
- Pictures for the README come only from `--demo` with `--shot` / `--gif`.

## Conventions

- Code, comments, commits in English (Conventional Commits). The interface has Russian and
  English; add both strings when adding UI text.
- The transcript format is internal to Claude Code and may change: parsing is tolerant,
  a missing field means "unknown", a bad line is skipped, nothing panics.
