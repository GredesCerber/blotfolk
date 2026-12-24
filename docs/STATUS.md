# Status

Updated: 2026-12-24 (Claude)

**Goal:** one exe that shows real Claude Code subagents of this computer as pixel creatures with counters, in two worlds (office, D&D), plus a made-up `--demo`.

**State:** the prototype works, and one can work from it (waiting chats, results, board, new task): real agents and the demo, both worlds, counters, filter, card, history, replay, legend, pictures and GIFs without a window. Everything is local: no GitHub repository, nothing published.

## Plan (prototype approved 2026-12-24, full plan waits)

The owner approved a trial version built overnight 23-24 December 2026. The plan of the first real version is decided in the morning.

### In
1. Live view: agents enter, work in the place of their action, hand over the result, leave. Error, stop, limit and "vanished" are visible. Main chats and projects are part of the world.
2. Two worlds over the same events; one button (and `Tab`) switches them on the fly.
3. Interface: counters (working, done, failed, time, tokens), filter by project and chat, card on click, today's history, replay of a finished run.
4. `--demo`, and drawing to PNG/GIF without a window.

### Out (for now)
GitHub repository, installer, tray icon, sound, notifications, autostart, other agents (Codex), macOS/Linux windows (the code should compile there, not tested), storing own history, any setting in Claude itself.

### Stack and why
- **winit 0.30 + softbuffer 0.4 + our own software canvas.** The world is drawn at a low logical resolution (640x360 and up) and enlarged by a whole number. Reasons: the same `render` gives the window, PNG and GIF; no GPU context, so memory stays in tens of MB and nothing runs at idle; one small exe; permissive licences.
- Rejected: *egui* (widgets look like a tool, an offscreen picture needs a GPU), *Slint* (licence obligations, weak for a sprite world), *macroquad* and *Bevy* (continuous frame loop, GPU, memory; Bevy is also a huge build), *Tauri* (browser, excluded by the owner).
- Own pixel font with Latin and Cyrillic: no font file licences, the same picture on every machine.
- `serde` + `serde_json` for transcripts, `png` + `gif` for pictures, `jiff` for time. No async runtime, no file-watcher crate, no network crate (CI checks).

### Architecture
```
claude (transcripts) ─┐                              ┌─ office ─┐
demo (made-up)       ─┼─ Event ─> model ─> stage ────┤          ├─> Canvas ─> window / PNG / GIF
replay (a past run)  ─┘          (state)  (actors)   └─ dnd   ──┘
```
- `Event { at, kind }` is the only input. Live, demo and replay differ only in who produces the list.
- `model` is pure: the same events always give the same state.
- `stage` works with abstract places (desk, library, archive, terminal, study, board, lounge, door, fight). Both worlds share one geometry; a world decides only how things look and what they are called.
- The reader works in its own thread and sends events through a channel; the window thread never touches the disk.

### Data (checked live on 2026-12-24, Claude Code transcripts of this laptop)
| Question | Answer |
| --- | --- |
| New agent | `agent-<id>.meta.json` and `.jsonl` appear within 1 s of the start |
| Delay of actions | lines come in batches after each model reply, 0.3-6 s late |
| "Thinking" | an `api-request` line means a request is in flight |
| Normal end | last tool is `SubagentHandback` or the reply ends with `end_turn`; `finished: true` is written to the meta at the same moment |
| Workflow agents | never get `finished`; their end is a `result` line with `agentId` in `wf_*/journal.jsonl` |
| Limit | `isApiErrorMessage: true`, `error: "rate_limit"`, status 429 |
| Other API error | same flag, `error: "server_error"` |
| Stopped | `stoppedByUser: true` in the meta |
| Vanished | no `finished`, and no live chat with that session id in `~/.claude/sessions/*.json` |
| Chat state | `~/.claude/sessions/<pid>.json`: `status` busy / idle / waiting, `waitingFor`, `name`, `cwd` |
| Failed check | `tool_result` with `is_error` for a shell command that looks like a test, lint or build |
| Tokens | one reply spans several lines with the same `message.id`: count each id once, take the last |
| Size | about 1,000 agent files, 2.4 GB, the largest 37 MB; main chats over 100 MB |

### Risks
| Risk | Answer |
| --- | --- |
| The transcript format changes | tolerant parser, "unknown" instead of a crash, one crate knows the format |
| Reading gigabytes at start | live agents first, today's runs in portions, main chats only from the tail |
| CPU while animating | still layers are cached, only changed rows are enlarged and sent, the frame rate falls when nobody moves |
| winit 0.30 is known to freeze on Windows when the keyboard layout changes: with a switcher that hooks into every program, such as Punto Switcher (issue 4584, fixed only in the 0.31 betas), and when a window of another thread waits for ours (issue 4857, not fixed anywhere on 2026-12-24) | does not freeze here, see "The keyboard layout" below; on a computer with Punto Switcher it is not tested; move to 0.31 when it is stable |

### Measured on 2026-12-24 (release build, screen 2880x1620, window 1920x1080)
| What | Value |
| --- | --- |
| exe | 3.4 MB, one file |
| Window appears | 0.1-0.2 s after the start, the keyboard focus stays where it was |
| Memory | 25 MB in an empty house, 32 MB with the real 13 chats, 28 MB in the demo; the same after 30 minutes |
| CPU, empty house | about 1 % of one core |
| CPU, real chats of a night, 30 minutes | 2-2.5 % of one core |
| CPU, demo with about ten agents, 30 minutes | 5-7 % of one core |
| CPU, minimised | under 0.5 % of one core |
| Reading 24 hours of runs (about 230 agents) | 6 s in the background, three starts out of three |
| Numbers against an independent count | 225 of 225 runs the same with the final code |
| Last messages found | 133 of 160 agents, 19 of 19 chats; the other 27 are Workflow agents, which return data, not text |
| Replay of 20 real finished runs | all end with the same tokens and outcome as the live reading |

Pictures are drawn only when something changes: up to 30 times a second while somebody walks, 11 while people work, 4 when the house is empty, none when it is minimised.

## Workplace plan (owner's request of 2026-12-24, 01:00: "work through the office for real")

The house stops being an aquarium: what needs the person is visible, one click away, and work can be handed out from it.

### Checked on this laptop on 2026-12-24
| Question | Answer |
| --- | --- |
| Open an existing chat of the desktop app | `claude://claude.ai/epitaxy/<hostSessionId>`; the id is in `~/.claude/sessions/<pid>.json`. Tried twice, the right chat opened each time. The link is not in the user docs: one constant, may change |
| New chat with a task filled in | `claude://code/new?folder=<path>&q=<text>`, documented; the app asks about the folder, the person presses Enter |
| Background task | `claude --bg --name <n> --permission-mode manual "<text>"` in the folder: 0.3-2 s, prints `backgrounded · <id>` (research preview of Claude Code) |
| Its state | the same `sessions/*.json` with `kind: "bg"`, so it walks into the house by itself; `claude agents --json --all` has `state`: working, blocked, done, stopped |
| A permission request | the task waits (`waitingFor: "permission prompt"`), nothing is done; it is answered in `claude attach <id>` |
| Stop, continue | `claude stop <id>`; `claude --resume <session id> --bg "<text>"` goes on in a new background session with the old conversation |
| Limits | background tasks use the plan like any chat (docs) |

### Rules
- The app never answers a permission request, never passes a mode looser than `manual`, never touches login data, settings or hooks.
- Something starts, stops or opens only after a click of the person; before a start the form says that it uses the plan's limits and what such tasks usually took.
- The unmodified `claude` of the person is started; no SDK, no own login.
- Links are opened only if they are `https://` or one of the two `claude://` forms built by the app. Files are shown in Explorer, never run.

### Done tonight
1. **A chat waits, a click opens it.** List "Waiting for you", the raised hand in the scene, a button on the card, key W. Tested for real: a click in the window opened the chat that asked for a permission.
2. **Read the result** of an agent or a chat on a sheet; pull requests, links and files are buttons.
3. **New task:** project, agent type, text; Claude's own window opens with everything filled in. Tested: the page of a new chat opens, also with 3,000 Russian letters. That the text is filled in is from the documentation, not seen.
4. **Board** (key B, a click on the board on the wall): waiting for you, in progress, answered in 24 hours. It fills itself; "answered" is not "done", only the person knows that.

### Not done, on purpose
| What | Why | What is known |
| --- | --- | --- |
| Tasks started, stopped and continued from the house | the first permission request is answered in a terminal, a continued task gets a new id, and it is a research preview: a half button | the probe above works; "continue" today is "open this chat" |
| Column "To do" with own notes | needs a file of the app: question 3 for the owner | the text field is there |
| A party that leaves for a quest and returns with loot | needs tasks started from the house | the same events, a new act in `stage.rs` |

## Decisions
- 2026-12-24 - winit + softbuffer + own canvas - see "Stack and why"; checked with the advisor.
- 2026-12-24 - one geometry for both worlds - half the bugs, and switching keeps everybody in place.
- 2026-12-24 - projects are a filter and banner colours, not separate rooms - rooms are places of actions.
- 2026-12-24 - the app writes no files: experience comes from the runs on disk, the last world and language are not remembered. Claude Code deletes old transcripts, so levels can fall.
- 2026-12-24 - "the day" is the last 24 hours - the work of the night is there in the morning.
- 2026-12-24 - walkers pass behind desks and people - nobody covers a face or a bubble.

## Second pass of the night: the first meeting
Not new functions, but a smooth first look. What was done on 2026-12-24 from 05:30:
1. **The reviews were checked by somebody else.** Of the 20 findings that were called fixed, 5 were only partly fixed and the fixes had brought new mistakes. All of them are fixed now with tests: a session file of a crashed process spoke for its chat for ever, two processes of one chat, files behind a link, `claude` taken from the current folder, a passed test named "shows 2 errors", projects with the same name, too long tasks. Lesson: "fixed" needs a second reader, too.
2. **The numbers were counted a second time** by a separate program written without a look at this code (`scripts/count.mjs`, compared run by run by `cargo run --release -p guild-claude --example compare`). Three times in a row 229, 229 and 228 finished runs of the last 24 hours had the same outcome, tokens, cache, start and end; none differed. Later, with the final code, it was 225 of 225: the 24 hours move on.
3. **Newcomers.** Three rounds, six roles, played by fresh agents, not by people. They played those who see the app for the first time, with nothing but pictures of the window (`crates/app/examples/walk.rs`): a friend at a 1366x768 laptop, a developer with many chats on a large screen, an English-speaking D&D player in a small window. What they stumbled over is fixed; the tests are in `first_meeting` of `crates/app/tests/app.rs`.
4. **Small screens.** Only whole enlargements were used, so a 1366x768 laptop got a tiny window. Now the window is filled (`crates/app/src/fit.rs`).
5. **The guild was put next to the office** and got surroundings as rich as the street of the office.

Tried for real with the final code: a button in the app opened exactly this session in the Claude app, a click on the latest answer brought the other one back.

An agent in a role is not a person: a real friend at the mouse will find more.

## The keyboard layout
Checked on 2026-12-24 with the exe of d97c10a and the demo, without the owner's keyboard, focus or layout:
- The window had the focus on a desktop of its own that is never shown, and stood without focus under all others on the ordinary one. Another process sent and posted `WM_INPUTLANGCHANGEREQUEST` (next, previous, Russian, English), then about 600 changes in a row while 40 letters were typed. Every request was answered, the longest in all runs took 47 ms, and all 40 letters arrived.
- A window made to hang on purpose was caught by the same test. The example from issue 4857 (eframe 0.37 on winit 0.30.13) did not hang on this laptop either, so the known freeze itself was not reproduced here. On the ordinary desktop the app has no windows of other threads, which that issue blames, and no layout switcher is installed.
- The words typed in the form reach the `claude://code/new` address unchanged: Russian, a new line, quotes, `&`, `%`, `#`. The real chat was not opened.
- Letters are lost when key messages are posted without a pause, also with no change of the layout. That is the test, not the app: with a real keyboard the letter comes before the release of the key.

## Reviews
- Plan: advisor, before the work, and again before the second pass. Code: four independent reviews (core, drawing, window; transcript reader; the workplace, for security; the second pass), and one check that their findings were really closed.

## Next steps
1. The owner's answers (below), first of all a new name; then rename the repository folder, crates and window title.
2. A real test by hand, a working day: a second monitor, sleep and wake, whether the text of a new task really appears in Claude.
3. Then the first real version: tasks started from the house, if answering permissions in a terminal is acceptable; the "To do" column.
4. Before publishing: the full CI on Linux for the commit to be published (green for 14d4002 on 2026-12-24), and a file with the licences of the libraries next to the exe (MIT and Apache ask for it; `cargo about` can make it).
5. A covered window still draws at full rate: winit does not report it on Windows.
6. Known small things: a Workflow agent stopped in the middle of a command stays "working" while its chat is active; four real lines in 20 days with a broken emoji are skipped.
7. Ideas from `research.md`: countdown to the limit reset over a sleeping agent, a picture card of a run. Not promised: tray icon, notifications, Codex agents, a third world.

## Open questions for the owner
1. The name. **`Agent Guild` is taken by a direct rival** (npm, VS Code, App Store, Steam; see `research.md`), so it must change before anything is published. Suggested: «Кляксики» / `klyaksiki`: the creatures are ink drops, it rhymes with «клодики», free on GitHub, crates.io and npm on 2026-12-24. For English also `blotlings`.
2. Where it lives: its own public repository linked from the playbook (suggested), or a folder of the playbook.
3. May the app keep one small file of its own in `%APPDATA%` (suggested: yes; levels that do not fall when Claude Code deletes old transcripts, last world, window place)?
