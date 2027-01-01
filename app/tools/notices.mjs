// Writes THIRD_PARTY_NOTICES.md: what the Windows build contains besides this repository, with the texts of the licences.
// Run after a change of Cargo.lock, package-lock.json or a font in src/coypu: npm run notices
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const text = (path) => readFileSync(path, 'utf8').replaceAll('\r\n', '\n').trim();
const byName = (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : a.version < b.version ? -1 : 1);

/** The crates that are compiled into the app; those that only help to build it are left out. */
function crates() {
  const args = ['metadata', '--format-version=1', '--locked', '--filter-platform=x86_64-pc-windows-msvc'];
  const metadata = JSON.parse(execFileSync('cargo', args, { cwd: root, maxBuffer: 2 ** 26, encoding: 'utf8' }));
  const packages = new Map(metadata.packages.map((one) => [one.id, one]));
  const nodes = new Map(metadata.resolve.nodes.map((one) => [one.id, one]));
  const found = new Set();
  const visit = (id) => {
    if (found.has(id)) return;
    found.add(id);
    for (const { pkg, dep_kinds: kinds } of nodes.get(id).deps) if (kinds.some(({ kind }) => kind === null)) visit(pkg);
  };
  visit(metadata.packages.find(({ name }) => name === 'coypu-designer-app').id);
  return [...found]
    .map((id) => packages.get(id))
    .filter(({ source }) => source !== null)
    .map(({ name, version, license, repository, manifest_path: manifest }) => ({ name, version, license, repository, folder: dirname(manifest) }))
    .sort(byName);
}

/** The npm packages whose files the page contains. */
function modules() {
  const { dependencies } = JSON.parse(text(join(root, 'app', 'package.json')));
  return Object.keys(dependencies)
    .map((name) => {
      const folder = join(root, 'app', 'node_modules', name);
      const { version, license } = JSON.parse(text(join(folder, 'package.json')));
      return { name, version, license, folder };
    })
    .sort(byName);
}

/** The fonts that lie in the repository itself. */
function fonts() {
  const folder = join(root, 'app', 'src', 'coypu', 'fonts');
  return [{ name: 'IBM Plex Sans', version: '3.006', license: 'OFL-1.1', folder }];
}

const LICENCE_FILE = /^(licen[cs]e|copying|copyright|notice|ofl|unlicense)/i;

/** Every text once, with the packages that carry it. */
function licences(all) {
  const texts = new Map();
  for (const { name, version, folder } of all) {
    const files = readdirSync(folder, { withFileTypes: true }).filter((entry) => entry.isFile() && LICENCE_FILE.test(entry.name));
    for (const { name: file } of files.sort(byName)) {
      const content = text(join(folder, file));
      if (!texts.has(content)) texts.set(content, new Set());
      texts.get(content).add(`${name} ${version}`);
    }
  }
  return texts;
}

const table = (all) => all.map(({ name, version, license }) => `| ${name} | ${version} | ${license} |`).join('\n');
const [rust, npm] = [crates(), [...fonts(), ...modules()].sort(byName)];
const missing = [...rust, ...npm].filter(({ license }) => !license);
if (missing.length > 0) throw new Error(`no licence is named by ${missing.map(({ name }) => name).join(', ')}`);

const found = licences([...npm, ...rust]);
const withText = new Set([...found.values()].flatMap((names) => [...names]));
const without = [...npm, ...rust].map(({ name, version }) => `${name} ${version}`).filter((one) => !withText.has(one));
const texts = [...found].map(
  ([content, names]) => `### ${[...names].join(', ')}\n\n~~~text\n${content}\n~~~\n`,
);
const document = `# Third-party notices

COYPU Designer is under the MIT licence, see LICENSE. The app for Windows contains the components below, each under its own
licence. \`app/tools/notices.mjs\` writes this file from the lock files and the fonts in
\`app/src/coypu\`; do not change it by hand.

Crates under MPL-2.0 are used unchanged. Their source is on [crates.io](https://crates.io).

## Fonts and packages of the page (${npm.length})

| Package | Version | Licence |
|---|---|---|
${table(npm)}

## Rust crates (${rust.length})

| Crate | Version | Licence |
|---|---|---|
${table(rust)}

## Texts of the licences

These packages name their licence but bring no text of it: ${without.join(', ') || 'none'}.

${texts.join('\n')}`;
writeFileSync(join(root, 'THIRD_PARTY_NOTICES.md'), document);
console.log(`${npm.length} packages, ${rust.length} crates, ${texts.length} texts`);
