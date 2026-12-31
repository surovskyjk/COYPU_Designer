// The open calculation and what the page shows of it.
import { api, isFailure, type Accent, type CalculationFile, type Failure, type Item, type Opened, type Outcome, type PartName, type Theme } from './api';
import { language, t } from './i18n';
import type { TextKey } from './i18n';
import { forget, note, remember, type Place } from './history';
import { warn } from './notice';

interface Store {
  version: string;
  theme: Theme;
  accent: Accent;
  calculation: CalculationFile;
  fileName: string | null;
  changed: boolean;
  /** The number of the chosen item. */
  index: number;
  /** The calculation of it that is shown. */
  part: PartName;
  /** What the chosen item gives; none while it is being calculated for the first time. */
  outcome: Outcome | null;
  /**
   * How that stands. `now`: it belongs to the input, or will in a moment. `late`: the input has changed since, and the new
   * results take a while. `failed`: the calculation did not work, so there are none.
   */
  state: 'now' | 'late' | 'failed';
  /** Why it did not work. */
  failure: string;
  /** The field that the page shows first when it is made next. */
  field: string;
  /** The result whose steps are shown, by calculation. */
  selected: Partial<Record<PartName, string>>;
}

const NOTHING: CalculationFile = {
  format: '',
  version: 0,
  id: '',
  name: '',
  application: { name: '', version: '' },
  items: [],
};

export const store: Store = {
  version: '',
  theme: 'light',
  accent: 'blue',
  calculation: NOTHING,
  fileName: null,
  changed: false,
  index: 0,
  part: 'track',
  outcome: null,
  state: 'now',
  failure: '',
  field: '',
  selected: {},
};

/** Texts in fields that are not numbers. The file has no place for them, so they live here, by item and by place. */
const texts = new WeakMap<Item, Map<string, string>>();

export function badTexts(item: Item): Map<string, string> {
  let known = texts.get(item);
  if (!known) {
    known = new Map();
    texts.set(item, known);
  }
  return known;
}

/** Every text that is not a number, in all items. */
export function allBadTexts(): string[] {
  return store.calculation.items.flatMap((item) => [...badTexts(item).values()]);
}

export function item(): Item | undefined {
  return store.calculation.items[store.index];
}

export function nameOf(item: Item, index: number): string {
  return item.name?.trim() || t('itemNumber', index + 1);
}

type Listener = () => void;
let onOutcome: Listener = () => {};
let onHead: Listener = () => {};

/** The window hears when results arrive and when the name, the file or the mark for unsaved changes does. */
export function listen(outcome: Listener, head: Listener): void {
  onOutcome = outcome;
  onHead = head;
}

let edits = 0;

/** Marks a change of the user. Changes of one field that follow each other are taken back together. */
export function edited(step: string, field = ''): void {
  // A command that asks first ends with three dots; what it has done does not.
  note(field, step.replace(/…$/, ''));
  changed();
}

function changed(): void {
  edits += 1;
  const now = item();
  if (now) stale.add(now);
  if (!store.changed) {
    store.changed = true;
    void api.setChanged(true).catch(tell);
  }
  onHead();
  calculateSoon();
}

/** Goes to the place where a change was taken back or made again. */
export function returned({ index, part, field }: Place): void {
  selectItem(index);
  store.part = part;
  store.field = field;
  changed();
}

/** The number of changes so far: a file holds those made before it was written. */
export function editCount(): number {
  return edits;
}

/** Takes over what saving has changed. `edits` is the number of changes that the file holds. */
export function isSaved(saved: Opened, written: number): void {
  store.calculation.id = saved.calculation.id;
  store.calculation.application = saved.calculation.application;
  store.fileName = saved.file_name;
  store.changed = false;
  // What was typed while the dialog was open is not in the file.
  if (edits !== written) changed();
  onHead();
}

export function show(opened: Opened): void {
  store.calculation = opened.calculation;
  store.fileName = opened.file_name;
  store.changed = false;
  store.index = 0;
  store.outcome = null;
  arrived('now');
  store.selected = {};
  store.field = '';
  const first = opened.calculation.items[0];
  store.part = firstPart(first);
  forget();
  void api.setChanged(false).catch(tell);
}

/** The calculation of an item that is shown first. */
export function firstPart(item: Item | undefined): PartName {
  return (['track', 'substructure', 'welded_rail'] as const).find((part) => item?.[part]) ?? 'track';
}

export function selectItem(index: number): void {
  store.index = Math.max(0, Math.min(index, store.calculation.items.length - 1));
  const now = item();
  store.outcome = (now && outcomes.get(now)) ?? null;
  arrived('now');
  // It was left before the answer to its last change came.
  if (now && stale.has(now)) calculateSoon();
  remember();
}

/** Counts the changes of language, after which every answer is of no use. */
let generation = 0;
/** What the items gave when they were calculated last. */
const outcomes = new WeakMap<Item, Outcome>();
/** Items that were changed since. */
const stale = new WeakSet<Item>();

export function outcomeOf(item: Item): Outcome | undefined {
  return outcomes.get(item);
}

/** Calculates every other item that needs it, for the overview of all of them. */
export async function calculateOthers(): Promise<void> {
  const others = store.calculation.items.filter((one) => one !== item() && (!outcomes.has(one) || stale.has(one)));
  if (others.length === 0) return;
  const [asked, made] = [generation, edits];
  try {
    const found = await api.review(others, language());
    // After a change in the meantime the next calculation asks again.
    if (asked !== generation || made !== edits) return;
    others.forEach((one, i) => {
      const outcome = found[i];
      if (outcome) outcomes.set(one, outcome);
      stale.delete(one);
    });
    // One of them may have been chosen in the meantime.
    const now = item();
    if (now && others.includes(now)) {
      store.outcome = outcomes.get(now) ?? null;
      arrived('now');
    }
    onOutcome();
  } catch (error) {
    tell(error);
  }
}

/** Labels and messages come from the Rust side in a language; in another one they are asked for anew. */
export function forgetOutcomes(): void {
  generation += 1;
  store.outcome = null;
  arrived('now');
  for (const item of store.calculation.items) outcomes.delete(item);
}

let timer = 0;
let latest = 0;

/** A wait that people do not notice is not worth a word. */
const NOTICED = 400;
let waiting = 0;

/** From now on the results do not belong to the input. */
function awaits(): void {
  waiting ||= window.setTimeout(() => {
    store.state = 'late';
    onOutcome();
  }, NOTICED);
}

function arrived(state: Store['state'], failure = ''): void {
  window.clearTimeout(waiting);
  waiting = 0;
  Object.assign(store, { state, failure });
}

/** Calculates after a short pause in typing. */
export function calculateSoon(): void {
  awaits();
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void calculate(), 150);
}

/** Calculates the chosen item. An answer that a newer question has overtaken is dropped. */
export async function calculate(): Promise<void> {
  window.clearTimeout(timer);
  const asked = (latest += 1);
  const made = edits;
  const now = item();
  if (!now) {
    store.outcome = null;
    arrived('now');
    onOutcome();
    return;
  }
  awaits();
  try {
    const outcome = await api.evaluate(now, language());
    if (asked !== latest) return;
    outcomes.set(now, outcome);
    // The user may have gone to another item in the meantime, whose results are other ones.
    if (now === item()) {
      store.outcome = outcome;
      // While the user goes on typing, the next answer is on its way.
      if (made === edits) arrived('now');
    }
    if (made === edits) stale.delete(now);
    onOutcome();
  } catch (error) {
    if (asked === latest && now === item()) {
      store.outcome = null;
      arrived('failed', failureText(error));
      onOutcome();
    }
  }
  void calculateOthers();
}

const KNOWN: Record<Failure['code'], TextKey> = {
  refused: 'failure.refused',
  unknown_document: 'failure.unknown_document',
  read: 'failure.read',
  write: 'failure.write',
  changed_on_disk: 'failure.changed_on_disk',
  exists: 'failure.exists',
  is_open: 'failure.is_open',
  dialog: 'failure.dialog',
};

export function failureText(error: unknown): string {
  if (!isFailure(error)) return t('failure.other', String(error));
  const more = error.refusals.slice(0, 5).map(({ path, message }) => (path ? `${path}: ${message}` : message));
  return [t(KNOWN[error.code], error.detail), ...more].join('\n').trim();
}

/** Shows a failure above the work. */
export function tell(error: unknown): void {
  warn('other', 'error', failureText(error));
}
