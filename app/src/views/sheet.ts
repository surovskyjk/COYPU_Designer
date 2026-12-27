// The calculation sheet of an item: everything on one page, to read, print or export.
import type { Outcome, Part, Step } from '../api';
import { button, h, icon } from '../dom';
import { exportAs } from '../files';
import { t } from '../i18n';
import { maths } from '../maths';
import { limitText, statusPill } from '../results';
import { stepList, titleOf } from '../steps';
import { calculate, item, nameOf, store } from '../store';
import { fileHead, itemBar } from './head';
import { methodCard } from './methods';
import type { ViewFactory } from './view';

export const sheetView: ViewFactory = (frame) => {
  const head = fileHead(frame);
  const paper = h('div', { class: 'paper' });

  const show = () => {
    const now = item();
    const { outcome } = store;
    if (!now || !outcome) {
      paper.replaceChildren(h('p', { class: 'hint' }, t(now ? 'calculating' : 'noItems')));
      return;
    }
    const finished = outcome.parts.filter((part) => part.sheet);
    paper.replaceChildren(
      h('div', { class: 'card-head' }, h('h1', null, nameOf(now, store.index)), statusPill(outcome.status)),
      h('p', { class: 'responsibility' }, icon('warn', 14), t('check')),
      ...(finished.length > 0 ? [...checks(outcome), ...finished.map(partSheet)] : [h('p', { class: 'hint' }, t('nothingFinished'))]),
    );
  };
  show();
  if (!store.outcome) void calculate();

  return {
    element: h(
      'div',
      { class: 'view sheet' },
      head.element,
      itemBar(frame, false),
      h(
        'div',
        { class: 'sheet-tools' },
        h('p', { class: 'lead' }, t('sheetLead')),
        h(
          'div',
          { class: 'actions' },
          button(t('exportLatex'), () => void exportAs('sheet_latex')),
          button(t('exportMarkdown'), () => void exportAs('sheet_markdown')),
          button(t('print'), () => window.print(), 'ghost', 'print'),
          h('small', { class: 'hint' }, t('sheetFiles')),
        ),
      ),
      paper,
    ),
    head: head.update,
    outcome: show,
  };
};

/** A value that keeps its unit on the same line. */
function whole(value: string): HTMLElement {
  return h('span', { class: 'whole' }, value);
}

function table(columns: string[], rows: (Node | string)[][], name: string): HTMLElement {
  return h(
    'div',
    { class: 'table-wrap' },
    h(
      'table',
      { class: `data ${name}` },
      h('thead', null, h('tr', null, columns.map((column) => h('th', { scope: 'col' }, column)))),
      h('tbody', null, rows.map((row) => h('tr', null, row.map((cell) => h('td', null, cell))))),
    ),
  );
}

function checks(outcome: Outcome): HTMLElement[] {
  if (outcome.checks.length === 0) return [];
  const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
  const rows = outcome.checks.map((check) => [
    labels.get(check.result) ?? check.result,
    whole(check.shown_value),
    whole(limitText(check)),
    whole(check.shown_share),
    t(check.status === 'passed' ? 'kept' : 'notKept'),
    [check.source, check.note, check.warning].filter(Boolean).join('. '),
  ]);
  return [table([t('limitResult'), t('value'), t('limit'), t('used'), t('outcome'), t('limitSource')], rows, 'checks')];
}

function partSheet(part: Part): HTMLElement {
  const { sheet } = part;
  if (!sheet) return h('section');
  const steps = sheet.steps.map((step, number) => ({ step, number }));
  const given = steps.filter(({ step }) => step.origin.type === 'input' || step.origin.type === 'fixed');
  const symbols = new Map(sheet.results.map(({ key, step }) => [key, sheet.steps[step] as Step]));
  return h(
    'section',
    { class: 'part' },
    h('h2', null, t(part.type)),
    h('h3', null, t('results')),
    table(
      [t('symbol'), t('meaning'), t('value')],
      part.shown.map(({ key, label, value }) => {
        const step = symbols.get(key);
        return [step ? maths(step.symbol) : '', label, whole(value)];
      }),
      'values',
    ),
    h('h3', null, t('given')),
    table(
      [t('symbol'), t('meaning'), t('value')],
      given.map(({ step }) => [maths(step.symbol), titleOf(step), maths(step.value)]),
      'values',
    ),
    h('h3', null, t('steps')),
    stepList(sheet, steps.map(({ number }) => number)),
    sheet.same && h('p', { class: 'mark ok' }, icon('check', 14), t('allSame')),
    (part.calculation?.notes.length ?? 0) > 0 && h('ul', { class: 'notes' }, part.calculation?.notes.map((note) => h('li', null, note)) ?? []),
    h('h3', null, t('nav.methods')),
    sheet.methods.map((method) => methodCard(method, false)),
  );
}
