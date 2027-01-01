// The calculation sheet of an item: everything on one page, to read, print or export.
import type { Item, Outcome, Part, Step } from '../api';
import { h, sign } from '../dom';
import { exportAs } from '../files';
import { grouped, partOfResult } from '../form/fields';
import { moment, shown, stretch, t, type TextKey } from '../i18n';
import { maths } from '../maths';
import { calculating, failed, outdated } from '../notice';
import { limitsLine, limitText, tableHead, type Column } from '../results';
import { stepList, titleOf } from '../steps';
import { calculate, item, nameOf, store } from '../store';
import { methodText } from './methods';
import { command, group, itemChoice, noItems } from './ribbon';
import type { ViewFactory } from './view';

export const sheetView: ViewFactory = (frame) => {
  const paper = h('article', { class: 'paper' });

  const show = () => {
    const now = item();
    const { outcome } = store;
    if (!now || !outcome) {
      const { failure, state } = store;
      paper.replaceChildren(!now ? noItems(frame) : state === 'failed' ? failed(failure, () => void calculate()) : calculating(state === 'late'));
      return;
    }
    // The superstructure first, as in the tree.
    const finished = grouped(outcome.parts.filter(({ sheet }) => sheet), ({ type }) => type).flatMap(({ title, own }) => own.map((part) => partSheet(part, t(title))));
    paper.replaceChildren(
      h('h1', null, nameOf(now, store.index)),
      paperHead(now, outcome),
      store.state === 'late' ? outdated() : '',
      ...(finished.length > 0 ? [...checks(outcome), ...finished] : [h('p', { class: 'muted' }, t('nothingFinished'))]),
      h('p', { class: 'responsibility' }, t('check')),
    );
  };
  show();
  if (!store.outcome) void calculate();

  const title = t('sheetFiles');
  return {
    commands: [
      ...itemChoice(frame),
      group(
        t('exportGroup'),
        command(t('exportLatex'), 'export', () => void exportAs('sheet_latex'), { title }),
        command(t('exportMarkdown'), 'export', () => void exportAs('sheet_markdown'), { title }),
        command(t('print'), 'print', () => window.print()),
      ),
    ],
    element: h('div', { class: 'desk' }, paper),
    outcome: show,
  };
};

/** What somebody else needs to repeat the calculation, and how much there is to check. */
function paperHead({ element }: Item, outcome: Outcome): HTMLElement {
  const { calculation, fileName, changed, version } = store;
  const facts: [TextKey, Node | string | null][] = [
    ['head.calculation', calculation.name],
    ['head.stretch', element ? stretch(element.alignment.station_start_m, element.alignment.station_end_m) : null],
    ['head.file', fileName === null ? t('notSaved') : changed ? t('head.changed', fileName) : fileName],
    ['head.made', `${moment(new Date())}, COYPU Designer ${version}`],
    ['head.limits', limitsLine([outcome])],
  ];
  return h('dl', { class: 'facts' }, facts.flatMap(([name, text]) => (text === null ? [] : [h('dt', null, t(name)), h('dd', null, text)])));
}

function table(columns: Column[], rows: (Node | string)[][], name: string): HTMLElement {
  const cell = (content: Node | string, i: number) => h('td', { class: columns[i]?.number ? 'number' : null }, content);
  return h(
    'div',
    { class: 'table-wrap' },
    h('table', { class: `data ${name}` }, tableHead(columns), h('tbody', null, rows.map((row) => h('tr', null, row.map(cell))))),
  );
}

function checks(outcome: Outcome): HTMLElement[] {
  if (outcome.checks.length === 0) return [];
  const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
  const inOrder = grouped(outcome.checks, ({ result }) => partOfResult(result)).flatMap(({ own }) => own);
  const rows = inOrder.map((check) => [
    labels.get(check.result) ?? check.result,
    shown(check.shown_value),
    limitText(check),
    shown(check.shown_share),
    check.status === 'passed' ? t('kept') : h('span', { class: 'mark over' }, sign('warning'), t('notKept')),
    [check.source, check.note, check.warning].filter(Boolean).join('. '),
  ]);
  const columns = [
    { title: t('limitResult') },
    { title: t('value'), number: true },
    { title: t('limit'), number: true },
    { title: t('used'), number: true },
    { title: t('outcome') },
    { title: t('limitSource') },
  ];
  return [table(columns, rows, 'checks')];
}

function partSheet(part: Part, group: string): HTMLElement {
  const { sheet } = part;
  if (!sheet) return h('section');
  const steps = sheet.steps.map((step, number) => ({ step, number }));
  const given = steps.filter(({ step }) => step.origin.type === 'input' || step.origin.type === 'fixed');
  const symbols = new Map(sheet.results.map(({ key, step }) => [key, sheet.steps[step] as Step]));
  const columns = [{ title: t('symbol') }, { title: t('meaning') }, { title: t('value'), number: true }];
  return h(
    'section',
    { class: 'part' },
    h('h2', null, `${group}: ${t(part.type)}`),
    h('h3', null, t('results')),
    table(
      columns,
      part.shown.map(({ key, label, value }) => {
        const step = symbols.get(key);
        return [step ? maths(step.symbol) : '', label, shown(value)];
      }),
      'values',
    ),
    h('h3', null, t('given')),
    table(columns, given.map(({ step }) => [maths(step.symbol), titleOf(step), maths(step.value)]), 'values'),
    h('h3', null, t('steps')),
    stepList(sheet, steps.map(({ number }) => number)),
    sheet.same && h('p', { class: 'all-same' }, sign('ok'), t('allSame')),
    (part.calculation?.notes.length ?? 0) > 0 && h('ul', { class: 'notes' }, part.calculation?.notes.map((note) => h('li', null, note)) ?? []),
    h('h3', null, t('nav.methods')),
    sheet.methods.map((method) => h('div', { class: 'method' }, h('h4', null, method.title), methodText(method, false))),
  );
}
