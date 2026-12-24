// Collects the licences of everything that ends up inside the exe into one text, which the
// program shows with --licenses.
//
//   node scripts/licences.mjs           writes crates/app/THIRD-PARTY.txt
//   node scripts/licences.mjs --check   fails if that file is not up to date
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const root = path.join(import.meta.dirname, '..');
const target = path.join(root, 'crates/app/THIRD-PARTY.txt');
const platform = 'x86_64-pc-windows-msvc';
const cargo = (...args) =>
  execFileSync('cargo', args, { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });

// The tree knows what is linked in; build scripts and macros only run on the way.
const tree = cargo('tree', '--locked', '-p', 'blotfolk', '-e', 'normal,no-proc-macro',
  '--target', platform, '--prefix', 'none', '-f', '{p}');
const linked = new Set(tree.split('\n').map((l) => l.split(' ').slice(0, 2).join(' ')));
const metadata = JSON.parse(cargo('metadata', '--locked', '--format-version', '1',
  '--filter-platform', platform));
const crates = metadata.packages
  .filter((p) => p.source && linked.has(`${p.name} v${p.version}`))
  .sort((a, b) => (`${a.name} ${a.version}` < `${b.name} ${b.version}` ? -1 : 1));

const read = (file) => fs.readFileSync(file, 'utf8').replace(/\r\n?/g, '\n').trim();
const texts = new Map();
const missing = [];
for (const crate of crates) {
  const folder = path.dirname(crate.manifest_path);
  const files = fs.readdirSync(folder).sort();
  const legal = files.filter((f) => /^(licen[cs]e|copying|notice)/i.test(f) &&
    fs.statSync(path.join(folder, f)).isFile());
  // Where there is a choice, MIT is taken: the shortest one.
  const mit = /\bOR\b/.test(crate.license) && !/\bAND\b/.test(crate.license) && legal.filter((f) => /mit/i.test(f));
  const taken = mit && mit.length ? [...mit, ...legal.filter((f) => /^notice/i.test(f))] : legal;
  // The Boost licence does not ask for its text next to a compiled program.
  if (!taken.length && crate.license !== 'BSL-1.0') missing.push(`${crate.name} ${crate.version} (${crate.license})`);
  for (const file of taken) {
    const text = read(path.join(folder, file));
    if (!texts.has(text)) texts.set(text, []);
    texts.get(text).push(`${crate.name} ${crate.version}`);
  }
}
if (missing.length) {
  console.error(`no licence text in: ${missing.join(', ')}`);
  process.exit(1);
}

// The standard library: its own code under the plain MIT text, tables of Unicode in it under
// the licence of Unicode. Both texts lie in crates that are needed for the build anyway.
const std = 'the standard library of Rust';
for (const [name, file] of [['itoa', 'LICENSE-MIT'], ['unicode-ident', 'LICENSE-UNICODE']]) {
  const crate = metadata.packages.find((p) => p.name === name);
  const text = read(path.join(path.dirname(crate.manifest_path), file));
  texts.set(text, [...(texts.get(text) ?? []), std]);
}

const line = '-'.repeat(78);
const out = [
  'Blotfolk is under the MIT licence. These libraries are inside of the program:',
  '',
  ...crates.map((c) => `  ${c.name} ${c.version}, ${c.license}, ${c.repository ?? 'crates.io'}`),
  '',
  `and ${std}, (MIT OR Apache-2.0) AND Unicode-3.0, https://github.com/rust-lang/rust`,
  ...[...texts].flatMap(([text, users]) => ['', line, users.join(', '), line, '', text]),
  '',
].join('\n');

if (process.argv.includes('--check')) {
  const known = fs.existsSync(target) ? fs.readFileSync(target, 'utf8').replace(/\r\n/g, '\n') : '';
  if (known !== out) {
    console.error('crates/app/THIRD-PARTY.txt is out of date: node scripts/licences.mjs');
    process.exit(1);
  }
} else {
  fs.writeFileSync(target, out);
}
console.log(`${crates.length} libraries, ${texts.size} texts, ${out.length} characters`);
