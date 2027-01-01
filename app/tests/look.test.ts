import { expect, test } from 'vitest';
import program from '../src-tauri/tauri.conf.json';
import source from '../src/coypu/source.json';
import style from '../src/styles/main.css?raw';

const texts = import.meta.glob<string>('../src/coypu/**/*.{css,svg,txt}', { query: '?raw', import: 'default', eager: true });
const fonts = import.meta.glob<string>('../src/coypu/**/*.ttf', { query: '?inline', import: 'default', eager: true });
const read = (file: string) => texts[`../src/coypu/${file}`] ?? '';

async function sha256(bytes: Uint8Array<ArrayBuffer>): Promise<string> {
  const sum = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  return [...sum].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

test('the copies from the design manual are unchanged and complete', async () => {
  const bytes = [
    ...Object.entries(texts).map(([file, text]) => [file, new TextEncoder().encode(text)] as const),
    ...Object.entries(fonts).map(([file, url]) => [file, Uint8Array.from(atob(url.split(',')[1] ?? ''), (letter) => letter.charCodeAt(0))] as const),
  ];
  const sums = await Promise.all(bytes.map(async ([file, content]) => [file.replace('../src/coypu/', ''), await sha256(content)]));
  expect(Object.fromEntries(sums)).toEqual(source.files);
});

test('the page has no colour and no size of letters of its own', () => {
  const [screen = '', print = ''] = style.replace(/\/\*.*?\*\//gs, '').split('@media print');
  for (const part of [screen, print]) expect(part.match(/#[\da-f]{3,8}\b|\b(?:rgb|hsl|lab|lch|oklab|oklch|light-dark)a?\(/gi)).toBeNull();
  // On paper letters are measured in points, as in the manual.
  expect(screen.match(/font(?:-size)?:[^;]*\b[\d.]+(?:px|pt|rem)\b[^;/]*(?=[;/])/g)?.filter((rule) => !rule.includes('var(--size-')) ?? []).toEqual([]);
});

test('every value that the style names exists', () => {
  const made = new Set([...`${read('dist/coypu.css')}${style}`.matchAll(/(--[\w-]+):/g)].map(([, name]) => name));
  const used = new Set([...style.matchAll(/var\((--[\w-]+)/g)].map(([, name]) => name));
  expect([...used].filter((name) => !made.has(name))).toEqual([]);
});

test('an icon is one drawing of plain shapes, as the page reads it', () => {
  for (const file of Object.keys(source.files).filter((file) => file.startsWith('icons/'))) {
    expect(read(file).trim(), file).toMatch(/^<svg( [\w-]+="[^"]*")+>(<(path|circle)( [\w-]+="[^"]*")+\/>)+<\/svg>$/);
  }
});

test('the first window fits the usable screen, also on Full HD at 200 %', () => {
  const [window] = program.app.windows;
  // Counts the taskbar. The title bar of Windows is a little higher than Tauri reckons, so some space stays around the window.
  expect(window?.preventOverflow).toEqual({ width: 32, height: 64 });
  // The system enforces the smallest size, so a larger one would push the window under the taskbar again.
  expect(window?.minWidth).toBeLessThanOrEqual(900);
  expect(window?.minHeight).toBeLessThanOrEqual(440);
});
