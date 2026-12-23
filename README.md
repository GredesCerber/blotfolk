# Agent Guild

*(working name)*

**Watch your Claude Code subagents work.** Every subagent on this computer becomes a small
pixel creature: it comes in through the door, goes to the library to read, to the forge to run
commands, to a desk to write, brings the result to its chat and goes home. Two worlds, one
button: an **office** and a **D&D guild hall**.

![The office turns into the guild hall](docs/images/both-worlds.gif)

Written in Rust. One exe, no installation, no browser inside, no network.

## What you see

- **Who is working and on what.** The bubble over a head is the real current action: reads,
  searches, browses, writes, runs a command, thinks, waits, hands over the result.
- **Trouble.** A failed test or build lets a monster out, and the agent fights it until the
  check passes. A plan limit puts an agent to sleep, an error or a stop shows at once, a run
  whose chat was closed vanishes in smoke. A chat that waits for you waves its hand.
- **Numbers.** Working, done, failed, time, tokens; by project and by chat.
- **A card** for everybody you click: role, task, model, time, tokens, last actions.
- **History of the day** and a **replay** of any finished run, like a recording.
- **Levels.** Roles gain experience with every finished run.
- **A legend** behind the `?` button explains every sign.

| A card | The day | The legend |
| --- | --- | --- |
| ![Card of an agent](docs/images/card.png) | ![History of the day](docs/images/history.png) | ![Legend](docs/images/legend.png) |

All pictures show made-up agents (`--demo`).

## Use

```
agent-guild                 your agents, live
agent-guild --demo          made-up agents, to have a look
agent-guild --world dnd     start in the guild hall
agent-guild --help          everything else, also pictures and GIFs without a window
```

Keys: `Tab` switches the world, `H` history, `L` language (Russian / English), `Esc` closes,
`Space` pauses a replay, `F1` explains the signs, `F11` fills the screen.

## Privacy

- The app **only reads**: `~/.claude/projects` (transcripts) and `~/.claude/sessions` (which
  chats are open). It never writes a file and never changes Claude's settings.
- **No network at all**: there is no network library among its dependencies, and the CI checks that.
- Texts of prompts, replies, commands and files are never shown and never kept: only names of
  projects and chats, roles, short task names, kinds of actions, models, times and token counts.

## Build

Rust is pinned in `rust-toolchain.toml`.

```
cargo build --release             # target/release/agent-guild.exe
pwsh -File scripts/check.ps1      # format, lint, tests
pwsh -File scripts/pictures.ps1   # redraw the pictures above
```

Tested on Windows 11. The layout of the code is in [AGENTS.md](AGENTS.md).

## Good to know

- The transcript format is internal to Claude Code and can change with any version. The app
  then shows "unknown" where it does not understand something.
- Transcripts are written in portions, so an action appears up to a few seconds late.
- This is an independent project. It is not made, endorsed or supported by Anthropic.
  "Claude" is a trademark of Anthropic; the creatures here are our own.

## Licence

[MIT](LICENSE)
