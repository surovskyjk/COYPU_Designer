// Copies the shared look from a clone of COYPU_UI and makes the icons of the program from its logo.
//
//   npm run look -- <folder with a clone of COYPU_UI>
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const app = fileURLToPath(new URL('..', import.meta.url));
const copies = join(app, 'src', 'coypu');
const [manual] = process.argv.slice(2);
if (!manual) throw new Error('name the folder with a clone of COYPU_UI');

const git = (...args) => execFileSync('git', ['-C', manual, ...args], { encoding: 'utf8' }).trim();
if (git('status', '--porcelain')) throw new Error('the clone of COYPU_UI has changes of its own');

const list = join(copies, 'source.json');
const files = Object.keys(JSON.parse(readFileSync(list, 'utf8')).files).sort();
const sums = files.map((file) => {
  mkdirSync(dirname(join(copies, file)), { recursive: true });
  copyFileSync(join(manual, file), join(copies, file));
  return [file, createHash('sha256').update(readFileSync(join(copies, file))).digest('hex')];
});
const { version } = JSON.parse(readFileSync(join(manual, 'tokens', 'coypu.tokens.json'), 'utf8'));
const source = { repository: 'https://github.com/surovskyjk/COYPU_UI', version, commit: git('rev-parse', 'HEAD'), files: Object.fromEntries(sums) };
writeFileSync(list, `${JSON.stringify(source, null, 2)}\n`);

/** The pictures in an .ico file: their entry in the list at its beginning, and their data. */
function readIco(file) {
  const all = readFileSync(file);
  return Array.from({ length: all.readUInt16LE(4) }, (_, i) => {
    const entry = Buffer.from(all.subarray(6 + 16 * i, 22 + 16 * i));
    const [length, start] = [entry.readUInt32LE(8), entry.readUInt32LE(12)];
    return { size: entry[0] || 256, entry, data: all.subarray(start, start + length) };
  });
}

function writeIco(file, pictures) {
  const head = Buffer.from([0, 0, 1, 0, pictures.length, 0]);
  let start = head.length + 16 * pictures.length;
  for (const { entry, data } of pictures) {
    entry.writeUInt32LE(start, 12);
    start += data.length;
  }
  writeFileSync(file, Buffer.concat([head, ...pictures.map(({ entry }) => entry), ...pictures.map(({ data }) => data)]));
}

// The logo has a drawing of its own for small sizes. Tauri makes a whole set from each, and every size is taken from its drawing.
const work = mkdtempSync(join(tmpdir(), 'coypu-icons-'));
const icons = join(app, 'src-tauri', 'icons');
try {
  for (const drawing of ['icon', 'icon-small', 'icon-16']) {
    const from = join(copies, 'logo', drawing, 'designer.svg');
    execFileSync(process.execPath, [join(app, 'node_modules', '@tauri-apps', 'cli', 'tauri.js'), 'icon', from, '-o', join(work, drawing)], { stdio: 'ignore' });
  }
  for (const name of ['128x128.png', '128x128@2x.png', 'icon.png', 'icon.icns']) copyFileSync(join(work, 'icon', name), join(icons, name));
  copyFileSync(join(work, 'icon-small', '32x32.png'), join(icons, '32x32.png'));
  const drawing = (size) => (size <= 16 ? 'icon-16' : size <= 32 ? 'icon-small' : 'icon');
  const sizes = readIco(join(work, 'icon', 'icon.ico')).map(({ size }) => size);
  writeIco(
    join(icons, 'icon.ico'),
    sizes.map((size) => readIco(join(work, drawing(size), 'icon.ico')).find((picture) => picture.size === size)),
  );
} finally {
  rmSync(work, { recursive: true, force: true });
}
console.log(`${files.length} files of version ${version}`);
