// The parts that every form is made of.
import { h } from '../dom';
import { decimalMark, t } from '../i18n';
import { unitText } from './fields';
import { isSum, parseNumber, writeNumber } from './number';

let count = 0;

export interface Row {
  element: HTMLElement;
  control: HTMLElement;
  /** Shows what is wrong with the field, or nothing. */
  problem: (message: string) => void;
  /** Marks a field that is still needed. */
  needed: (needed: boolean) => void;
  /** Shows the symbol that the formulas have for the field. */
  symbol?: (symbol: Node) => void;
}

/** Where the label stands: beside the control, above it, beside a wide control, or nowhere, for a table that names it at its head. */
export type Shape = 'stacked' | 'wide' | 'cell';

/** A label, its control and the place for a message. */
export function row(
  label: string,
  control: HTMLInputElement | HTMLSelectElement,
  around: HTMLElement,
  more: { hint?: string | undefined; optional?: boolean | undefined; shape?: Shape | undefined } = {},
): Row {
  count += 1;
  const id = `field-${count}`;
  control.id = id;
  const message = h('p', { class: 'problem', id: `${id}-problem`, role: 'alert' });
  const hint = more.hint ? h('small', { id: `${id}-hint` }, more.hint) : null;
  const symbol = h('span', { class: 'field-symbol' });
  const cell = more.shape === 'cell';
  const title = h('label', { for: id, class: cell ? 'sr-only' : null }, label);
  const about = cell ? title : h('div', { class: 'field-label' }, h('span', null, title, symbol, more.optional && h('small', null, ` ${t('optional')}`)), hint);
  control.setAttribute('aria-describedby', [hint?.id, message.id].filter(Boolean).join(' '));
  const element = h('div', { class: more.shape ? `value-row ${more.shape}` : 'value-row' }, about, around, message);
  return {
    element,
    control,
    problem: (text) => {
      message.textContent = text;
      element.classList.toggle('wrong', text !== '');
      if (text) control.setAttribute('aria-invalid', 'true');
      else control.removeAttribute('aria-invalid');
    },
    needed: (needed) => element.classList.toggle('needed', needed),
    symbol: (shown) => symbol.replaceChildren(' ', shown),
  };
}

export function select(
  options: { value: string; label: string }[],
  value: string,
  onchange: (value: string) => void,
  label?: string,
): HTMLSelectElement {
  const element = h('select', { 'aria-label': label });
  setOptions(element, options, value);
  element.addEventListener('change', () => onchange(element.value));
  return element;
}

export function setOptions(element: HTMLSelectElement, options: { value: string; label: string }[], value: string): void {
  element.replaceChildren(...options.map((option) => h('option', { value: option.value }, option.label)));
  element.value = value;
}

export function textInput(value: string, longest: number, onchange: (value: string) => void): HTMLInputElement {
  const element = h('input', { type: 'text', value, maxlength: longest, autocomplete: 'off', spellcheck: 'false' });
  element.addEventListener('input', () => onchange(element.value));
  return element;
}

/** What a number field tells: a number or a sum, nothing, or a text that is neither. */
export type Typed = { value: number } | { empty: true } | { text: string; problem: string };

/**
 * `onproblem` gets what is wrong once the field is left or the key Enter is pressed, and nothing while the user still
 * types: half a number is no mistake. A sum then gives place to its result.
 */
export function numberInput(
  start: { value?: number | undefined; text?: string | undefined },
  onchange: (typed: Typed) => void,
  onproblem: (problem: string) => void,
): HTMLInputElement {
  const shown = start.text ?? (start.value === undefined ? '' : writeNumber(start.value, decimalMark()));
  const element = h('input', { type: 'text', inputmode: 'decimal', value: shown, autocomplete: 'off', spellcheck: 'false', class: 'number' });
  element.addEventListener('input', () => {
    onproblem('');
    onchange(typed(element.value));
  });
  element.addEventListener('change', () => {
    const read = typed(element.value);
    if ('problem' in read) onproblem(read.problem);
    else if ('value' in read && isSum(element.value)) element.value = writeNumber(read.value, decimalMark());
  });
  return element;
}

export function typed(text: string): Typed {
  const parsed = parseNumber(text, decimalMark());
  if ('value' in parsed) return parsed;
  return parsed.problem === 'empty' ? { empty: true } : { text, problem: problemOf(text) };
}

/** Why a text is not a number. */
export function problemOf(text: string): string {
  const parsed = parseNumber(text, decimalMark());
  const problem = 'problem' in parsed ? parsed.problem : 'two_ways';
  if (problem === 'both') return t('bothSeparators');
  // A text that was refused in one language and is a number in the other one still has to be looked at.
  if (problem === 'two_ways') {
    const plain = ('part' in parsed && parsed.part) || text.trim();
    return t('twoWays', plain, plain.replace(/[.,]/, ''), plain.replace(/[.,]/, decimalMark()));
  }
  return t('notANumber', text.trim());
}

/** A number with the choice of its unit. */
export function withUnit(
  input: HTMLInputElement,
  units: readonly string[],
  unit: string,
  label: string,
  onchange: (unit: string) => void,
): HTMLElement {
  const only = units.length === 1;
  const options = units.map((value) => ({ value, label: unitText(value) }));
  return h(
    'div',
    { class: 'measure' },
    input,
    only ? h('span', { class: 'unit' }, unitText(unit)) : select(options, unit, onchange, t('unitOf', label)),
  );
}
