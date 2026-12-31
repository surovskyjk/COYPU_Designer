// The commands above the page, in groups with their names below, as in COYPU and COYPU Builder.
import { append, ask, h, icon, type IconName } from '../dom';
import { openFile, save, startNew } from '../files';
import { select } from '../form/controls';
import { stretch, t } from '../i18n';
import { badTexts, calculate, edited, item, nameOf, selectItem, store } from '../store';
import type { Frame } from './view';

export function group(caption: string, ...content: (Node | false | undefined)[]): HTMLElement {
  return h(
    'div',
    { class: 'ribbon-group', role: 'group', 'aria-label': caption },
    h('div', { class: 'ribbon-commands' }, content),
    h('div', { class: 'ribbon-caption', 'aria-hidden': 'true' }, caption),
  );
}

interface More {
  /** What the command does, where its short name does not say it. */
  title?: string;
  disabled?: boolean;
  /** For a command that is one of several states. */
  pressed?: boolean;
}

export function command(label: string, name: IconName, onclick: () => void, more: More = {}): HTMLButtonElement {
  const pressed = more.pressed === undefined ? null : String(more.pressed);
  const attributes = { type: 'button', class: 'command', title: more.title, disabled: more.disabled, 'aria-pressed': pressed, onclick };
  return h('button', attributes, icon(name, 20), h('span', null, label));
}

/** The same on every page: the work can be saved wherever the user is. */
export function fileGroup(frame: Frame): HTMLElement {
  // Another calculation is shown from its beginning, as after the keys.
  const begin = (action: () => Promise<boolean>) => async () => {
    if (await action()) frame.go('calculation');
  };
  return group(
    t('file'),
    command(t('new'), 'file', () => void begin(startNew)(), { title: `${t('new')} (Ctrl+N)` }),
    command(t('open'), 'open', () => void begin(openFile)(), { title: `${t('open')} (Ctrl+O)` }),
    command(t('save'), 'save', () => void save(false), { title: `${t('save')} (Ctrl+S)` }),
    command(t('saveAs'), 'save', () => void save(true), { title: `${t('saveAs')} (Ctrl+Shift+S)` }),
  );
}

function chooser(frame: Frame): HTMLSelectElement {
  const options = store.calculation.items.map((item, i) => ({ value: String(i), label: nameOf(item, i) }));
  return select(
    options,
    String(store.index),
    (value) => {
      selectItem(Number(value));
      frame.renew();
      void calculate();
    },
    t('item'),
  );
}

/** Chooses the item that a page shows. Without a choice there is nothing to show. */
export function itemChoice(frame: Frame): HTMLElement[] {
  if (store.calculation.items.length < 2) return [];
  return [group(t('item'), h('div', { class: 'ribbon-fields' }, chooser(frame)))];
}

/** The names of the calculation and of the chosen item, and what can be done with the items. */
export function itemGroups(frame: Frame): HTMLElement[] {
  const { items } = store.calculation;
  const now = item();
  const choose = chooser(frame);

  const calculationName = h('input', { type: 'text', id: 'calculation-name', maxlength: 200, spellcheck: 'false' });
  calculationName.value = store.calculation.name;
  calculationName.addEventListener('input', () => {
    // The file needs a name; an empty field keeps the last one.
    if (!calculationName.value.trim()) return;
    store.calculation.name = calculationName.value;
    edited();
  });
  calculationName.addEventListener('change', () => {
    calculationName.value = store.calculation.name;
  });
  const names = h('div', { class: 'ribbon-fields named' }, h('label', { for: 'calculation-name' }, t('nav.calculation')), calculationName);
  if (now) {
    const itemName = h('input', { type: 'text', id: 'item-name', placeholder: t('itemNumber', store.index + 1), maxlength: 200, spellcheck: 'false' });
    itemName.value = now.name ?? '';
    itemName.addEventListener('input', () => {
      if (itemName.value.trim()) now.name = itemName.value;
      else delete now.name;
      const option = choose.options[store.index];
      if (option) option.textContent = nameOf(now, store.index);
      edited();
    });
    append(names, [h('label', { for: 'item-name' }, t('item')), itemName]);
  }

  const show = (index: number) => {
    selectItem(index);
    edited();
    frame.renew();
  };
  const add = () => {
    items.push({});
    show(items.length - 1);
  };
  const copy = () => {
    if (!now) return;
    const made = structuredClone(now);
    made.name = t('copyName', nameOf(now, store.index)).slice(0, 200);
    // The reference belongs to one element of Builder; a copy is not that element.
    delete made.element;
    for (const [path, text] of badTexts(now)) badTexts(made).set(path, text);
    items.splice(store.index + 1, 0, made);
    show(store.index + 1);
  };
  const remove = async () => {
    if (!now) return;
    const answer = await ask(t('removeItemTitle'), [t('removeItemText', nameOf(now, store.index))], [
      { value: 'cancel', label: t('keep') },
      { value: 'remove', label: t('removeItem') },
    ]);
    if (answer !== 'remove') return;
    items.splice(store.index, 1);
    show(store.index);
  };

  const element = now?.element;
  const about =
    element &&
    h('small', { title: element.id }, t('builderElement', stretch(element.alignment.station_start_m, element.alignment.station_end_m)));
  return [
    group(t('names'), names),
    group(
      t('items'),
      (items.length > 1 || about) && h('div', { class: 'ribbon-fields' }, items.length > 1 && choose, about),
      command(t('add'), 'add', add, { title: t('addItem') }),
      command(t('copy'), 'copy', copy, { title: t('copyItem'), disabled: !now }),
      command(t('remove'), 'delete', () => void remove(), { title: t('removeItem'), disabled: !now }),
    ),
  ];
}
