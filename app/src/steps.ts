// The steps of a calculation: the formula, the same with its values, and the result. Used by the calculation, the
// calculation sheet and the examples.
import type { Definition, Maths, Sheet, Step } from './api';
import { button, h, sign } from './dom';
import { t } from './i18n';
import { equation, latex, mathml, maths } from './maths';
import { solved, tellNews, warn } from './notice';

/** The numbers of the steps that lead to one of them, itself included, in the order of the calculation. */
export function chain(sheet: Sheet, step: number): number[] {
  const found = new Set<number>();
  const visit = (number: number) => {
    if (found.has(number)) return;
    found.add(number);
    sheet.steps[number]?.from.forEach(visit);
  };
  visit(step);
  return [...found].sort((a, b) => a - b);
}

/** Whether a step is worked out. A value of the user or of the method stands where it is used. */
export function isWorkedOut(step: Step): boolean {
  return step.origin.type !== 'input' && step.origin.type !== 'fixed';
}

/** `symbol = formula = with values = result`, without a part that only repeats the next one. */
export function partsOf(step: Step): Maths[] {
  const { origin } = step;
  const between: Maths[] = [];
  if ('shown' in origin) between.push(origin.shown);
  if ('inserted' in origin && origin.inserted.text !== step.value.text) between.push(origin.inserted);
  return [step.symbol, ...between, step.value];
}

export function titleOf(step: Step): string {
  return step.place ? `${step.meaning}, ${step.place}` : step.meaning;
}

async function copy(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    solved('copy');
    tellNews(t('copied'));
  } catch {
    warn('copy', 'error', t('copyFailed'));
  }
}

/** Every step on lines of its own, for a LaTeX document with the package amsmath. */
export function latexOf(steps: Step[]): string {
  const blocks = steps.filter((step) => step.origin.type !== 'numeric').map((step) => {
    const [symbol, ...parts] = partsOf(step).map((part) => part.latex.trim());
    const lines = parts.map((part, i) => `  ${i === 0 ? symbol : ''} &= ${part}`);
    return `% ${titleOf(step)}\n\\[\n\\begin{aligned}\n${lines.join(' \\\\\n')}\n\\end{aligned}\n\\]`;
  });
  return `${blocks.join('\n\n')}\n`;
}

export interface StepsOptions {
  /** Called when the reader follows a value back to the field where it was entered. */
  toField?: (path: string) => void;
}

/** Shows some steps of a sheet in their order, numbered from 1. */
export function stepList(sheet: Sheet, numbers: number[], options: StepsOptions = {}): HTMLElement {
  const worked = numbers.filter((number) => isWorkedOut(sheet.steps[number] as Step));
  const position = new Map(worked.map((number, i) => [number, i + 1]));
  const elements = new Map<number, HTMLElement>();

  const go = (number: number) => {
    const element = elements.get(number);
    element?.scrollIntoView({ block: 'center' });
    element?.focus();
  };

  /** Where a value comes from: another step, a field, or the method. */
  const origin = (number: number, step: Step): HTMLElement => {
    const { origin } = step;
    const at = position.get(number);
    if (at !== undefined) {
      return h('button', { type: 'button', class: 'follow', title: t('goToStep'), onclick: () => go(number) }, `(${at})`);
    }
    if (origin.type === 'input' && options.toField) {
      const { toField } = options;
      const path = `${sheet.type}.${origin.field}`;
      return h('button', { type: 'button', class: 'follow', title: t('goToField'), onclick: () => toField(path) }, t('input'));
    }
    return h('span', { class: 'muted' }, t(origin.type === 'fixed' ? 'fixed' : 'input'));
  };

  const list = h('ol', { class: 'worked-steps' });
  for (const number of worked) {
    const step = sheet.steps[number] as Step;
    const values =
      step.from.length > 0 &&
      h(
        'table',
        { class: 'where', 'aria-label': t('where') },
        h(
          'tbody',
          null,
          step.from.map((from) => {
            const used = sheet.steps[from] as Step;
            return h('tr', null, [maths(used.symbol), used.meaning, maths(used.value), origin(from, used)].map((cell) => h('td', null, cell)));
          }),
        ),
      );
    const element = h(
      'li',
      { class: 'step', tabindex: '-1' },
      h('div', { class: 'step-head' }, h('span', { class: 'step-no' }, `(${position.get(number)})`), h('h4', null, titleOf(step)), sameMark(step), copyButtons(step)),
      h('div', { class: 'step-body' }, h('div', { class: 'step-formula' }, body(step)), values),
    );
    elements.set(number, element);
    list.append(element);
  }
  return list;
}

/** Whether the formula gave the same number again. The words stand there only when it did not. */
function sameMark(step: Step): HTMLElement | null {
  if (!('same' in step.origin)) return null;
  const { same } = step.origin;
  const words = t(same ? 'same' : 'notSame');
  return h('span', { class: same ? 'mark ok' : 'mark error', title: same ? t('sameTitle') : null }, sign(same ? 'ok' : 'error'), h('span', { class: same ? 'sr-only' : null }, words));
}

function copyButtons(step: Step): HTMLElement | null {
  if (step.origin.type === 'numeric') return null;
  const parts = partsOf(step);
  const word = button(t('copyMathml'), () => void copy(mathml(parts)), 'link quiet');
  word.title = t('copyMathmlTitle');
  return h('div', { class: 'step-copy' }, button(t('copyLatex'), () => void copy(latex(parts)), 'link quiet'), word);
}

/** A button for the steps that lead to a result. */
export function copyChain(sheet: Sheet, numbers: number[]): HTMLElement {
  const steps = numbers.map((number) => sheet.steps[number] as Step).filter(isWorkedOut);
  return button(t('copyLatex'), () => void copy(latexOf(steps)), 'small');
}

function definitions(list: Definition[]): HTMLElement {
  return h(
    'ul',
    { class: 'definitions' },
    list.map(({ symbol, meaning, formula }) =>
      h('li', null, formula ? equation([symbol, formula]) : maths(symbol), ' ', h('span', null, meaning)),
    ),
  );
}

function body(step: Step): HTMLElement[] {
  const { origin } = step;
  const parts: HTMLElement[] = [equation(partsOf(step))];
  if (origin.type === 'numeric') parts.push(h('p', { class: 'how' }, origin.how));
  if (origin.type === 'sum') {
    const { columns, rows, rest } = origin.table;
    parts.push(
      definitions(origin.terms),
      h(
        'details',
        { open: rows.length <= 4 },
        h('summary', null, t('termTable')),
        h(
          'div',
          { class: 'table-wrap' },
          h(
            'table',
            { class: 'data terms' },
            h('thead', null, h('tr', null, columns.map((column) => h('th', { scope: 'col' }, maths(column))))),
            h('tbody', null, rows.map((row) => h('tr', null, row.map((value) => h('td', null, maths(value)))))),
            rest &&
              h(
                'tfoot',
                null,
                h('tr', null, h('td', { colspan: columns.length - 1 }, t('restOfSum', rest.count)), h('td', null, maths(rest.sum))),
              ),
          ),
        ),
      ),
    );
  }
  if ('helpers' in origin && origin.helpers) parts.push(h('p', { class: 'how' }, t('helper')), definitions(origin.helpers));
  return parts;
}

/** The steps of one result by its key. */
export function stepsOf(sheet: Sheet, key: string): number[] {
  const found = sheet.results.find((result) => result.key === key);
  return found ? chain(sheet, found.step) : [];
}
