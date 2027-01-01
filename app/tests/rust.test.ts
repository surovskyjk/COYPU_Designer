// What the page and the Rust side must agree on.
import { expect, test } from 'vitest';
import words from '../../crates/sheet/src/language/texts.rs?raw';
import rust from '../../crates/sheet/src/mathml.rs?raw';
import build from '../src-tauri/build.rs?raw';
import capabilities from '../src-tauri/capabilities/default.json';
import main from '../src-tauri/src/main.rs?raw';
import page from '../src/api.ts?raw';
import { cs } from '../src/i18n/cs';
import { de } from '../src/i18n/de';
import { en, type TextKey } from '../src/i18n/en';
import { ATTRIBUTES, TAGS } from '../src/maths';

function list(source: string, name: string): string[] {
  const found = new RegExp(`${name}[^=]*= [&]?\\[([^\\]]*)\\]`).exec(source);
  return [...(found?.[1] ?? '').matchAll(/"([^"]+)"/g)].map((match) => match[1] as string);
}

test('the page makes the elements that the formulas need, and no others', () => {
  expect(list(rust, 'TAGS')).not.toEqual([]);
  expect([...TAGS].sort()).toEqual(list(rust, 'TAGS').sort());
  expect([...ATTRIBUTES].sort()).toEqual([...list(rust, 'ATTRIBUTES'), 'displaystyle'].sort());
});

test('the page calls exactly the commands that the window may use', () => {
  const called = [...page.matchAll(/invoke<[^(]*\('([a-z_]+)'/g)].map((match) => match[1] as string).sort();
  const allowed = capabilities.permissions
    .filter((permission) => permission.startsWith('allow-'))
    .map((permission) => permission.slice('allow-'.length).replaceAll('-', '_'))
    .sort();
  const handled = [...main.matchAll(/commands::([a-z_]+),/g)].map((match) => match[1] as string).sort();
  expect(called.length).toBeGreaterThan(10);
  expect(allowed).toEqual(called);
  expect(handled).toEqual(called);
  expect(list(build, 'COMMANDS').sort()).toEqual(called);
});

test('the window has no other power than to hear that it is about to close', () => {
  const others = capabilities.permissions.filter((permission) => !permission.startsWith('allow-'));
  expect(others.sort()).toEqual(['core:event:allow-listen', 'core:event:allow-unlisten']);
});

/** The page names these otherwise than the Rust side: the first is short for the tree, the second agrees with another noun. */
const OWN_WORDS = ['track', 'under_layers.none'];

test('one thing has one name on the page, in the calculation sheet and in the report', () => {
  const text = String.raw`\s*"((?:[^"\\]|\\.)*)",?\s*`;
  const known = new Map([...words.matchAll(new RegExp(String.raw`\[${text}${text}${text}\]`, 'g'))].map(([, first = '', ...rest]) => [first.toLowerCase(), rest]));
  expect(known.size).toBeGreaterThan(250);
  const shared = (Object.keys(en) as TextKey[]).filter((key) => known.has(en[key].toLowerCase()) && !OWN_WORDS.includes(key));
  expect(shared).toContain('limit');
  for (const key of shared) expect([cs[key], de[key]].map((name) => name.toLowerCase()), key).toEqual(known.get(en[key].toLowerCase())?.map((name) => name.toLowerCase()));
});
