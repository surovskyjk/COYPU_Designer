// The page where a calculation is entered: the tree of all calculations, the small section of the chosen item above its
// input, and at the right the results and the steps to one of them.
import type { Item, Outcome, Part, PartName } from '../api';
import { ask, button, h, iconButton, panel, sign } from '../dom';
import { partForm, type Form } from '../form/form';
import { openLimit } from '../form/limits';
import { countKept, t } from '../i18n';
import { equation } from '../maths';
import { resultTable, rowsOf } from '../results';
import { copyChain, partsOf, stepList, stepsOf } from '../steps';
import { calculate, edited, firstPart, item, selectItem, store } from '../store';
import { itemGroup } from './ribbon';
import { drawSection, sectionPanel } from './section';
import { itemTree } from './tree';
import type { ViewFactory } from './view';

/** Whether the small section is folded away, also after a look at another page. */
const folded = { now: false };

export const calculationView: ViewFactory = (frame) => {
  const input = h('div', { class: 'panel-body form-side' });
  const right = h('div', { class: 'result-side', 'aria-live': 'off' });
  let form: Form | null = null;

  const choose = (index: number, part?: PartName) => {
    if (index !== store.index) selectItem(index);
    store.part = part ?? firstPart(item());
    frame.renew();
    if (!store.outcome) void calculate();
  };
  const tree = itemTree(choose);

  /** The result whose steps are shown: the user's choice, or else the first with a limit, or else the last of all. */
  const chosenOf = (part: Part | undefined, outcome: Outcome | null): string | undefined => {
    if (!part || !outcome) return undefined;
    const has = (key: string | undefined) => part.shown.some((result) => result.key === key);
    const chosen = store.selected[part.type];
    // A result that a change of method took away is no longer chosen.
    if (has(chosen)) return chosen;
    const checked = outcome.checks.find((check) => has(check.result));
    const main = outcome.can_have_limit.filter((choice) => has(choice.key));
    return checked?.result ?? main[main.length - 1]?.key;
  };
  const partNow = () => store.outcome?.parts.find(({ type }) => type === store.part);

  const fold = iconButton('', 'down', () => {
    folded.now = !folded.now;
    showFold();
    section.show();
  });
  const showFold = () => {
    const label = t(folded.now ? 'section.show' : 'section.hide');
    fold.setAttribute('aria-label', label);
    fold.setAttribute('aria-expanded', String(!folded.now));
    fold.title = label;
    fold.classList.toggle('closed', folded.now);
  };
  showFold();
  const section = sectionPanel((width) => drawSection(item() ?? {}, store.outcome, chosenOf(partNow(), store.outcome), width), folded, fold);

  const showForm = (focus?: string) => {
    const now = item();
    form = null;
    if (!now) {
      input.replaceChildren(h('p', { class: 'muted' }, t('noItems')));
      return;
    }
    const { part } = store;
    const again = (focus?: string) => {
      const top = input.scrollTop;
      showForm(focus);
      section.show();
      if (!focus) input.scrollTop = top;
    };
    if (now[part]) {
      form = partForm(now, part, again);
      input.replaceChildren(form.element, removeButton(now, part));
    } else {
      input.replaceChildren(offer(now, part));
    }
    mark();
    if (focus) form?.places.focus(focus);
  };

  const removeButton = (now: Item, part: PartName) =>
    button(
      t('removePart'),
      () =>
        void ask(t('removePartTitle'), [t('removePartText', t(part))], [
          { value: 'cancel', label: t('keep') },
          { value: 'remove', label: t('removePartNow') },
        ]).then((answer) => {
          if (answer !== 'remove') return;
          delete now[part];
          edited(t('removePartNow'));
          frame.renew();
        }),
      'link quiet',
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
            edited(t('addPart'));
            frame.renew();
          },
          'main',
        ),
        button(t('beginWithExample'), () => frame.go('examples')),
      ),
    );

  /** Marks the fields with what the Rust side says about them. */
  const mark = () => {
    const part = partNow();
    if (!store.outcome || !form) return;
    form.places.mark(part?.refusals ?? [], part?.missing ?? []);
    form.outcome?.(part, chosenOf(part, store.outcome));
  };

  const editLimit = async (at: { number: number } | { result?: string }) => {
    const now = item();
    if (now && (await openLimit(now, store.outcome, at))) void calculate();
  };

  /** What is refused and what is still needed; a click leads to the field. */
  const open = (refusals: Part['refusals'], missing: string[]) => {
    const places = form?.places;
    const link = (path: string, text: string) =>
      h('button', { type: 'button', class: 'follow', onclick: () => places?.focus(path) }, text);
    const groups: HTMLElement[] = [];
    if (refusals.length > 0) {
      const list = refusals.map(({ path, message }) => h('li', null, link(path, places?.label(path) ?? path), ': ', message));
      groups.push(h('div', { class: 'open refused' }, h('h3', null, sign('error'), t('wrong')), h('ul', null, list)));
    }
    if (missing.length > 0) {
      const list = (places?.needed(missing) ?? missing).map((path) => h('li', null, link(path, places?.label(path) ?? path)));
      groups.push(h('div', { class: 'open' }, h('h3', null, t('needed')), h('p', { class: 'muted' }, t('waiting')), h('ul', { class: 'columns' }, list)));
    }
    return groups;
  };

  /** Limits that cannot be compared, such as one of a result that is no longer there. A click opens the limit. */
  const openLimits = ({ refusals, missing }: Outcome) => {
    const wrong = new Map<number, string>();
    for (const path of missing) wrong.set(Number(/\d+/.exec(path)?.[0]), t('limitUnfinished'));
    for (const { path, message } of refusals) wrong.set(Number(/\d+/.exec(path)?.[0]), message);
    if (wrong.size === 0) return null;
    const lines = [...wrong].map(([number, message]) =>
      h('li', null, h('button', { type: 'button', class: 'follow', onclick: () => void editLimit({ number }) }, `${t('limit')} ${number + 1}`), ': ', message),
    );
    return h('div', { class: 'open refused' }, h('h3', null, sign('error'), t('wrong')), h('ul', null, lines));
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
    // The table is made anew. Whoever has just set a limit in it goes on in the same line.
    const key = document.activeElement?.closest<HTMLElement>('.results tr')?.dataset['key'];
    showResults();
    const same = [...right.querySelectorAll<HTMLElement>('.results tr')].find((row) => key && row.dataset['key'] === key);
    same?.querySelector<HTMLElement>('.limit-value, .link-button, .result-main')?.focus({ preventScroll: true });
    right.querySelector('.list-of-results .panel-body')?.scrollTo({ top: results });
    if (stepsToo) right.querySelector('.derivation .panel-body')?.scrollTo({ top: steps });
  };

  const showResults = () => {
    const now = item();
    const { outcome } = store;
    const results = (...body: (Node | null)[]) => h('section', { class: 'panel list-of-results', 'aria-label': t('results') }, h('div', { class: 'panel-body' }, body));
    if (!now?.[store.part]) {
      right.replaceChildren(results(h('p', { class: 'muted' }, t('state.none'))));
      return;
    }
    if (!outcome) {
      right.replaceChildren(results(h('p', { class: 'muted' }, t('calculating'))));
      return;
    }
    const part = partNow();
    if (!part) return;
    const { rows, steps } = partResults(part, outcome);
    right.replaceChildren(results(...open(part.refusals, part.missing), openLimits(outcome), rows), ...steps);
  };

  const partResults = (part: Part, outcome: Outcome): { rows: HTMLElement | null; steps: HTMLElement[] } => {
    const { sheet } = part;
    if (!sheet || part.shown.length === 0) return { rows: null, steps: [] };
    const selected = chosenOf(part, outcome);
    const rows = resultTable(rowsOf(part, outcome), {
      selected,
      onSelect: (key) => {
        store.selected[part.type] = key;
        refresh(false);
        section.show();
        mark();
        right.querySelector<HTMLElement>('.result.active .result-main')?.focus();
      },
      onLimit: (at) => void editLimit(at),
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
      sheet.same && h('p', { class: 'all-same' }, sign('ok'), t('allSame')),
      notes.length > 0 && h('div', { class: 'notes' }, h('h3', null, t('notes')), h('ul', null, notes.map((note) => h('li', null, note)))),
    );
    return { rows, steps: [panel('derivation', t('stepsTo', label), [body], [copyChain(sheet, numbers)])] };
  };

  const { field } = store;
  store.field = '';
  showForm();
  showResults();
  if (!store.outcome) void calculate();

  return {
    commands: [itemGroup(frame)],
    actions: [{ label: t('addLimit'), run: () => void editLimit({}) }],
    element: h('div', { class: 'calculation' }, tree.element, h('div', { class: 'input-side' }, section.element, panel('entry-panel', t('inputTitle'), [input])), right),
    shown: () => {
      if (field) form?.places.focus(field);
      reveal();
    },
    outcome: () => {
      tree.show();
      mark();
      section.show();
      refresh(true);
    },
  };
};

/** How the limits of an item are kept, for the line at the bottom. */
export function limitsLine(outcome: Outcome): string {
  const { checks, parts, missing, refusals } = outcome;
  const line = countKept(checks.filter(({ status }) => status === 'passed').length, checks.length);
  // The limits of what is unfinished are not among them, so the line must not sound like the whole.
  const unfinished = missing.length > 0 || refusals.length > 0 || parts.some(({ calculation }) => !calculation);
  return unfinished ? `${line}, ${t('someUnfinished')}` : line;
}
