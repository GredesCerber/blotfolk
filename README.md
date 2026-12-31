# Blotfolk

**Watch your Claude Code subagents work.** Every subagent on this computer becomes a small
pixel creature: it comes in through the door, goes to the library to read, to the forge to run
commands, to a desk to write, brings the result to its chat and goes home. Two worlds, one
button: an **office** and a **D&D guild hall**. The creatures are ink blots, hence the name; in
Russian they are «Кляксики».

![The office turns into the guild hall](docs/images/both-worlds.gif)

Written in Rust. One exe, no installation, no browser inside, no network. This is an early
prototype: it works, and it will change.

## Install

Download `blotfolk.exe` from the [latest release](https://github.com/GredesCerber/blotfolk/releases/latest)
and start it. One file for 64-bit Windows 11, nothing else is needed. To have a look first:
`blotfolk.exe --demo`.

The exe is **not signed**, so Windows may warn about an unknown app ("More info", "Run anyway"), and with Smart
App Control switched on it does not start at all. GitHub builds the file from the tag of the release,
its SHA-256 is next to it, and files of a release cannot be replaced. Or [build it yourself](#build).

To remove it, delete the exe and the folder `%LOCALAPPDATA%\Blotfolk`.

## Work from it

- **Waiting for you.** Chats that need an answer or a permission are on top of the list and wave a
  hand in the house. One click opens exactly that chat in the Claude desktop app. A chat
  that you run in a terminal cannot be opened from here: the app asks you to go there.
- **Answered.** A chat that has finished while you were elsewhere gets a letter over its head and
  a mark on the left, until you open it from here.
- **Read the result** of a finished agent on a sheet, with its pull requests, links and files as
  buttons.
- **Board:** waiting for you, in work, answered. It fills itself from your chats.
- **New task:** choose the project and who should do it, write the text; Claude opens with
  everything filled in.

| Board | Result | New task |
| --- | --- | --- |
| ![Board](docs/images/board.png) | ![Result of an agent](docs/images/result.png) | ![New task](docs/images/task.png) |

## What you see

- **Who is working and on what.** The bubble over a head is the real current action: reads,
  searches, browses, writes, runs a command, thinks, waits, hands over the result.
- **Trouble.** A command that looks like a test, a lint or a build and fails lets a monster
  out, and the agent fights it until the check passes. A plan limit puts an agent to sleep, an error or a stop shows at once, a run
  whose chat was closed vanishes in smoke. A chat that waits for you waves its hand.
- **Numbers.** Working, done, failed, time, tokens; by project and by chat. Point at one to learn
  what it counts, click it to see the runs behind it.
- **A card** for everybody you click: role, task, model, time, tokens, last actions, and in plain
  words why a run did not end well.
- **History of the last 24 hours** and a **replay** of any finished run, like a recording.
- **Levels.** Roles gain experience with every run that ended well. Claude Code deletes old
  transcripts; the app remembers how many good runs it has seen, so a level does not fall. Only for the
  usual `~/.claude`, not for another folder set with `CLAUDE_CONFIG_DIR`.
- **A legend** behind the `?` button explains every sign; pointing at a room names it.

| A card | The day | The legend |
| --- | --- | --- |
| ![Card of an agent](docs/images/card.png) | ![History of the day](docs/images/history.png) | ![Legend](docs/images/legend.png) |

All pictures show made-up agents (`--demo`).

## Use

```
blotfolk                 your agents, live
blotfolk --demo          made-up agents, to have a look
blotfolk --world dnd     start in the guild hall
blotfolk --help          everything else, also pictures and GIFs without a window
```

Keys: `W` goes to the chat that waits for you, `B` board, `N` new task, `Tab` switches the world, `H` history, `L` language (Russian / English), `Esc` goes back,
`Space` pauses a replay, `F1` explains the signs, `F11` fills the screen.

## Privacy and safety

- **It watches by reading.** `~/.claude/projects` (transcripts) and `~/.claude/sessions` (which
  chats are open). It never changes them, Claude's settings or hooks.
- **It writes one small file of its own**, `%LOCALAPPDATA%\Blotfolk\blotfolk.json`: the last world
  and language, the place of the window, and how many good runs of each role began on each day.
  Numbers only, no names of projects or chats. Delete it any time; with `--demo` it is not touched.
  A damaged file is kept next to it as `blotfolk.json.damaged`. The only other files are the
  pictures you ask for with `--shot` and `--gif`.
- **What it shows by itself:** names of projects and chats, roles, short task names, kinds of
  actions, models, times and token counts. Texts of prompts, commands and files are never shown.
- **One text on request:** `Read the result` takes the last message of that agent or chat from the
  transcript, shows it, and drops it when the sheet closes. It is never put into pictures.
- **It acts only on your click:** opens a chat in the Claude app, a page in the browser, a file in
  Explorer (shown, never run), or a new chat with your text filled in. Nothing is sent until you
  press Enter in Claude, and permission requests are answered there, never here.
- **No network at all**: there is no network code in it or in its dependencies, and
  `scripts/ci.sh` checks that. What you open is loaded by Claude and your browser.

## Build

Rust is pinned in `rust-toolchain.toml`.

```
cargo build --release             # target/release/blotfolk.exe
pwsh -File scripts/check.ps1      # format, lint, tests
pwsh -File scripts/pictures.ps1   # redraw the pictures above
```

Made for Windows 11 and tried on one laptop so far. The layout of the code is in [AGENTS.md](AGENTS.md).

## Good to know

- The transcript format is internal to Claude Code and can change with any version. The app
  then shows "unknown" where it does not understand something.
- The numbers were compared with an independent count of the same transcripts
  (`scripts/count.mjs` and the `compare` example): 229 runs of a day, the same outcome, tokens, start
  and end for every one that had ended.
- Tokens are those of the subagents. The chats themselves are not counted: their transcripts are
  too large to be read whole.
- Transcripts are written in portions, so an action appears up to a few seconds late.
- Opening an existing chat uses an address of the Claude desktop app that is not documented for
  users (checked with version 19.56994 on Windows). If it stops working, the chat has to be found
  by hand.
- This is an independent project. It is not made, endorsed or supported by Anthropic.
  "Claude" is a trademark of Anthropic; the creatures here are our own.

## Licence

[MIT](LICENSE). The licences of the libraries inside the exe: `blotfolk --licenses`.
