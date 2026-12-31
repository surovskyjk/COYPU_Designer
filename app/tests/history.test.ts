// Taking changes back and making them again, as the page does it: change the item, then say so.
import { beforeEach, expect, test, vi } from 'vitest';
import type { Item } from '../src/api';
import { canRedo, canUndo, redo, seal, undo } from '../src/history';
import { badTexts, edited, returned, selectItem, show, store } from '../src/store';

vi.mock('../src/api', () => ({
  api: { evaluate: () => new Promise(() => {}), review: () => new Promise(() => {}), setChanged: async () => {} },
  isFailure: () => false,
}));

vi.stubGlobal('window', globalThis);

const speed = (item: Item | undefined) => ((item?.track?.['dynamic'] ?? {}) as Record<string, unknown>)['speed'];

function type(field: string, value: number): void {
  const item = store.calculation.items[store.index] as Item;
  item.track = { ...item.track, dynamic: { speed: value } };
  edited(field);
}

beforeEach(() => {
  const items: Item[] = [{ name: 'A', track: {} }, { name: 'B', track: {} }];
  show({ calculation: { format: '', version: 1, id: 'one', name: 'Line', application: { name: '', version: '' }, items }, file_name: null });
});

test('typing in one field is one change, and another one after the field was left', () => {
  expect(canUndo()).toBe(false);
  for (const value of [1, 12, 120]) type('track.dynamic.speed', value);
  seal();
  type('track.dynamic.speed', 160);
  expect(undo()).toMatchObject({ index: 0, part: 'track', field: 'track.dynamic.speed' });
  expect(speed(store.calculation.items[0])).toBe(120);
  undo();
  expect(speed(store.calculation.items[0])).toBeUndefined();
  expect([canUndo(), canRedo()]).toEqual([false, true]);
  redo();
  redo();
  expect(speed(store.calculation.items[0])).toBe(160);
  expect(canRedo()).toBe(false);
});

test('a change is taken back in the item where it was made', () => {
  type('track.dynamic.speed', 80);
  selectItem(1);
  type('track.dynamic.speed', 100);
  const place = undo();
  expect(place?.index).toBe(1);
  returned(place as NonNullable<typeof place>);
  expect(store.calculation.items.map(speed)).toEqual([80, undefined]);
  expect(undo()?.index).toBe(0);
  expect(store.calculation.items.map(speed)).toEqual([undefined, undefined]);
});

test('a removed item comes back whole, with the text that is no number', () => {
  const item = store.calculation.items[0] as Item;
  badTexts(item).set('track.rail_distance', '1,5x');
  edited('track.rail_distance');
  store.calculation.items.splice(0, 1);
  edited();
  expect(store.calculation.items).toHaveLength(1);
  undo();
  expect(store.calculation.items.map(({ name }) => name)).toEqual(['A', 'B']);
  expect(badTexts(store.calculation.items[0] as Item).get('track.rail_distance')).toBe('1,5x');
  undo();
  expect(badTexts(store.calculation.items[0] as Item).size).toBe(0);
});

test('a new change ends what could be made again, and another calculation ends everything', () => {
  type('track.dynamic.speed', 80);
  store.calculation.name = 'Other line';
  edited();
  undo();
  expect(store.calculation.name).toBe('Line');
  type('track.dynamic.speed', 90);
  expect(canRedo()).toBe(false);
  show({ calculation: { ...store.calculation, id: 'two', items: [{}] }, file_name: null });
  expect([canUndo(), canRedo()]).toEqual([false, false]);
  expect(undo()).toBeUndefined();
});
