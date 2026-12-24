// Independent count of Claude Code subagent runs over the 24 hours before a moment.
//
//   node scripts/count.mjs [--until <ISO time>] [--json <file>]
//
// Reads ~/.claude (never writes there, never opens *.key or .env files), sends nothing.
// Prints and stores numbers, ids, type names and project folder names only: no prompt, command,
// file or reply text and no task description. Written without looking at the app it is compared to.
//
// RULES
//  What is a run     One agent-<id>.jsonl under <project>/<chat>/subagents (also in workflows/wf_*).
//  Copies            A chat that is copied or forked carries its agents' files along. In a copy the
//                    lines name another chat than the folder does. Each agent id is counted once:
//                    the file whose lines name its own folder's chat; the number of dropped
//                    copies (of all times, not of the window) is printed.
//  The moment        Lines later than --until do not exist for this program. The flags of the meta
//                    file have no time of their own, so they count only when the file was written
//                    not after --until and not before the run's last line (2 s of slack): a flag
//                    older than the last line belongs to an earlier leg of a resumed agent.
//  First, last       Smallest and largest timestamp: a few lines are out of order in the files.
//                    Attachments do not begin a run: the first line can be a message that the
//                    person queued long before the agent was started.
//                    Lines without a timestamp are ignored.
//  Window            (until - 24 h, until]. In it: runs still working, and runs whose last line
//                    is inside. Journal lines carry no time, so a Workflow agent ends at its own
//                    last line as well.
//  End sign          The last thing said is a SubagentHandback call that was not refused, or a
//                    reply with stop_reason end_turn. Any later reply, or a later user line that is
//                    not a tool result (a new message, a task notification), takes the sign back:
//                    the agent was resumed.
//
//  Outcome, the first rule that fits:
//   1 stopped        stoppedByUser (valid flag).
//   2 done           Workflow agent with a result that is not null in journal.jsonl. The journal has
//                    no time: it is believed only if the run has no line after --until.
//   3 limit, failed  The last user/assistant line is an API error: "rate_limit" = limit, any other
//                    = failed. An error followed by more work is not the last word. `finished: true`
//                    does not change this: Claude Code sets it on failed runs too.
//   4 stopped        The last line is the "[Request interrupted" marker, no flag. Shown apart.
//   5 done           End sign, or `finished: true` (valid flag).
//   6 failed         Workflow agent whose journal result is null.
//   7 vanished       The chat has no live process, or the last line is older than that process, or
//                    the agent's Workflow run is over without a result of this agent.
//   8 working        Everything else, however long it has been silent (silence is shown apart).
//      A file without a single timestamp up to --until (empty, or started later) is not a run yet.
//
//  Live chat         sessions/<pid>.json whose process exists and whose startedAt is not after
//                    --until. Status is what the file says now: the past status is not stored.
//  Tokens            Of the whole run up to --until, not only of the part inside the window. Each
//                    message.id once per run, with its last usage.
//  Duration          Last line - first line, pauses between the legs of a resumed agent included;
//                    a run at work is measured up to its last line, not up to --until.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const DAY = 24 * 3600e3;
const SLACK = 2000;
const home = path.join(os.homedir(), '.claude');

// ---- arguments
let until = Date.now();
let jsonFile = null;
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  if (argv[i] === '--until') until = Date.parse(argv[++i]);
  else if (argv[i] === '--json') jsonFile = argv[++i];
  else fail(`unknown argument ${argv[i]}`);
}
if (!Number.isFinite(until)) fail('--until needs an ISO time');
if (jsonFile !== null) {
  if (!jsonFile) fail('--json needs a file');
  jsonFile = path.resolve(jsonFile);
  if (!path.relative(home, jsonFile).startsWith('..') && !path.isAbsolute(path.relative(home, jsonFile))) fail('never writes into ~/.claude');
}
const from = until - DAY;

function fail(why) {
  console.error(`count.mjs: ${why}`);
  process.exit(2);
}

// ---- small readers
function readJson(file) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch {
    return null;
  }
}
function list(dir) {
  try {
    return fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return [];
  }
}

const odd = { badLines: 0, unreadableMeta: 0, noTimestamp: 0, skippedOld: 0 };

/** Lines of a file by chunks, split on \n only (readline also splits on U+2028, legal inside JSON). */
async function* lines(file) {
  let parts = [];
  for await (const chunk of fs.createReadStream(file, { highWaterMark: 1 << 18 })) {
    let at = 0;
    for (let nl; (nl = chunk.indexOf(10, at)) !== -1; at = nl + 1) {
      parts.push(chunk.subarray(at, nl));
      yield (parts.length === 1 ? parts[0] : Buffer.concat(parts)).toString('utf8');
      parts = [];
    }
    if (at < chunk.length) parts.push(Buffer.from(chunk.subarray(at)));
  }
  if (parts.length) yield Buffer.concat(parts).toString('utf8');
}

// ---- main chats
function processExists(pid) {
  try {
    process.kill(pid, 0); // signal 0 only asks
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
}
const chats = new Map(); // chat id -> { startedAt, status }
let deadSessionFiles = 0;
for (const e of list(path.join(home, 'sessions'))) {
  const m = /^(\d+)\.json$/.exec(e.name); // never the *.key files beside them
  if (!m) continue;
  const s = readJson(path.join(home, 'sessions', e.name));
  if (!s?.sessionId) continue;
  if (!processExists(Number(m[1]))) {
    deadSessionFiles++;
    continue;
  }
  if (s.startedAt > until) continue;
  const known = chats.get(s.sessionId);
  // two processes on one chat: the earlier start keeps more runs alive, the status is the later one's
  chats.set(s.sessionId, {
    startedAt: Math.min(known?.startedAt ?? Infinity, s.startedAt),
    status: String(s.status ?? 'unknown'),
  });
}

// ---- find the runs
const found = []; // { file, project, chat, id, wf, journal, wfOver }
const root = path.join(home, 'projects');
for (const p of list(root)) {
  if (!p.isDirectory()) continue;
  for (const c of list(path.join(root, p.name))) {
    if (!c.isDirectory()) continue;
    const chatDir = path.join(root, p.name, c.name);
    walk(path.join(chatDir, 'subagents'), { project: p.name, chat: c.name, chatDir, wf: null });
  }
}
function walk(dir, ctx) {
  const entries = list(dir);
  let journal = null;
  if (ctx.wf && entries.some((e) => e.name === 'journal.jsonl')) journal = readJournal(path.join(dir, 'journal.jsonl'));
  for (const e of entries) {
    if (e.isDirectory()) {
      walk(path.join(dir, e.name), { ...ctx, wf: /^wf_/.test(e.name) ? e.name : ctx.wf });
      continue;
    }
    const m = /^agent-(.+)\.jsonl$/.exec(e.name);
    if (m) found.push({ ...ctx, file: path.join(dir, e.name), id: m[1], journal });
  }
}
/** agent id -> true (a result) or false (a null result). Results themselves are dropped at once. */
function readJournal(file) {
  const out = new Map();
  for (const l of fs.readFileSync(file, 'utf8').split('\n')) {
    if (!l.trim()) continue;
    try {
      const j = JSON.parse(l);
      if (j.type === 'result' && j.agentId) out.set(j.agentId, j.result !== null && j.result !== undefined);
    } catch {
      odd.badLines++;
    }
  }
  return out;
}

// ---- read one run
async function readRun(r) {
  const chat = chats.get(r.chat);
  const mtime = fs.statSync(r.file).mtimeMs;
  // Nothing can be written after mtime: such a run ended before the window and is not at work.
  if (mtime < from && !(chat && mtime >= chat.startedAt)) {
    odd.skippedOld++;
    return null;
  }
  let first = Infinity, firstAny = Infinity, last = -Infinity, lastAny = -Infinity;
  let end = false, word = null; // word: 'error:<kind>', 'interrupted' or null for the last message
  const handbacks = new Set();
  const usage = new Map(); // message id -> last usage

  for await (const line of lines(r.file)) {
    if (!line.trim()) continue;
    let j;
    try {
      j = JSON.parse(line);
    } catch {
      odd.badLines++; // also the half-written last line of a run at work
      continue;
    }
    const t = Date.parse(j.timestamp);
    if (!Number.isFinite(t)) continue;
    if (t > lastAny) lastAny = t;
    if (t > until) continue;
    if (t < firstAny) firstAny = t;
    if (t < first && j.type !== 'attachment') first = t;
    if (t > last) last = t;
    if (j.type !== 'assistant' && j.type !== 'user') continue;

    const content = Array.isArray(j.message?.content) ? j.message.content : [{ type: 'text', text: j.message?.content }];
    if (j.type === 'assistant') {
      const m = j.message ?? {};
      if (m.id && m.usage) usage.set(m.id, [m.usage.input_tokens, m.usage.output_tokens, m.usage.cache_creation_input_tokens, m.usage.cache_read_input_tokens].map((n) => Number(n) || 0));
      word = j.isApiErrorMessage ? `error:${j.error}` : null;
      end = !j.isApiErrorMessage && m.stop_reason === 'end_turn';
      for (const c of content) {
        if (c?.type === 'tool_use' && c.name === 'SubagentHandback') {
          handbacks.add(c.id);
          end = true;
        }
      }
    } else {
      word = null;
      const results = content.filter((c) => c?.type === 'tool_result');
      if (!results.length) end = false; // spoken to again
      if (results.some((c) => c.is_error && handbacks.has(c.tool_use_id))) end = false; // refused
      if (content.some((c) => typeof c?.text === 'string' && c.text.startsWith('[Request interrupted'))) {
        word = 'interrupted';
        end = false;
      }
    }
  }
  if (last === -Infinity) {
    odd.noTimestamp++;
    return null;
  }
  if (first === Infinity) first = firstAny;

  const metaFile = r.file.replace(/\.jsonl$/, '.meta.json');
  const meta = readJson(metaFile);
  if (!meta) odd.unreadableMeta++;
  const metaTime = meta ? fs.statSync(metaFile).mtimeMs : 0;
  const nothingLater = lastAny <= until;
  const flags = meta && nothingLater && metaTime <= until && metaTime >= last - SLACK ? meta : {};
  const result = nothingLater ? r.journal?.get(r.id) : undefined;
  const wfOver = r.wf ? fs.existsSync(path.join(r.chatDir, 'workflows', `${r.wf}.json`)) : false;

  let outcome, why;
  if (flags.stoppedByUser) [outcome, why] = ['stopped', 'flag'];
  else if (result === true) [outcome, why] = ['done', 'journal'];
  else if (word?.startsWith('error:')) [outcome, why] = word === 'error:rate_limit' ? ['limit', 'api error'] : ['failed', 'api error'];
  else if (word === 'interrupted') [outcome, why] = ['stopped', 'interrupt marker'];
  else if (end) [outcome, why] = ['done', 'end sign'];
  else if (flags.finished) [outcome, why] = ['done', 'finished flag only'];
  else if (result === false) [outcome, why] = ['failed', 'null result'];
  else if (!chat) [outcome, why] = ['vanished', 'chat not alive'];
  else if (last < chat.startedAt) [outcome, why] = ['vanished', 'older than the process'];
  else if (wfOver && nothingLater) [outcome, why] = ['vanished', 'workflow over'];
  else [outcome, why] = ['working', 'no end sign'];

  if (outcome !== 'working' && last <= from) return null;
  const sum = [0, 0, 0, 0];
  for (const u of usage.values()) u.forEach((n, i) => (sum[i] += n));
  return {
    id: r.id, project: r.project, chat: r.chat, workflow: r.wf, type: meta?.agentType ?? '(none)', outcome, why,
    first, last, replies: usage.size, input: sum[0], output: sum[1], cacheCreation: sum[2], cacheRead: sum[3],
  };
}

// ---- one file per agent id
/** Do the lines of this file name another chat than its folder? */
async function isCopy(r) {
  for await (const line of lines(r.file)) {
    try {
      const j = JSON.parse(line);
      if (j.sessionId) return j.sessionId !== r.chat;
    } catch {
      // not a whole line: look at the next one
    }
  }
  return false;
}
const perId = new Map();
for (const r of found) {
  if (!perId.has(r.id)) perId.set(r.id, []);
  perId.get(r.id).push(r);
}
let copiesDropped = 0, originalGone = 0;
const chosen = [];
for (const same of perId.values()) {
  if (same.length === 1) {
    chosen.push(same[0]);
    continue;
  }
  const originals = [];
  for (const r of same) if (!(await isCopy(r))) originals.push(r);
  if (!originals.length) originalGone++;
  // no original left: the longest copy stands for the run
  chosen.push(originals[0] ?? same.sort((a, b) => fs.statSync(b.file).size - fs.statSync(a.file).size)[0]);
  copiesDropped += same.length - 1;
}

// ---- count
const runs = [];
for (const r of chosen) {
  const run = await readRun(r);
  if (run) runs.push(run);
}
runs.sort((a, b) => (a.id < b.id ? -1 : 1));

const total = (f) => runs.reduce((s, r) => s + f(r), 0);
const tally = (f, of = runs) => {
  const m = new Map();
  for (const r of of) m.set(f(r), (m.get(f(r)) ?? 0) + 1);
  return [...m].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1));
};
const num = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
const row = (k, v) => console.log(`  ${k.padEnd(34)}${num(v).padStart(16)}`);
const iso = (t) => new Date(t).toISOString();
const count = (o) => runs.filter((r) => r.outcome === o).length;

console.log(`Window ${iso(from)} .. ${iso(until)}`);
row('runs in the window', runs.length);
for (const o of ['working', 'done', 'failed', 'limit', 'stopped', 'vanished']) row(`  ${o}`, count(o));
console.log('Tokens and time of these runs');
row('input + output + cache creation', total((r) => r.input + r.output + r.cacheCreation));
row('  input', total((r) => r.input));
row('  output', total((r) => r.output));
row('  cache creation', total((r) => r.cacheCreation));
row('cache reads (apart)', total((r) => r.cacheRead));
row('durations, seconds', Math.round(total((r) => r.last - r.first) / 1000));
row('durations, hours', Number((total((r) => r.last - r.first) / 3600e3).toFixed(2)));
console.log('By agent type');
for (const [k, v] of tally((r) => r.type)) row(k, v);
console.log('Which rule decided');
for (const [k, v] of tally((r) => `${r.outcome}: ${r.why}`)) row(k, v);
console.log('Notes');
row('Workflow agents among the runs', runs.filter((r) => r.workflow).length);
row('copies in other chats, dropped', copiesDropped);
row('ids with copies but no original', originalGone);
row('working but silent over 30 min', runs.filter((r) => r.outcome === 'working' && until - r.last > 1800e3).length);
row('vanished within the last 10 min', runs.filter((r) => r.outcome === 'vanished' && until - r.last < 600e3).length);
row('agent files found', found.length);
row('agent ids found', perId.size);
row('files too old to matter, not read', odd.skippedOld);
row('files without a line up to then', odd.noTimestamp);
row('unreadable lines / metas', odd.badLines + odd.unreadableMeta);
console.log(`Main chats, status at the time of reading (${iso(Date.now())}), not at the end of the window`);
row('live', chats.size);
const states = new Map([['busy', 0], ['idle', 0], ['waiting', 0]]);
for (const c of chats.values()) states.set(c.status, (states.get(c.status) ?? 0) + 1);
for (const [k, v] of states) row(`  ${k}`, v);
row('session files without a process', deadSessionFiles);

if (jsonFile) {
  const out = {
    from: iso(from), until: iso(until),
    runs: runs.map((r) => ({
      id: r.id, project: r.project, chat: r.chat, workflow: r.workflow, type: r.type, outcome: r.outcome, rule: r.why,
      first: iso(r.first), last: iso(r.last), replies: r.replies,
      input: r.input, output: r.output, cacheCreation: r.cacheCreation, cacheRead: r.cacheRead,
    })),
  };
  fs.writeFileSync(jsonFile, JSON.stringify(out, null, 1) + '\n');
}
