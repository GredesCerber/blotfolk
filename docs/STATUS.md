# Status

Updated: 2026-12-24 (Claude)

**Goal:** one exe that shows real Claude Code subagents of this computer as pixel creatures with counters, in two worlds (office, D&D), plus a made-up `--demo`.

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
- **winit + softbuffer + our own software canvas.** The world is drawn at a low logical resolution (about 640x360) and enlarged by a whole number. Reasons: the same `render` gives the window, PNG and GIF; no GPU context, so memory stays in tens of MB and nothing runs at idle; one small exe; permissive licences.
- Rejected: *egui* (widgets look like a tool, an offscreen picture needs a GPU), *Slint* (licence obligations, weak for a sprite world), *macroquad* and *Bevy* (continuous frame loop, GPU, memory; Bevy is also a huge build), *Tauri* (browser, excluded by the owner).
- Own pixel font with Latin and Cyrillic: no font file licences, the same picture on every machine.
- `serde` + `serde_json` for transcripts, `png` + `gif` for pictures. No async runtime, no file-watcher crate: polling once a second costs less than a watcher over hundreds of folders and has no missed-event problem.

### Architecture
```
source::claude ─┐                          ┌─ theme::office ─┐
source::demo   ─┼─ Event ─> model ─> sim ──┤                 ├─> Canvas ─> window / PNG / GIF
source::replay ─┘        (state)  (actors) └─ theme::dnd   ──┘
```
- `Event { at, kind }` is the only input. Live, demo and replay differ only in who produces the list.
- `model` is pure: `apply(event)`; the same list always gives the same state.
- `sim` works with abstract places (`Desk, Library, Archive, Terminal, Study, Board, Lounge, Door, Trouble`); a theme says where these are on screen and how they look.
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

### Steps
1. Core: events, parser, incremental reader, scanner, model; tests on made-up transcripts (normal end, error, stop, limit, vanished, nested agent, Workflow, broken line, huge file).
2. Drawing base: canvas, sprites, font, PNG/GIF.
3. One full path in both worlds: enter, work, hand over, leave; window; `--demo`; counters; card; filter.
4. History of the day and replay.
5. Independent review, `check.ps1` green, measurements (memory, CPU at idle and busy).
6. exe, a picture and a GIF of each world in the work folder.

### Risks
| Risk | Answer |
| --- | --- |
| The transcript format changes | tolerant parser, "unknown" instead of a crash, one module knows the format |
| Art by code looks poor | small number of creatures and props done well; look at rendered pictures after every step |
| Reading gigabytes at start | live agents first, history later in small portions, main chats only from the tail |
| CPU while animating | static background cached, only changed rows are enlarged and presented, frame rate falls when nobody moves |
| Laptop memory | one build at a time, 3 GB free before it |
| Limits end the night early | commit after every step |

## Decisions
- 2026-12-24 - experience and levels are computed from the runs found on disk, nothing is stored: the app writes no files. Claude Code deletes old transcripts, so levels can fall; storing them is a question for the owner.

## Open questions for the owner
1. The name (`agent-guild` is a working one).
