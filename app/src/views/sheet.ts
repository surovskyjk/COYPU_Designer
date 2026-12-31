// The calculation sheet of an item: everything on one page, to read, print or export.
import type { Outcome, Part, Step } from '../api';
import { h, sign } from '../dom';
import { exportAs } from '../files';
import { shown, t } from '../i18n';
import { maths } from '../maths';
import { limitText, statusLine, tableHead, type Column } from '../results';
import { stepList, titleOf } from '../steps';
import { calculate, item, nameOf, store } from '../store';
import { methodText } from './methods';
import { command, group, itemChoice } from './ribbon';
import type { ViewFactory } from './view';

export const sheetView: ViewFactory = (frame) => {
  const paper = h('article', { class: 'paper' });

  const show = () => {
    const now = item();
    const { outcome } = store;
    if (!now || !outcome) {
      paper.replaceChildren(h('p', { class: 'muted' }, t(now ? 'calculating' : 'noItems')));
      return;
    }
    const finished = outcome.parts.filter((part) => part.sheet);
    paper.replaceChildren(
      h('p', { class: 'paper-of' }, store.calculation.name),
      h('h1', null, nameOf(now, store.index)),
      h('p', null, statusLine(outcome.status)),
      ...(finished.length > 0 ? [...checks(outcome), ...finished.map(partSheet)] : [h('p', { class: 'muted' }, t('nothingFinished'))]),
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
  const rows = outcome.checks.map((check) => [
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

function partSheet(part: Part): HTMLElement {
  const { sheet } = part;
  if (!sheet) return h('section');
  const steps = sheet.steps.map((step, number) => ({ step, number }));
  const given = steps.filter(({ step }) => step.origin.type === 'input' || step.origin.type === 'fixed');
  const symbols = new Map(sheet.results.map(({ key, step }) => [key, sheet.steps[step] as Step]));
  const columns = [{ title: t('symbol') }, { title: t('meaning') }, { title: t('value'), number: true }];
  return h(
    'section',
    { class: 'part' },
    h('h2', null, t(part.type)),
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
