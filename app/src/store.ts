// The open calculation and what the page shows of it.
import { api, isFailure, type CalculationFile, type Failure, type Item, type Opened, type Outcome, type PartName, type Theme } from './api';
import { toast } from './dom';
import { language, t } from './i18n';
import type { TextKey } from './i18n';

export type Tab = PartName | 'limits';

interface Store {
  version: string;
  theme: Theme;
  calculation: CalculationFile;
  fileName: string | null;
  changed: boolean;
  /** The number of the chosen item. */
  index: number;
  tab: Tab;
  /** What the chosen item gives; none while it is being calculated for the first time. */
  outcome: Outcome | null;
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
  theme: 'system',
  calculation: NOTHING,
  fileName: null,
  changed: false,
  index: 0,
  tab: 'track',
  outcome: null,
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

/** Marks a change of the user. */
export function edited(): void {
  edits += 1;
  if (!store.changed) {
    store.changed = true;
    void api.setChanged(true).catch(tell);
  }
  onHead();
  calculateSoon();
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
  if (edits !== written) edited();
  onHead();
}

export function show(opened: Opened): void {
  store.calculation = opened.calculation;
  store.fileName = opened.file_name;
  store.changed = false;
  store.index = 0;
  store.outcome = null;
  store.selected = {};
  const first = opened.calculation.items[0];
  store.tab = (['track', 'substructure', 'welded_rail'] as const).find((part) => first?.[part]) ?? 'track';
  void api.setChanged(false).catch(tell);
}

export function selectItem(index: number): void {
  store.index = Math.max(0, Math.min(index, store.calculation.items.length - 1));
  store.outcome = null;
}

let timer = 0;
let latest = 0;

/** Calculates after a short pause in typing. */
export function calculateSoon(): void {
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void calculate(), 150);
}

/** Calculates the chosen item. An answer that a newer question has overtaken is dropped. */
export async function calculate(): Promise<void> {
  window.clearTimeout(timer);
  const asked = (latest += 1);
  const now = item();
  if (!now) {
    store.outcome = null;
    onOutcome();
    return;
  }
  try {
    const outcome = await api.evaluate(now, language());
    if (asked !== latest) return;
    store.outcome = outcome;
    onOutcome();
  } catch (error) {
    if (asked === latest) store.outcome = null;
    tell(error);
  }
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

/** Shows a failure in the corner. */
export function tell(error: unknown): void {
  toast(failureText(error), 'error');
}
