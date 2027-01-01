// The commands above the page, in groups, and what they do with the items.
import { ask, askText, button, h, icon, type IconName } from '../dom';
import { openFile, save, startNew } from '../files';
import { select } from '../form/controls';
import { t } from '../i18n';
import { empty } from '../notice';
import { badTexts, calculate, edited, firstPart, item, nameOf, selectItem, store } from '../store';
import type { Frame } from './view';

/** Commands that belong together. A line stands between two groups. */
export function group(name: string, ...content: (Node | false | undefined)[]): HTMLElement {
  return h('div', { class: 'ribbon-group', role: 'group', 'aria-label': name }, content);
}

interface More {
  /** What the command does, where its short name does not say it. */
  title?: string;
  /** Why it cannot be used now. It keeps its place and the keyboard reaches it, so that a reader hears why. */
  off?: string | false;
}

export function command(label: string, name: IconName, onclick: () => void, more: More = {}): HTMLButtonElement {
  const attributes = {
    type: 'button',
    class: 'tool',
    title: more.off || more.title,
    'aria-disabled': more.off ? 'true' : null,
    onclick: () => !more.off && onclick(),
  };
  return h('button', attributes, icon(name), h('span', null, label));
}

/** Another calculation is shown from its beginning, as after the keys. */
export async function begin(frame: Frame, action: () => Promise<boolean>): Promise<void> {
  if (await action()) frame.go('calculation');
}

/** The same on every page: the work can be saved wherever the user is. */
export function fileGroup(frame: Frame): HTMLElement {
  return group(
    t('file'),
    command(t('new'), 'file', () => void begin(frame, startNew), { title: `${t('new')} (Ctrl+N)` }),
    command(t('open'), 'open', () => void begin(frame, openFile), { title: `${t('open')} (Ctrl+O)` }),
    command(t('save'), 'save', () => void save(false), { title: `${t('save')} (Ctrl+S)` }),
    command(t('saveAs'), 'save-as', () => void save(true), { title: `${t('saveAs')} (Ctrl+Shift+S)` }),
  );
}

/** Chooses the item that a page shows. Without a choice there is nothing to show. */
export function itemChoice(frame: Frame): HTMLElement[] {
  if (store.calculation.items.length < 2) return [];
  const options = store.calculation.items.map((item, i) => ({ value: String(i), label: nameOf(item, i) }));
  const choose = (value: string) => {
    selectItem(Number(value));
    frame.renew();
    void calculate();
  };
  return [group(t('item'), h('div', { class: 'ribbon-field' }, select(options, String(store.index), choose, t('item'))))];
}

function show(frame: Frame, index: number, step: string): void {
  selectItem(index);
  store.part = firstPart(item());
  edited(step);
  frame.go('calculation');
}

export function addItem(frame: Frame): void {
  const { items } = store.calculation;
  items.push({});
  show(frame, items.length - 1, t('addItem'));
}

export function copyItem(frame: Frame): void {
  const now = item();
  if (!now) return;
  const made = structuredClone(now);
  made.name = t('copyName', nameOf(now, store.index)).slice(0, 200);
  // The reference belongs to one element of Builder; a copy is not that element.
  delete made.element;
  for (const [path, text] of badTexts(now)) badTexts(made).set(path, text);
  store.calculation.items.splice(store.index + 1, 0, made);
  show(frame, store.index + 1, t('copyItem'));
}

export async function renameItem(frame: Frame): Promise<void> {
  const now = item();
  if (!now) return;
  const texts = { cancel: t('cancel'), use: t('use') };
  const name = await askText(t('renameItem'), t('name'), now.name ?? '', texts, { empty: t('itemNumber', store.index + 1) });
  if (name === null || name === (now.name ?? '')) return;
  if (name) now.name = name;
  else delete now.name;
  edited(t('renameItem'));
  frame.renew();
}

export async function removeItem(frame: Frame): Promise<void> {
  const now = item();
  if (!now) return;
  const answer = await ask(t('removeItemTitle'), [t('removeItemText', nameOf(now, store.index))], [
    { value: 'remove', label: t('removeItem') },
    { value: 'cancel', label: t('keep') },
  ]);
  if (answer !== 'remove') return;
  store.calculation.items.splice(store.index, 1);
  show(frame, store.index, t('removeItem'));
}

export async function renameCalculation(frame: Frame): Promise<void> {
  const name = await askText(t('renameCalculation'), t('name'), store.calculation.name, { cancel: t('cancel'), use: t('use') });
  if (name === null || name === store.calculation.name) return;
  store.calculation.name = name;
  edited(t('renameCalculation'));
  frame.renew();
}

/** What stands in the place of the items while there are none. */
export function noItems(frame: Frame): HTMLElement {
  const add = button(t('addItem'), () => addItem(frame), '', 'add');
  return empty(t('noItems'), t('noItemsHint'), add, button(t('beginWithExample'), () => frame.go('examples'), 'link'));
}

/** What can be done with the items. */
export function itemGroup(frame: Frame): HTMLElement {
  const off = !item() && t('noItems');
  return group(
    t('items'),
    command(t('add'), 'add', () => addItem(frame), { title: t('addItem') }),
    command(t('copy'), 'copy', () => copyItem(frame), { title: t('copyItem'), off }),
    command(t('rename'), 'edit', () => void renameItem(frame), { title: t('renameItem'), off }),
    command(t('remove'), 'delete', () => void removeItem(frame), { title: t('removeItem'), off }),
  );
}
