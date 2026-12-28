// The page where a calculation is entered: the input on the left, the results and the steps to one of them on the right.
import type { Item, JsonObject, Outcome, Part, PartName } from '../api';
import { ask, button, h, icon, panel } from '../dom';
import { PARTS } from '../form/fields';
import { partForm, type Form } from '../form/form';
import { limitsForm, newLimit, type LimitsForm } from '../form/limits';
import { t } from '../i18n';
import { equation } from '../maths';
import { resultTable, rowsOf, statusLine, type Row } from '../results';
import { copyChain, partsOf, stepList, stepsOf } from '../steps';
import { calculate, edited, item, store, type Tab } from '../store';
import { itemGroups } from './ribbon';
import type { ViewFactory } from './view';

export const calculationView: ViewFactory = (frame) => {
  const left = h('div', { class: 'panel-body form-side' });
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
            class: used ? null : 'unused',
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
      left.replaceChildren(h('p', { class: 'muted' }, t('noItems')));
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
    );

  /** A calculation that the item does not have yet. */
  const offer = (now: Item, part: PartName) =>
    h(
      'div',
      { class: 'offer' },
      h('h3', null, t(part)),
      h('p', null, t(`about.${part}`)),
      h('p', { class: 'muted' }, t('chooseMethodFirst')),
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
      groups.push(h('div', { class: 'open refused' }, h('h3', null, icon('cross', 16), t('wrong')), h('ul', null, list)));
    }
    if (missing.length > 0) {
      const list = (places?.needed(missing) ?? missing).map((path) => h('li', null, link(path, places?.label(path) ?? path)));
      groups.push(h('div', { class: 'open' }, h('h3', null, t('needed')), h('p', { class: 'muted' }, t('waiting')), h('ul', { class: 'columns' }, list)));
    }
    return groups;
  };

  /** Brings the chosen result into view, once the page has its size. */
  const reveal = () =>
    requestAnimationFrame(() => right.querySelector('.result.active')?.scrollIntoView({ block: 'nearest' }));

  /** Shows the results anew and leaves both panels where the reader has scrolled them. */
  const refresh = (stepsToo: boolean) => {
    if (!right.querySelector('.results')) {
      showResults();
      reveal();
      return;
    }
    const top = (name: string) => right.querySelector(name)?.scrollTop ?? 0;
    const [results, steps] = [top('.list-of-results .panel-body'), top('.derivation .panel-body')];
    showResults();
    right.querySelector('.list-of-results .panel-body')?.scrollTo({ top: results });
    if (stepsToo) right.querySelector('.derivation .panel-body')?.scrollTo({ top: steps });
  };

  const showResults = () => {
    const now = item();
    const { outcome, tab } = store;
    const results = (...body: (Node | null)[]) => panel('list-of-results', t('results'), [h('div', { class: 'panel-body' }, body)]);
    if (!now || (tab !== 'limits' && !now[tab])) {
      right.replaceChildren(results());
      return;
    }
    if (!outcome) {
      right.replaceChildren(results(h('p', { class: 'muted' }, t('calculating'))));
      return;
    }
    if (tab === 'limits') {
      const rows = overview(outcome);
      const onSelect = (key: string) => {
        const part = key.split('.')[0] as PartName;
        store.selected[part] = key;
        openTab(part);
      };
      const status = h('p', { class: 'overall' }, statusLine(outcome.status));
      right.replaceChildren(
        panel('list-of-results alone', t('overall'), [
          h('div', { class: 'panel-body' }, open(outcome.refusals, outcome.missing), status, rows.length > 0 && resultTable(rows, { onSelect })),
        ]),
      );
      return;
    }
    const part = outcome.parts.find((part) => part.type === tab);
    if (!part) return;
    const { rows, steps } = partResults(now, part, outcome);
    right.replaceChildren(results(...open(part.refusals, part.missing), rows), ...steps);
  };

  /** The results of all calculations of the item that have a limit. */
  const overview = (outcome: Outcome): Row[] => {
    const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
    return outcome.checks.map((check) => ({
      key: check.result,
      label: labels.get(check.result) ?? check.result,
      value: check.shown_value,
      checks: [check],
    }));
  };

  const partResults = (now: Item, part: Part, outcome: Outcome): { rows: HTMLElement | null; steps: HTMLElement[] } => {
    const { sheet } = part;
    if (!sheet || part.shown.length === 0) return { rows: null, steps: [] };
    // A result that a change of method took away is no longer chosen.
    let selected = store.selected[part.type];
    if (!part.shown.some(({ key }) => key === selected)) {
      const checked = outcome.checks.find((check) => part.shown.some(({ key }) => key === check.result));
      const main = outcome.can_have_limit.filter((choice) => part.shown.some(({ key }) => key === choice.key));
      selected = checked?.result ?? main[main.length - 1]?.key;
    }
    const rows = resultTable(rowsOf(part, outcome), {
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
    const body = h(
      'div',
      { class: 'panel-body' },
      last && h('div', { class: 'final' }, equation(partsOf(last))),
      stepList(sheet, numbers, { toField: (path) => form?.places.focus(path) }),
      sheet.same && h('p', { class: 'all-same' }, icon('check', 14), t('allSame')),
      notes.length > 0 && h('div', { class: 'notes' }, h('h3', null, t('notes')), h('ul', null, notes.map((note) => h('li', null, note)))),
    );
    return { rows, steps: [panel('derivation', t('stepsTo', label), [body], [copyChain(sheet, numbers)])] };
  };

  showTabs();
  showForm();
  showResults();
  reveal();
  if (!store.outcome) void calculate();

  return {
    commands: itemGroups(frame),
    element: h('div', { class: 'calculation' }, tabs, h('div', { class: 'work' }, panel('input', t('inputTitle'), [left]), right)),
    outcome: () => {
      mark();
      refresh(true);
    },
  };
};
