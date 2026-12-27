// The page where a calculation is entered: the form on the left, the results and their steps on the right.
import type { Item, JsonObject, Outcome, Part, PartName } from '../api';
import { ask, button, h, icon } from '../dom';
import { PARTS } from '../form/fields';
import { partForm, type Form } from '../form/form';
import { limitsForm, newLimit, type LimitsForm } from '../form/limits';
import { t } from '../i18n';
import { equation } from '../maths';
import { limitText, meter, resultRows, statusPill } from '../results';
import { copyChain, partsOf, stepList, stepsOf } from '../steps';
import { calculate, edited, item, store, type Tab } from '../store';
import { fileHead, itemBar } from './head';
import type { ViewFactory } from './view';

export const calculationView: ViewFactory = (frame) => {
  const head = fileHead(frame);
  const left = h('div', { class: 'input-side' });
  const right = h('div', { class: 'result-side', 'aria-live': 'off' });
  let form: Form | null = null;
  let limits: LimitsForm | null = null;

  const openTab = (tab: Tab, focus?: string) => {
    store.tab = tab;
    showTabs();
    showForm(focus);
    showResults();
    reveal();
  };

  const tabs = h('div', { class: 'tabs', role: 'tablist' });
  const showTabs = () => {
    const now = item();
    const names: Tab[] = [...PARTS, 'limits'];
    tabs.replaceChildren(
      ...names.map((name) => {
        const active = name === store.tab;
        const used = name === 'limits' ? (now?.limits?.length ?? 0) > 0 : now?.[name] !== undefined;
        return h(
          'button',
          {
            type: 'button',
            role: 'tab',
            class: used ? 'used' : null,
            'aria-selected': String(active),
            onclick: () => openTab(name),
          },
          t(name),
        );
      }),
    );
  };

  const showForm = (focus?: string) => {
    const now = item();
    form = null;
    limits = null;
    if (!now) {
      left.replaceChildren();
      return;
    }
    const { tab } = store;
    const again = (focus?: string) => {
      const top = left.scrollTop;
      showTabs();
      showForm(focus);
      if (!focus) left.scrollTop = top;
    };
    if (tab === 'limits') {
      limits = limitsForm(now, again);
      form = limits;
      left.replaceChildren(form.element);
    } else if (now[tab]) {
      form = partForm(now, tab, again);
      left.replaceChildren(form.element, removeButton(now, tab));
    } else {
      left.replaceChildren(offer(now, tab));
    }
    mark();
    if (focus) form?.places.focus(focus);
  };

  const removeButton = (now: Item, part: PartName) =>
    button(
      t('removePart'),
      () =>
        void ask(t('removePart'), [t('removePartText', t(part))], [
          { value: 'cancel', label: t('cancel') },
          { value: 'remove', label: t('remove'), kind: 'danger' },
        ]).then((answer) => {
          if (answer !== 'remove') return;
          delete now[part];
          edited();
          openTab(part);
        }),
      'link danger',
      'trash',
    );

  /** A calculation that the item does not have yet. */
  const offer = (now: Item, part: PartName) =>
    h(
      'div',
      { class: 'offer' },
      h('h2', null, t(part)),
      h('p', { class: 'muted' }, t(`about.${part}`)),
      h('p', { class: 'hint' }, t('chooseMethodFirst')),
      h(
        'div',
        { class: 'actions' },
        button(
          t('addPart'),
          () => {
            now[part] = {};
            edited();
            openTab(part);
          },
          'primary',
          'plus',
        ),
        button(t('beginWithExample'), () => frame.go('examples')),
      ),
    );

  /** Marks the fields with what the Rust side says about them. */
  const mark = () => {
    const { outcome, tab } = store;
    if (!outcome) return;
    limits?.offer(outcome.can_have_limit);
    const part = outcome.parts.find((part) => part.type === tab);
    if (tab === 'limits') form?.places.mark(outcome.refusals, outcome.missing);
    else form?.places.mark(part?.refusals ?? [], part?.missing ?? []);
  };

  /** What is refused and what is still needed; a click leads to the field. */
  const open = (refusals: Part['refusals'], missing: string[]) => {
    const places = form?.places;
    const link = (path: string, text: string) =>
      h('button', { type: 'button', class: 'follow', onclick: () => places?.focus(path) }, text);
    const groups: HTMLElement[] = [];
    if (refusals.length > 0) {
      const list = refusals.map(({ path, message }) => h('li', null, link(path, places?.label(path) ?? path), ': ', message));
      groups.push(h('section', { class: 'card refused' }, h('h3', null, icon('cross', 16), t('wrong')), h('ul', null, list)));
    }
    if (missing.length > 0) {
      const list = missing.map((path) => h('li', null, link(path, places?.label(path) ?? path)));
      groups.push(
        h('section', { class: 'card' }, h('h3', null, t('needed')), h('ul', { class: 'chips' }, list), h('p', { class: 'hint' }, t('waiting'))),
      );
    }
    return groups;
  };

  /** Brings the chosen result into view, once the page has its size. */
  const reveal = () =>
    requestAnimationFrame(() => right.querySelector('.result.active')?.scrollIntoView({ block: 'nearest' }));

  /** Shows the results anew and leaves both lists where the reader has scrolled them. */
  const refresh = (derivationToo: boolean) => {
    if (!right.querySelector('.list-of-results')) {
      showResults();
      reveal();
      return;
    }
    const top = (name: string) => right.querySelector(name)?.scrollTop ?? 0;
    const [results, steps] = [top('.list-of-results'), top('.derivation')];
    showResults();
    right.querySelector('.list-of-results')?.scrollTo({ top: results });
    if (derivationToo) right.querySelector('.derivation')?.scrollTo({ top: steps });
  };

  const showResults = () => {
    const now = item();
    const { outcome, tab } = store;
    if (!now || (tab !== 'limits' && !now[tab])) {
      right.replaceChildren();
      return;
    }
    if (!outcome) {
      right.replaceChildren(h('p', { class: 'hint' }, t('calculating')));
      return;
    }
    if (tab === 'limits') {
      right.replaceChildren(...open(outcome.refusals, outcome.missing), ...overview(outcome));
      return;
    }
    const part = outcome.parts.find((part) => part.type === tab);
    if (!part) return;
    right.replaceChildren(...open(part.refusals, part.missing), ...partResults(now, part, outcome));
  };

  const overview = (outcome: Outcome): HTMLElement[] => {
    const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
    const rows = outcome.checks.map((check) =>
      h(
        'li',
        { class: 'result' },
        h(
          'button',
          {
            type: 'button',
            class: 'result-main',
            onclick: () => {
              const part = check.result.split('.')[0] as PartName;
              store.selected[part] = check.result;
              openTab(part);
            },
          },
          h('span', { class: 'result-label' }, labels.get(check.result) ?? check.result),
          h('strong', { class: 'result-value' }, check.shown_value),
        ),
        h(
          'div',
          { class: 'result-limits' },
          h('div', { class: 'result-limit' }, h('span', { class: 'limit' }, limitText(check)), meter(check), check.warning && h('p', { class: 'warning' }, icon('warn', 14), check.warning)),
        ),
      ),
    );
    return [
      h(
        'section',
        { class: 'card' },
        h('div', { class: 'card-head' }, h('h3', null, t('overall')), statusPill(outcome.status)),
        rows.length > 0 && h('ul', { class: 'results' }, rows),
      ),
    ];
  };

  const partResults = (now: Item, part: Part, outcome: Outcome): HTMLElement[] => {
    const { sheet } = part;
    if (!sheet || part.shown.length === 0) return [];
    // A result that a change of method took away is no longer chosen.
    let selected = store.selected[part.type];
    if (!part.shown.some(({ key }) => key === selected)) {
      const checked = outcome.checks.find((check) => part.shown.some(({ key }) => key === check.result));
      const main = outcome.can_have_limit.filter((choice) => part.shown.some(({ key }) => key === choice.key));
      selected = checked?.result ?? main[main.length - 1]?.key;
    }
    const rows = resultRows(part, outcome, {
      selected,
      onSelect: (key) => {
        store.selected[part.type] = key;
        refresh(false);
        right.querySelector<HTMLElement>('.result.active .result-main')?.focus();
      },
      onAddLimit: (key) => {
        const choice = outcome.can_have_limit.find((choice) => choice.key === key);
        const limits: JsonObject[] = [...(now.limits ?? []), newLimit(choice)];
        now.limits = limits;
        edited();
        openTab('limits', `limits[${limits.length - 1}].kind`);
      },
    });
    const label = part.shown.find(({ key }) => key === selected)?.label ?? '';
    const numbers = selected ? stepsOf(sheet, selected) : [];
    const last = sheet.steps[numbers[numbers.length - 1] ?? -1];
    const notes = part.calculation?.notes ?? [];
    return [
      h('section', { class: 'card list-of-results' }, rows),
      h(
        'section',
        { class: 'card derivation' },
        h('div', { class: 'card-head' }, h('div', null, h('span', { class: 'eyebrow' }, t('howItComes')), h('h2', null, label)), copyChain(sheet, numbers)),
        last && h('div', { class: 'final' }, equation(partsOf(last))),
        stepList(sheet, numbers, { toField: (path) => form?.places.focus(path) }),
        notes.length > 0 && h('div', { class: 'notes' }, h('h3', null, t('notes')), h('ul', null, notes.map((note) => h('li', null, note)))),
      ),
    ];
  };

  showTabs();
  showForm();
  showResults();
  reveal();
  if (!store.outcome) void calculate();

  return {
    element: h(
      'div',
      { class: 'view calculation' },
      head.element,
      itemBar(frame, true),
      tabs,
      h('div', { class: 'work' }, left, right),
      h('p', { class: 'responsibility' }, icon('warn', 14), t('check')),
    ),
    head: head.update,
    outcome: () => {
      mark();
      refresh(true);
    },
  };
};
