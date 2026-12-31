// Undo and redo. A state holds the text of every item that was ever chosen; the others cannot have changed.
import type { Item, PartName } from './api';
import { badTexts, item, store } from './store';

interface Entry {
  item: Item;
  /** What the item held, or nothing while nobody had chosen it. */
  text: string | undefined;
}

/** Where a change was made, so that taking it back can show the place. */
export interface Place {
  index: number;
  part: PartName;
  field: string;
  /** What the change was, in the words of the page. */
  step: string;
}

interface State extends Place {
  name: string;
  entries: Entry[];
}

/** Older states are forgotten. */
const LONGEST = 200;

/** What an item holds now, and what it held when it was first chosen. */
const latest = new WeakMap<Item, string>();
const first = new WeakMap<Item, string>();
let past: State[] = [];
let now: State | undefined;
let future: State[] = [];
/** While true, more typing in the same field belongs to the same change. */
let open = false;

const write = (item: Item): string => JSON.stringify([item, [...badTexts(item)]]);

function record(field: string, step: string): State {
  remember();
  const before = now?.entries ?? [];
  const entries = store.calculation.items.map((item, i) => {
    const text = latest.get(item);
    const same = before[i];
    return same?.item === item && same.text === text ? same : { item, text };
  });
  return { name: store.calculation.name, index: store.index, part: store.part, field, step, entries };
}

/** Takes note of the chosen item before the user can change it. */
export function remember(): void {
  const chosen = item();
  if (!chosen) return;
  const text = write(chosen);
  latest.set(chosen, text);
  if (!first.has(chosen)) first.set(chosen, text);
}

/** Another calculation is open: nothing of the last one can come back. */
export function forget(): void {
  past = [];
  future = [];
  now = record('', '');
  open = false;
}

/** Takes note of a change that was just made. */
export function note(field: string, step: string): void {
  const state = record(field, step);
  if (now && !(open && field && field === now.field && state.index === now.index)) {
    past.push(now);
    if (past.length > LONGEST) past.shift();
  }
  now = state;
  future = [];
  open = true;
}

/** The user has left the field. What is typed there later is another change. */
export function seal(): void {
  open = false;
}

/** The name of the change that would be taken back or made again, or nothing where there is none. */
export const nextUndo = (): string | undefined => (past.length > 0 ? now?.step : undefined);
export const nextRedo = (): string | undefined => future[future.length - 1]?.step;

function restore(state: State): void {
  store.calculation.name = state.name;
  store.calculation.items = state.entries.map(({ item, text }) => {
    const wanted = text ?? first.get(item);
    if (wanted === undefined || wanted === latest.get(item)) return item;
    const [made, texts] = JSON.parse(wanted) as [Item, [string, string][]];
    for (const [path, typed] of texts) badTexts(made).set(path, typed);
    latest.set(made, wanted);
    first.set(made, wanted);
    return made;
  });
  now = state;
  open = false;
}

/** Takes the last change back and tells where it was. */
export function undo(): Place | undefined {
  const [state, undone] = [past.pop(), now];
  if (!state || !undone) return undefined;
  future.push(undone);
  restore(state);
  return undone;
}

/** Makes the change again that was taken back last. */
export function redo(): Place | undefined {
  const state = future.pop();
  if (!state || !now) return undefined;
  past.push(now);
  restore(state);
  return state;
}
