// What the page and the Rust side must agree on.
import { expect, test } from 'vitest';
import rust from '../../crates/sheet/src/mathml.rs?raw';
import build from '../src-tauri/build.rs?raw';
import capabilities from '../src-tauri/capabilities/default.json';
import main from '../src-tauri/src/main.rs?raw';
import page from '../src/api.ts?raw';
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
