# Market research: agents as characters, and control panels for agents

Date: 2026-12-24. Stars, versions and dates were read that day from the GitHub API, npm and the linked pages.

**Summary.** The field is crowded. A pixel office for Claude Code exists many times over, the leader (Pixel Agents) already launches and resumes agents, and a native Rust dungeon where you answer agents exists too. Running many agents is solved better by the official apps and T3 Code. What no program below offers as a whole is ours: one native window that installs nothing, treats subagents as the main characters, replays a run and has two worlds. The best next step is narrow: show which chat waits, open exactly that chat, read the result. **The name "Agent Guild" is taken by a direct rival and should change before anything is published.**

How to read it: "not verified" means we did not find it on a page we opened. No program was installed or run, so behaviour comes from the authors' documentation. Complaints are paraphrased, with links. Reddit refused automated reading and is not covered.

## 1. Facts

| Program | Stack | Licence | Stars | Latest release / commit | Platform |
| --- | --- | --- | --- | --- | --- |
| **A. Characters** | | | | | |
| [Pixel Agents](https://github.com/pixel-agents-hq/pixel-agents) | TypeScript; VS Code extension or Node server + browser | MIT | 10,762 | v1.7.0, 2026-12-14 | Windows, macOS, Linux |
| [Munder Difflin](https://github.com/HarnessMD/munder-difflin) | JavaScript, Electron | MIT code; [art excluded](https://github.com/HarnessMD/munder-difflin/blob/main/LICENSE-ASSETS) | 10,726 | v0.5.5, 2026-10-01 / 2026-12-22 | Windows, macOS, Linux; you build it yourself |
| [Clawd on Desk](https://github.com/rullerzhou-afk/clawd-on-desk) | JavaScript, Electron | AGPL-3.0 code; [art all rights reserved](https://github.com/rullerzhou-afk/clawd-on-desk/blob/main/assets/LICENSE) | 6,966 | v1.8.1, 2026-12-23 | Windows, macOS, Linux |
| [pixtuoid](https://github.com/pixtuoid/pixtuoid) | Rust; terminal or floating window | MIT | 627 | v0.24.0, 2026-12-15 / 2026-12-23 | macOS, Linux; Windows experimental |
| [Age of Agents](https://github.com/agentsmill/age-of-agents) | TypeScript; Node server + browser | MIT, code and art | 280 | no GitHub release / 2026-07-22 | Node 22; systems not verified |
| [Agents Pixel Dungeon](https://github.com/JoseValencia125/agents-pixel-dungeon) | Rust, egui | MIT, code and art | 52 | v2.7.0, 2026-12-09 / 2026-12-18 | macOS, Linux, Windows |
| [Roundtable](https://github.com/Kostakurta8/roundtable) | TypeScript; Node server + browser | MIT | 23 | v0.4.0, 2026-09-24 | Used on Windows; macOS and Linux only in CI |
| [Agent Guild (Odd Essentials)](https://github.com/oddessentials/agent-guild) | JavaScript; Node server + browser, 3D | AGPL-3.0 | 10 | v1.36.0, 2026-12-19 | Windows, macOS, Linux; phone, TV and headset apps |
| [AgentCraft](https://www.getagentcraft.com/) | Node package + browser | [Proprietary](https://unpkg.com/@idosal/agentcraft/LICENSE) | no public repository found | npm 0.5.2, 2026-11-02 | Not verified |
| **B. Control panels** | | | | | |
| [Claude desktop app](https://code.claude.com/docs/en/desktop) (Code tab) | Not verified | Not verified | - | Not verified | macOS, Windows, Linux beta |
| [Claude Code agent view](https://code.claude.com/docs/en/agent-view) | Part of the CLI | Not verified | - | Research preview | Windows, macOS, Linux |
| [Codex app](https://openai.com/index/introducing-the-codex-app/) | Not verified | Not verified | - | Introduced 2026-02-02 | macOS, Windows |
| [T3 Code](https://github.com/pingdotgg/t3code) | TypeScript | MIT | 109,798 | v0.1.17, 2026-12-19 / 2026-12-23 | Windows, macOS, Linux, web, iOS, Android |
| [Herdr](https://github.com/herdrdev/herdr) + [desktop app](https://github.com/herdrdev/herdr-app) | Rust | Apache-2.0 | 56,270 + 4,330 | v0.9.5, 2026-10-14 / 2026-12-05 | Linux, macOS, Windows beta |
| [Vibe Kanban](https://github.com/BloopAI/vibe-kanban) | Rust + web UI | Apache-2.0 | 29,076 | 2026-12-05 | Runs through `npx`; systems not verified |

## 2. Agents as characters

| Program | What it does | How it learns | Can you work through it | What people miss |
| --- | --- | --- | --- | --- |
| Pixel Agents | Editable office, wardrobe, usage bars, tutorial. Claude Code only. [105,238 VS Code installs](https://marketplace.visualstudio.com/items?itemName=pablodelucca.pixel-agents) | Hooks; transcripts as fallback | **Yes:** launch, type in the terminal, resume, close, worktrees, phone | Other agents ([#11](https://github.com/pixel-agents-hq/pixel-agents/issues/11), 44 reactions; [#67](https://github.com/pixel-agents-hq/pixel-agents/issues/67), 25). Real seats for subagents ([#437](https://github.com/pixel-agents-hq/pixel-agents/issues/437)) |
| Munder Difflin | Office run by an orchestrator, 12 engines, kanban, shared memory; paid Pro edition | Owns the terminals; hooks, transcripts, telemetry | **Yes:** hire, assign, steer, stop | On Windows messages to Claude stay unsent ([#980](https://github.com/HarnessMD/munder-difflin/issues/980)). Characters keep walking when idle ([#732](https://github.com/HarnessMD/munder-difflin/issues/732)) |
| Clawd on Desk | Desktop pet and a list of live sessions, 20+ agents | Hooks and logs | **Partly:** allow or deny, jump to the terminal, approve from a messenger | Opening the exact Claude Desktop chat ([#1392](https://github.com/rullerzhou-afk/clawd-on-desk/issues/1392)). Idle CPU ([#1202](https://github.com/rullerzhou-afk/clawd-on-desk/issues/1202), closed) |
| pixtuoid | Cosy office in the terminal, 14 agents, music, themes | Hook and transcripts | **Little:** a click brings the terminal forward; answering not documented | No user requests with reactions found |
| Age of Agents | Kingdom; **fantasy and sci-fi worlds**; a city per project | Transcripts; hooks optional | **Partly, off by default:** answer prompts; beta launch needs a separate token | Local security of the launch feature ([#13](https://github.com/agentsmill/age-of-agents/issues/13)) |
| Agents Pixel Dungeon | **Native D&D rooms**, limits as an infirmary, diffs, quest board | Herdr's socket and transcripts; without Herdr, processes and transcripts | **Yes, inside Herdr:** summon, reply, accept, decline, stop. Without Herdr read-only, with the last reply | No user complaints found |
| Roundtable | Office centred on **subagents; rewind to any second; GIF and card** | Transcripts only, **no hooks** | **No**, read-only | Nothing found; last commit in September |
| Agent Guild | Sessions in a 3D world, real terminals, phone access | Owns the terminals; hooks per session | **Yes:** start, type, resume | Seeing which session waits for approval, over MCP ([#384](https://github.com/oddessentials/agent-guild/issues/384), its own backlog) |
| AgentCraft | Strategy game: agents as heroes, containers, shared rooms | Not verified; also shows outside sessions | **Yes:** summon, command, approve | Not verified |

Also seen: [Claude Office](https://github.com/W17ant/Claude-Office) (478 stars), [Star Office UI](https://github.com/ringhyacinth/Star-Office-UI) (7,632, for OpenClaw), [VibeValley](https://github.com/vibevalleyhq/vibevalley) (149, a farm with a ticket board), [Agent World](https://github.com/hodkep/agent-world) (9).

## 3. Control panels

| Program | What it does | How it learns | Can you work through it | What people miss |
| --- | --- | --- | --- | --- |
| Claude desktop app | Parallel sessions, diffs, browser, tasks pane | Runs the sessions | **Yes, fully.** The tasks pane shows subagents of the open session, their output, and stops them | A link that brings an existing chat forward ([#90988](https://github.com/anthropics/claude-code/issues/90988), [#85042](https://github.com/anthropics/claude-code/issues/85042), closed for inactivity) |
| Agent view | Terminal list of background sessions, waiting ones on top | Runs the sessions | **Yes:** start, peek, reply, attach, stop | Subagents and ordinary open chats are not listed ([docs](https://code.claude.com/docs/en/agent-view), [#77746](https://github.com/anthropics/claude-code/issues/77746)) |
| Codex app | Threads by project, worktrees, review; [a pet](https://learn.chatgpt.com/docs/pets) with a list of threads | Runs the threads | **Yes** | A task board with a "needs me" column ([forum](https://community.openai.com/t/feature-request-replace-codex-pet-with-a-codex-task-board/1397992)) |
| T3 Code | One interface for many agents, on desktop and phone | Drives each agent's own interface | **Yes, fully** | Linking machines in a local network ([#26840](https://github.com/pingdotgg/t3code/issues/26840), +35). Threads started by agents are hidden ([#27004](https://github.com/pingdotgg/t3code/issues/27004), +25) |
| Herdr | Terminals that survive closing; working / blocked / idle | [Reads the screen](https://herdr.dev/docs/agents/), or an integration | **Yes**, in real terminals | Missed agents ([#803](https://github.com/herdrdev/herdr/issues/803), +16) |
| Vibe Kanban | Kanban, a workspace per task, review | Starts the agents | **Yes**, but [the company closed](https://vibekanban.com/blog/shutdown); now a community project | Keep the board ([#2509](https://github.com/BloopAI/vibe-kanban/issues/2509), 15 reactions). Self-hosting ([#3396](https://github.com/BloopAI/vibe-kanban/issues/3396)) |

## 4. Conclusions

### 4.1 Already solved better than we could

- **Running and steering agents.** The Claude desktop app, agent view and T3 Code do it. As a general control panel our app is pointless.
- **Subagents of one open chat.** The desktop app's tasks pane shows them, with output and a stop button. Our gain is only the view across all chats, history and replay.
- **An office you launch agents from.** Pixel Agents, with a large community. Whoever wants that should use it.
- **A native dungeon where you answer agents.** Agents Pixel Dungeon, for people who work inside Herdr.
- **Replay, GIF, no hooks.** Roundtable does this and rewinds a whole session; we replay one run.
- **A kanban that runs agents.** Munder Difflin and VibeValley have one. Vibe Kanban's company found no business model despite 29,000 stars.

### 4.2 Ideas worth taking (ideas, not code or art)

1. A fixed order of attention, as in the Codex pet: needs input, blocked, ready, running.
2. Say *why* a chat waits. [`claude agents --json`](https://code.claude.com/docs/en/agent-view#list-sessions-as-json) returns `waitingFor` (permission, question and so on), also for ordinary chats.
3. Peek at the last message without leaving the list (agent view); a readable view of the last reply (Agents Pixel Dungeon).
4. A countdown to the limit reset over a sleeping agent (Agents Pixel Dungeon).
5. A picture card of a run, with a switch that removes all transcript text (Roundtable).
6. A character must show the present state, never the last event (Munder Difflin #732).

Licences: Agent Guild and Clawd are AGPL-3.0, so their code cannot go into our MIT app without changing its licence. AgentCraft forbids copying. Clawd's art is all rights reserved, and the character is Anthropic's. Munder Difflin ships the "Complete Version" of LimeZu's Modern Interiors pack, outside its MIT grant. Star Office UI's art is [non-commercial](https://github.com/ringhyacinth/Star-Office-UI/blob/master/LICENSE). Pixel Agents' characters are based on the Metro City pack, whose terms we did not check. Our own art avoids all of this.

### 4.3 What we can give

- **Open exactly the waiting chat, also in Claude Desktop.** The clearest gap. Clawd's maintainer [on their fix](https://github.com/rullerzhou-afk/clawd-on-desk/issues/1392): "It raises the window but does not switch to the conversation." Our own check found a link that does switch (see `STATUS.md`), but it is undocumented.
- **Subagents first, across every chat.** Agent view leaves them out, and Pixel Agents keeps them as helpers without a chair ([#437](https://github.com/pixel-agents-hq/pixel-agents/issues/437)). Only Roundtable has the same focus.
- **Nothing to install into Claude.** No hooks, server, Node or VS Code. Hooks can hurt: a script of Claude Office [blocked every tool call on macOS](https://github.com/W17ant/Claude-Office/issues/53) until it was fixed.
- **Windows first.** pixtuoid calls its Windows support experimental, Herdr's is a beta, and Claude Office [needs WSL](https://github.com/W17ant/Claude-Office/issues/117).

Do **not** claim as unique: native Rust (pixtuoid, Agents Pixel Dungeon), two worlds (Age of Agents), replay or no hooks (Roundtable), local privacy (several of them). Only the combination is ours. "Lighter than the others" needs a measurement; we have only our own numbers.

**Suggested order:** waiting list with open-the-chat, then reading results, then handing out a task through Claude's own window. The board last and small: it is the least distinctive part.

### 4.4 Risks

| Risk | What we found | Answer |
| --- | --- | --- |
| **The name is taken** | [Agent Guild](https://agentguild.oddessentials.ai) by Odd Essentials: the same idea (coding agents as characters in a guild), on npm, the [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=OddEssentials.agent-guild), the [App Store](https://apps.apple.com/us/app/agent-guild-remote/id6825451331) and, announced, [Steam](https://store.steampowered.com/app/5462970/Agent_Guild_World/). Also [tobyapi/agent-guild](https://github.com/tobyapi/agent-guild) (a desktop app), a [PyPI package](https://pypi.org/project/agent-guild/), [agent-guild.com](https://agent-guild.com) and [agentguild.dev](https://agentguild.dev). Free that day: `agent-guild` on crates.io and unscoped on npm. Trademark registers were not checked | Rename before publishing; check the new name in the same places |
| The link to a desktop chat | Requests for an official one were closed without a solution | Keep it in one place, check it after updates, fall back to bringing the app forward |
| Internal file formats | Anthropic names `claude agents --json` as the supported way to read session state | Compare our reading with it. Do not poll it often: on Windows it is reported to [leave processes behind](https://github.com/anthropics/claude-code/issues/101182) |
| Anthropic builds it in | [Mods](https://code.claude.com/docs/en/plugins/mods/overview) can draw panes inside Claude Code and its desktop app; small [agent dashboards](https://github.com/leowei31/agent-dashboard-mod) already exist | Stay with what needs a separate window |
| Our promises change | The README says the app only reads and never shows texts of replies. Reading results and starting tasks end both promises | Rewrite the privacy section in the same release |
| Little attention | Close rivals have 10-52 stars, even with several stores | Build it for our own daily use first |

## 5. Sources

Searches: GitHub (names, topics, descriptions), the web, Hacker News through its search API, two VS Code Marketplace pages, and the list [awesome-agent-orchestrators](https://github.com/andyrewlee/awesome-agent-orchestrators).

- Repositories: README, licence, releases and issues of each project linked above; the [guide of Agents Pixel Dungeon](https://github.com/JoseValencia125/agents-pixel-dungeon/blob/main/docs/GUIDE.md); the [architecture of Munder Difflin](https://github.com/HarnessMD/munder-difflin/blob/main/docs/ARCHITECTURE.md); [how pixtuoid works](https://pixtuoid.dev/how-it-works/); the [FAQ of T3 Code](https://github.com/pingdotgg/t3code/blob/main/docs/user/faq.md); [hooks in Agent Guild](https://github.com/oddessentials/agent-guild/blob/main/docs/agent-reporting.md).
- Claude Code documentation: [desktop](https://code.claude.com/docs/en/desktop), [agent view](https://code.claude.com/docs/en/agent-view), [links](https://code.claude.com/docs/en/deep-links), [mods](https://code.claude.com/docs/en/plugins/mods/overview).
- Codex: [introduction](https://openai.com/index/introducing-the-codex-app/), [pets](https://learn.chatgpt.com/docs/pets).
- AgentCraft: [site](https://www.getagentcraft.com/), [npm registry](https://registry.npmjs.org/@idosal%2Fagentcraft).
- Names: crates.io, npm and PyPI registries, and the sites in the risk table.
