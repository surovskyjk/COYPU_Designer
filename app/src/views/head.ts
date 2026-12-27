// The head of the pages that belong to the open calculation: its name, its file and what can be done with it.
import { append, ask, button, h, iconButton } from '../dom';
import { openFile, save, startNew } from '../files';
import { t } from '../i18n';
import { badTexts, calculate, edited, item, nameOf, selectItem, store } from '../store';
import { select } from '../form/controls';
import type { Frame } from './view';

export interface Head {
  element: HTMLElement;
  update: () => void;
}

export function fileHead(frame: Frame): Head {
  const file = h('span', { class: 'eyebrow' });
  const name = h('input', {
    type: 'text',
    class: 'title',
    'aria-label': t('calculationName'),
    maxlength: 200,
    spellcheck: 'false',
    oninput: () => {
      // The file needs a name; an empty field keeps the last one.
      if (name.value.trim()) {
        store.calculation.name = name.value;
        edited();
      }
    },
    onchange: () => {
      name.value = store.calculation.name;
    },
  });
  name.value = store.calculation.name;
  const update = () => {
    file.replaceChildren(store.fileName ?? t('notSaved'));
    if (store.changed) file.append(h('span', { class: 'changed' }, ` • ${t('changed')}`));
    if (document.activeElement !== name) name.value = store.calculation.name;
  };
  update();
  const renewed = (action: () => Promise<boolean>) => async () => {
    if (await action()) frame.renew();
  };
  const element = h(
    'header',
    { class: 'view-head' },
    h('div', { class: 'head-name' }, file, name),
    h(
      'div',
      { class: 'head-actions' },
      button(t('new'), () => void renewed(startNew)()),
      button(t('open'), () => void renewed(openFile)()),
      button(t('saveAs'), () => void save(true)),
      button(t('save'), () => void save(false), 'primary'),
    ),
  );
  return { element, update };
}

/** Chooses an item; with `edit`, the items can be named, added and removed. */
export function itemBar(frame: Frame, edit: boolean): HTMLElement {
  const { items } = store.calculation;
  const now = item();
  const options = items.map((item, i) => ({ value: String(i), label: nameOf(item, i) }));
  const chooser = select(
    options,
    String(store.index),
    (value) => {
      selectItem(Number(value));
      frame.renew();
      void calculate();
    },
    t('item'),
  );
  const bar = h('div', { class: 'item-bar' });
  if (!edit) {
    if (items.length > 1) bar.append(h('span', { class: 'muted' }, t('item')), chooser);
    return bar;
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
  if (!now) {
    append(bar, [h('span', { class: 'muted' }, t('noItems')), button(t('addItem'), add, 'ghost small', 'plus')]);
    return bar;
  }
  const name = h('input', {
    type: 'text',
    'aria-label': t('itemName'),
    placeholder: t('itemNumber', store.index + 1),
    maxlength: 200,
    spellcheck: 'false',
    oninput: () => {
      if (name.value.trim()) now.name = name.value;
      else delete now.name;
      const option = chooser.options[store.index];
      if (option) option.textContent = nameOf(now, store.index);
      edited();
    },
  });
  name.value = now.name ?? '';
  const copy = () => {
    const made = structuredClone(now);
    made.name = t('copyName', nameOf(now, store.index)).slice(0, 200);
    // The reference belongs to one element of Builder; a copy is not that element.
    delete made.element;
    for (const [path, text] of badTexts(now)) badTexts(made).set(path, text);
    items.splice(store.index + 1, 0, made);
    show(store.index + 1);
  };
  const remove = async () => {
    const answer = await ask(t('removeItem'), [t('removeItemText', nameOf(now, store.index))], [
      { value: 'cancel', label: t('cancel') },
      { value: 'remove', label: t('remove'), kind: 'danger' },
    ]);
    if (answer !== 'remove') return;
    items.splice(store.index, 1);
    show(store.index);
  };
  append(bar, [
    items.length > 1 && chooser,
    name,
    iconButton(t('addItem'), 'plus', add),
    iconButton(t('copyItem'), 'copy', copy),
    iconButton(t('removeItem'), 'trash', () => void remove()),
    now.element &&
      h(
        'span',
        { class: 'pill', title: now.element.id },
        t('builderElement', now.element.alignment.station_start_m, now.element.alignment.station_end_m),
      ),
  ]);
  return bar;
}
