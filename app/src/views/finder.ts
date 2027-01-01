// The field for commands: what the program can do, the fields and results of the chosen item, and the methods.
import { api, type ListedMethod } from '../api';
import { h } from '../dom';
import { PARTS } from '../form/fields';
import { partForm } from '../form/form';
import { language, shown, t, type TextKey } from '../i18n';
import { item, store, tell } from '../store';

export interface Found {
  group: TextKey;
  label: string;
  /** What stands at the right: the keys of a command, the calculation of a field, the value of a result. */
  note?: string;
  run: () => void;
}

/** Letters without their marks, so that "zemni plan" finds "zemní pláň". */
export function plain(text: string): string {
  return text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

/** What fits every word that was typed, each at the beginning of a word: first the names that begin with it. */
export function find(all: Found[], typed: string, most: number): Found[] {
  const words = plain(typed).split(/\s+/).filter(Boolean);
  const textOf = ({ label, note, group }: Found) => ` ${plain(`${label} ${group === 'finder.commands' ? '' : (note ?? '')}`).replace(/[^\p{L}\p{N}]+/gu, ' ')}`;
  const holding = (before: string) => all.filter((one) => words.every((word) => textOf(one).includes(before + word)));
  const begun = holding(' ');
  const fits = begun.length > 0 ? begun : holding('');
  const rank = ({ label }: Found) => (plain(label).startsWith(words[0] ?? '') ? 0 : 1);
  // The groups keep their order, and each its own.
  const groups = [...new Set(all.map(({ group }) => group))];
  const share = Math.max(3, Math.floor(most / groups.length));
  return groups.flatMap((group) => fits.filter((one) => one.group === group).sort((one, other) => rank(one) - rank(other)).slice(0, share));
}

let methods: { language: string; all: ListedMethod[] } | undefined;

export interface Goals {
  commands: () => Found[];
  field: (part: (typeof PARTS)[number], path: string) => void;
  result: (key: string) => void;
  method: (method: ListedMethod) => void;
}

function everything(goals: Goals): Found[] {
  const now = item();
  const parts = now ? PARTS.filter((part) => now[part]) : [];
  const fields = parts.flatMap((part) =>
    partForm(now as NonNullable<typeof now>, part, () => {})
      .places.all()
      .map(({ path, label }): Found => ({ group: 'finder.fields', label, note: t(part), run: () => goals.field(part, path) })),
  );
  const results = (store.outcome?.parts ?? []).flatMap(({ shown: list }) =>
    list.map(({ key, label, value }): Found => ({ group: 'finder.results', label, note: shown(value), run: () => goals.result(key) })),
  );
  const known = methods?.language === language() ? methods.all : [];
  return [
    ...goals.commands(),
    ...fields,
    ...results,
    ...known.map((method): Found => ({ group: 'finder.methods', label: method.title, run: () => goals.method(method) })),
  ];
}

export function finder(goals: Goals): { element: HTMLElement; focus: () => void } {
  const list = h('ul', { class: 'menu', role: 'listbox', id: 'finder-list', tabindex: '-1', hidden: true, 'aria-label': t('finder') });
  const input = h('input', {
    type: 'text',
    class: 'finder-input',
    role: 'combobox',
    placeholder: t('finder'),
    'aria-label': t('finder'),
    'aria-expanded': 'false',
    'aria-controls': 'finder-list',
    'aria-autocomplete': 'list',
    autocomplete: 'off',
    spellcheck: 'false',
  });
  let all: Found[] = [];
  let found: Found[] = [];
  let current = 0;
  let from: EventTarget | null = null;

  const mark = () => {
    list.querySelectorAll('[role="option"]').forEach((option, i) => {
      option.setAttribute('aria-selected', String(i === current));
      if (i === current) option.scrollIntoView({ block: 'nearest' });
    });
    if (found.length > 0) input.setAttribute('aria-activedescendant', `finder-${current}`);
    else input.removeAttribute('aria-activedescendant');
  };
  const show = () => {
    found = find(all, input.value, 16);
    current = 0;
    const lines: HTMLElement[] = [];
    found.forEach((one, i) => {
      if (one.group !== found[i - 1]?.group) lines.push(h('li', { class: 'group', role: 'presentation' }, t(one.group)));
      const option = h(
        'li',
        { role: 'option', id: `finder-${i}`, 'aria-selected': 'false' },
        h('div', null, h('span', { class: 'grow' }, one.label), one.note && h('span', { class: 'note' }, one.note)),
      );
      // The field keeps the focus until the choice is made.
      option.addEventListener('mousedown', (event) => event.preventDefault());
      option.addEventListener('click', () => run(one));
      lines.push(option);
    });
    list.replaceChildren(...(lines.length > 0 ? lines : [h('li', { class: 'group' }, t('nothingFor', input.value.trim()))]));
    open(true);
    mark();
  };
  const open = (now: boolean) => {
    list.hidden = !now;
    input.setAttribute('aria-expanded', String(now));
  };
  const close = () => {
    open(false);
    input.value = '';
  };
  const run = (one: Found | undefined) => {
    if (!one) return;
    close();
    input.blur();
    one.run();
  };
  const begin = () => {
    all = everything(goals);
    show();
    if (methods?.language === language()) return;
    const asked = language();
    api.methods(asked).then((made) => {
      methods = { language: asked, all: made };
      all = everything(goals);
      if (!list.hidden) show();
    }, tell);
  };
  input.addEventListener('focus', (event) => {
    from = event.relatedTarget;
    begin();
  });
  input.addEventListener('input', show);
  input.addEventListener('blur', close);
  input.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      if (list.hidden) begin();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      if (found.length > 0) current = (current + step + found.length) % found.length;
      mark();
    } else if (event.key === 'Enter') {
      run(found[current]);
    } else if (event.key === 'Escape') {
      // The first one empties the field, the second one leads back to where the user was.
      if (input.value) {
        input.value = '';
        show();
      } else if (from instanceof HTMLElement && from.isConnected && from !== document.body) {
        from.focus();
      } else {
        input.blur();
      }
    } else {
      return;
    }
    event.preventDefault();
  });
  return { element: h('div', { class: 'finder' }, input, list), focus: () => input.focus() };
}
