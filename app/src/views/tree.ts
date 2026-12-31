// The items of the calculation with their calculations, superstructure and substructure, and how each of them stands.
import type { Item, Outcome, PartName } from '../api';
import { h, icon, sign, type SignName } from '../dom';
import { GROUPS } from '../form/fields';
import { countKept, stretch, t } from '../i18n';
import { nameOf, outcomeOf, store } from '../store';

/** Items that the user has folded or unfolded. The others follow from how many there are. */
const folds = new WeakMap<Item, boolean>();
const FEW = 8;

export interface StateOf {
  sign: SignName;
  text: string;
}

/** How one calculation of an item stands, in a sign and in words. */
export function stateOf(item: Item, part: PartName, outcome: Outcome | undefined): StateOf {
  if (!item[part]) return { sign: 'waiting', text: t('state.none') };
  const found = outcome?.parts.find(({ type }) => type === part);
  if (!outcome || !found) return { sign: 'waiting', text: t('calculating') };
  if (found.refusals.length > 0) return { sign: 'error', text: t('wrong') };
  if (!found.calculation) return { sign: 'waiting', text: t('status.unfinished') };
  const checks = outcome.checks.filter(({ result }) => result.startsWith(`${part}.`));
  if (checks.length === 0) return { sign: 'done', text: t('state.withoutLimit') };
  const over = checks.filter(({ status }) => status !== 'passed').length;
  return { sign: over > 0 ? 'warning' : 'done', text: countKept(checks.length - over, checks.length) };
}

/** What a folded item has to say: the worst of its calculations, or nothing. */
function worstOf(item: Item): StateOf | undefined {
  const states = GROUPS.flatMap(({ parts }) => parts).map((part) => stateOf(item, part, outcomeOf(item)));
  return states.find(({ sign }) => sign === 'error') ?? states.find(({ sign }) => sign === 'warning');
}

export interface Tree {
  element: HTMLElement;
  /** Shows how the calculations stand now. */
  show: () => void;
}

export function itemTree(choose: (index: number, part?: PartName) => void): Tree {
  const { items } = store.calculation;
  const body = h('div', { class: 'tree-body' });
  const updates: (() => void)[] = [];
  const isOpen = (item: Item, index: number) => folds.get(item) ?? (items.length <= FEW || index === store.index);

  const partButton = (item: Item, index: number, part: PartName) => {
    const place = h('span', { class: 'tree-sign' });
    const note = h('small');
    const chosen = index === store.index && part === store.part;
    const attributes = { type: 'button', class: 'tree-part', 'aria-current': chosen ? 'true' : null, onclick: () => choose(index, part) };
    const update = () => {
      const { sign: name, text } = stateOf(item, part, outcomeOf(item));
      place.replaceChildren(sign(name));
      note.textContent = text;
    };
    update();
    updates.push(update);
    return h('button', attributes, place, h('span', null, h('span', { class: 'tree-name' }, t(part)), note));
  };

  const itemElement = (item: Item, index: number): HTMLElement => {
    const open = isOpen(item, index);
    const place = h('span', { class: 'tree-sign' });
    const toggle = () => {
      folds.set(item, !open);
      if (index !== store.index) {
        folds.set(item, true);
        choose(index);
        return;
      }
      const made = itemElement(item, index);
      element.replaceWith(made);
      rove();
      made.querySelector('button')?.focus();
    };
    const from = item.element && t('fromBuilder', stretch(item.element.alignment.station_start_m, item.element.alignment.station_end_m));
    const head = h(
      'button',
      { type: 'button', class: 'tree-item', 'aria-expanded': String(open), title: item.element?.id, onclick: toggle },
      icon(open ? 'down' : 'right', 16),
      h('span', null, h('b', null, nameOf(item, index)), from && h('small', null, from)),
      place,
    );
    if (!open) {
      const update = () => {
        const state = worstOf(item);
        place.replaceChildren(...(state ? [sign(state.sign), h('span', { class: 'sr-only' }, state.text)] : []));
      };
      update();
      updates.push(update);
    }
    const parts = GROUPS.map(({ title, parts }) =>
      h('div', { role: 'group', 'aria-label': t(title) }, h('h3', null, t(title)), parts.map((part) => partButton(item, index, part))),
    );
    const element = h('section', { 'aria-label': nameOf(item, index) }, head, open && parts);
    return element;
  };

  /** One stop for the key Tab, wherever the arrows have led; else a file with many items would have as many stops. */
  const rove = (to?: HTMLElement) => {
    const buttons = [...body.querySelectorAll('button')];
    const stop = to ?? body.querySelector<HTMLElement>('[aria-current]') ?? buttons[0];
    for (const button of buttons) button.tabIndex = button === stop ? 0 : -1;
  };
  body.addEventListener('focusin', (event) => rove((event.target as Element).closest('button') ?? undefined));
  body.addEventListener('keydown', (event) => {
    const buttons = [...body.querySelectorAll('button')];
    const here = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const steps: Record<string, number> = { ArrowDown: here + 1, ArrowUp: here - 1, Home: 0, End: buttons.length - 1 };
    const next = steps[event.key];
    const now = buttons[here];
    const open = now?.getAttribute('aria-expanded');
    if (next !== undefined) buttons[Math.max(0, Math.min(next, buttons.length - 1))]?.focus();
    else if ((event.key === 'ArrowRight' && open === 'false') || (event.key === 'ArrowLeft' && open === 'true')) now?.click();
    else return;
    event.preventDefault();
  });

  body.append(...(items.length > 0 ? items.map(itemElement) : [h('p', { class: 'muted' }, t('noItems'))]));
  rove();
  return {
    element: h('nav', { class: 'panel tree', 'aria-label': t('treeTitle') }, h('header', { class: 'panel-title' }, h('h2', null, t('treeTitle'))), body),
    show: () => {
      for (const update of updates) update();
    },
  };
}
