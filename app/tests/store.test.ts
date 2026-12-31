// Which results stand beside which item, when an answer takes longer than the next click of the user.
import { beforeEach, expect, test, vi } from 'vitest';
import type { Item, Outcome } from '../src/api';
import { calculate, edited, item, outcomeOf, selectItem, show, store } from '../src/store';

/** Every question to the Rust side, with what answers it. The answer names the item and what it held when it was asked. */
const asked = vi.hoisted(() => [] as { names: string[]; answer: () => Promise<void>; fail: () => Promise<void> }[]);
vi.mock('../src/api', () => {
  const ask = <T>(items: Item[], value: () => T) => {
    const names = items.map(({ name }) => name ?? '');
    return new Promise<T>((resolve, reject) => {
      const made = value();
      const settled = () => new Promise<void>((done) => setTimeout(done));
      asked.push({ names, answer: () => (resolve(made), settled()), fail: () => (reject(new Error('no answer')), settled()) });
    });
  };
  const gives = ({ name, track }: Item) => ({ checks: [], parts: [], of: `${name} ${String(track?.['speed'] ?? 0)}` });
  return {
    api: {
      evaluate: (one: Item) => ask([one], () => gives(one)),
      review: (items: Item[]) => ask(items, () => items.map(gives)),
      setChanged: async () => {},
    },
    isFailure: () => false,
  };
});
vi.stubGlobal('window', globalThis);

const of = (outcome: Outcome | null | undefined) => (outcome as unknown as { of: string } | null | undefined)?.of;
const next = (name: string) => asked.splice(asked.findIndex(({ names }) => names.includes(name)), 1)[0];
const answer = (name: string) => next(name)?.answer();
function drive(speed: number): void {
  (item() as Item).track = { speed };
  edited('Speed', 'track.speed');
}

beforeEach(async () => {
  asked.length = 0;
  const items: Item[] = [{ name: 'A', track: {} }, { name: 'B', track: {} }];
  show({ calculation: { format: '', version: 1, id: 'one', name: 'Line', application: { name: '', version: '' }, items }, file_name: null });
  void calculate();
  await answer('A');
  await answer('B');
  expect([of(outcomeOf(items[0] as Item)), of(outcomeOf(items[1] as Item))]).toEqual(['A 0', 'B 0']);
});

test('a late answer never stands beside another item', async () => {
  drive(80);
  void calculate();
  selectItem(1);
  expect(of(store.outcome)).toBe('B 0');
  await answer('A');
  expect(of(store.outcome)).toBe('B 0');
  selectItem(0);
  expect(of(store.outcome)).toBe('A 80');
});

test('an item that was left before its answer came is up to date when it is chosen again', async () => {
  drive(80);
  selectItem(1);
  void calculate();
  await answer('B');
  // The others are being calculated now, among them the changed one.
  selectItem(0);
  await answer('A');
  expect(of(store.outcome)).toBe('A 80');
});

test('results of an earlier input say so once the wait is long enough to be noticed', async () => {
  drive(80);
  void calculate();
  expect([store.state, of(store.outcome)]).toEqual(['now', 'A 0']);
  await new Promise((done) => setTimeout(done, 450));
  expect([store.state, of(store.outcome)]).toEqual(['late', 'A 0']);
  await answer('A');
  expect([store.state, of(store.outcome)]).toEqual(['now', 'A 80']);
});

test('a calculation that did not work leaves no old results, and the next one can work', async () => {
  drive(80);
  void calculate();
  await next('A')?.fail();
  expect([store.state, store.outcome, store.failure]).toEqual(['failed', null, 'Something went wrong. Error: no answer']);
  void calculate();
  await answer('A');
  expect([store.state, of(store.outcome)]).toEqual(['now', 'A 80']);
});
