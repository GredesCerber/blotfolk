# Status

Updated: 2027-01-01 (Claude). The project is at its finish line: only new breakage gets fixed.

**Name:** Blotfolk, in Russian «Кляксики» (little ink blots), chosen by the owner on 2026-12-24. Free on GitHub, npm and crates.io that day. Not `blotlings`: those are enemies in a Disney game. The folder on the laptop is still `agent-guild`: a chat is bound to it.

**Goal:** one exe that shows real Claude Code subagents of this computer as pixel creatures with counters, in two worlds (office, D&D), plus a made-up `--demo`.

**State:** the prototype works, and one can work from it (waiting chats, results, board, new task): real agents and the demo, both worlds, counters, filter, card, history, replay, legend, pictures and GIFs without a window; it remembers the world, the language, the place of the window and the levels. The code is public (`GredesCerber/blotfolk`, since 2026-12-24); releases with a ready exe are built by GitHub, the first one is v0.1.0.

Merged on 2026-12-31 (#4, issue #3): the README says that a chat in a terminal is not opened by a click, and the check "no network code" in `scripts/ci.sh` stops when `cargo tree` itself fails. No change of the program.

Last round (2027-01-01), not in the exe of v0.1.0:
- A project at the root of a drive has a name: `C:\worktrees\oven` is "oven", not "C:", and a chat in `C:\` or `/` shows that root. A new task there opens in the root, not in the current folder of the drive.
- Every commit on `main` keeps its own CI result; only a new push to a pull request stops the run before it.

Run on Linux: format, clippy, all tests, the check for network code and the licences; not cargo-deny, not Windows (CI runs both).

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
| Levels against an independent count | 1044 of 1044 good runs, the same after a restart; about 500 of them read both as agents and as old runs fall on the same days |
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
| Column "To do" with own notes | not in the first version; needs a second file or a new version of the first | the text field is there |
| A party that leaves for a quest and returns with loot | needs tasks started from the house | the same events, a new act in `stage.rs` |

## Decisions
- 2026-12-24 - winit + softbuffer + own canvas - see "Stack and why"; checked with the advisor.
- 2026-12-24 - one geometry for both worlds - half the bugs, and switching keeps everybody in place.
- 2026-12-24 - projects are a filter and banner colours, not separate rooms - rooms are places of actions.
- 2026-12-24 - one small file of the app's own (the owner's yes) - `%LOCALAPPDATA%\Blotfolk\blotfolk.json`: the last world and language, the place of the window, good runs of every role by day. Not in the roaming folder: the window and the transcripts belong to this computer, and a roaming folder can lie on a network.
- 2026-12-24 - a run counts for the day it began, by the first line of its transcript - Claude Code gives finished transcripts a new time weeks later (140 of 1004 here) and forks copy them; the first line stays the same. For every day the larger number of "seen now" and "remembered" wins, so nothing is counted twice and a level does not fall. Rejected: the highest level (stands still for weeks), a total with a date (counts resumed runs twice), a list of runs (grows for ever).
- 2026-12-24 - releases are built by GitHub from the tag, first as a draft - everybody sees from which code the exe is, and a person tries that very file before it is public. Immutable releases are on (the owner's yes): files and tag of a published release cannot be changed any more. The C runtime is linked in: without it the exe did not start on a Windows without Visual C++.
- 2026-12-24 - inner crates keep the prefix `guild-` - never published, and nobody sees them.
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
Nothing is planned for the agent. These wait for the owner:
1. A real test by hand, a working day: a second monitor (with another scale, too), sleep and wake, whether the text of a new task really appears in Claude.
2. Whether the fix of the last round is worth a new release (v0.1.1); until then the exe is the one of v0.1.0.
3. An add-on `expansions/blotfolk` in the playbook, if it is still wanted: it downloads the exe of a fixed release, compares the SHA-256 and makes a shortcut. It is not there on 2027-01-01. Each new release then needs a new version and checksum there.

## Known limits, left as they are
- A covered window still draws at full rate: winit does not report it on Windows.
- A Workflow agent stopped in the middle of a command stays "working" while its chat is active; four real lines in 20 days with a broken emoji are skipped; a window moved just before Windows shuts down is not remembered; a maximised window takes the keyboard when the person starts the app.
- Ideas that nobody has promised: tasks started from the house and the "To do" column (see "Not done, on purpose"), a countdown to the limit reset over a sleeping agent, a picture card of a run, a tray icon, notifications, Codex agents, a third world.

## Gotchas
- Programs started from the Claude desktop app get a private copy of `%LOCALAPPDATA%`: there the app has another file than when it is started from Explorer. Test "it remembers" from Explorer, or with `LOCALAPPDATA` set to a folder of the test.
- The first counting of old runs after a restart of the computer can take a minute: the virus scanner looks at every transcript once. It goes on in the background, a few runs at a time, and the remembered levels are there at once.

## Open questions for the owner
None at the moment.
