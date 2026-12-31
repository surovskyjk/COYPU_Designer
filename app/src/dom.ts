// Small helpers for the page. Text always goes in as text and never as HTML.

export type Child = Node | string | number | null | undefined | false;
type Value = string | number | boolean | null | undefined;
type Attributes = Record<string, Value | ((event: never) => void)>;

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attributes: Attributes | null = null,
  ...children: (Child | Child[])[]
): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes ?? {})) {
    if (typeof value === 'function') {
      element.addEventListener(name.slice(2).toLowerCase(), value as unknown as EventListener);
    } else if (value !== null && value !== undefined && value !== false) {
      element.setAttribute(name, value === true ? '' : String(value));
    }
  }
  append(element, children);
  return element;
}

export function append(element: Element, children: (Child | Child[])[]): void {
  for (const child of children.flat()) {
    if (child !== null && child !== undefined && child !== false) {
      element.append(child instanceof Node ? child : String(child));
    }
  }
}

/** A sentence with symbols such as `h_e`, whose index is set below the line. */
export function prose(text: string): (Node | string)[] {
  return text.split(/(\b\p{L}_[\p{L}\d]+)/u).map((part, i) => {
    const [letter = '', index = ''] = part.split('_');
    return i % 2 === 1 ? h('span', { class: 'math-symbol' }, h('i', null, letter), h('sub', null, index)) : part;
  });
}

const SVG = 'http://www.w3.org/2000/svg';

/** An element of SVG. */
export function svg(tag: string, attributes: Record<string, string | number>, ...children: SVGElement[]): SVGElement {
  const element = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, String(value));
  element.append(...children);
  return element;
}

// The icons and signs of the COYPU design manual, as they are in its files.
const FILES = import.meta.glob<string>('./coypu/icons/**/*.svg', { query: '?raw', import: 'default', eager: true });

export type IconName =
  | 'add'
  | 'close'
  | 'copy'
  | 'delete'
  | 'down'
  | 'edit'
  | 'export'
  | 'file'
  | 'help'
  | 'open'
  | 'print'
  | 'redo'
  | 'report'
  | 'right'
  | 'save'
  | 'settings'
  | 'undo'
  | 'up';
/**
 * Warning: a limit of the user is not kept. Error: something cannot be used or has failed. Ok: something has worked.
 * In the tree of calculations, done: worked out, and every limit is kept; waiting: something is still to be entered.
 */
export type SignName = 'done' | 'error' | 'ok' | 'waiting' | 'warning';

/** Makes the elements that a file of the manual names. It holds one `svg` with shapes and nothing else, which a test checks. */
function drawing(file: string, size: number, kind: string): SVGElement {
  const [root, ...shapes] = [...(FILES[`./coypu/icons/${file}.svg`] ?? '').matchAll(/<(\w+)([^>]*)>/g)].map(([, tag = '', attributes = '']) =>
    svg(tag, Object.fromEntries([...attributes.matchAll(/([\w-]+)="([^"]*)"/g)].map(([, name, value]) => [name, value]))),
  );
  if (!root) throw new Error(`no drawing ${file}`);
  root.append(...shapes);
  for (const [name, value] of Object.entries({ width: size, height: size, class: kind, 'aria-hidden': 'true' })) root.setAttribute(name, String(value));
  return root;
}

export function icon(name: IconName, size = 20): SVGElement {
  const kind = size < 20 ? 'icon small' : 'icon';
  // The manual has no arrow up.
  return name === 'up' ? drawing('down', size, `${kind} turned`) : drawing(name, size, kind);
}

/** The sign of a state. Its colour never says anything alone: words stand beside it, for the eye or for a screen reader. */
export function sign(name: SignName): SVGElement {
  return drawing(`signs/${name}`, 16, `sign ${name}`);
}

export function button(label: string, onclick: () => void, kind = '', name?: IconName): HTMLButtonElement {
  return h('button', { type: 'button', class: `button ${kind}`.trim(), onclick }, name && icon(name, 16), label);
}

/** A button that shows only its icon; the label is for a screen reader and the tooltip. `off` says why it cannot be used now. */
export function iconButton(label: string, name: IconName, onclick: () => void, off: string | false = false): HTMLButtonElement {
  const attributes = { type: 'button', class: 'icon-button', 'aria-label': label, 'aria-disabled': off ? 'true' : null, title: off || label };
  return h('button', { ...attributes, onclick: () => !off && onclick() }, icon(name, 16));
}

/**
 * Buttons that the key Tab enters once, and in which the arrows move. A page may change them at any time. `start` finds
 * the button where Tab enters first. Gives a function that looks for it anew.
 */
export function roving(place: HTMLElement, [back, on]: [string, string], start?: string): () => void {
  const all = () => [...place.querySelectorAll('button')];
  const stop = (to?: Element | null) => {
    const buttons = all();
    const one = to ?? (start && place.querySelector(start)) ?? buttons[0];
    for (const button of buttons) button.tabIndex = button === one ? 0 : -1;
  };
  place.addEventListener('focusin', (event) => {
    const button = (event.target as Element).closest('button');
    if (button) stop(button);
  });
  place.addEventListener('keydown', (event) => {
    const buttons = all();
    const here = buttons.indexOf(event.target as HTMLButtonElement);
    const next = { [back]: here - 1, [on]: here + 1, Home: 0, End: buttons.length - 1 }[event.key];
    if (here < 0 || next === undefined) return;
    buttons[Math.max(0, Math.min(next, buttons.length - 1))]?.focus();
    event.preventDefault();
  });
  stop();
  return stop;
}

/** A docked panel: a bar with its title and, at the right, what can be done with it. */
export function panel(kind: string, title: string, body: (Child | Child[])[], tools: Child[] = []): HTMLElement {
  return h(
    'section',
    { class: `panel ${kind}`, 'aria-label': title },
    h('header', { class: 'panel-title' }, h('h2', null, title), tools),
    ...body,
  );
}

/** A line of a list of which one is chosen. */
export function entry(active: boolean, onclick: () => void, ...content: Child[]): HTMLButtonElement {
  return h('button', { type: 'button', class: 'entry', 'aria-pressed': String(active), onclick }, content);
}

let toasts: HTMLElement | null = null;

/** A short message in the corner. */
export function toast(message: string, kind: 'ok' | 'error' = 'ok'): void {
  if (!toasts) {
    toasts = h('div', { class: 'toasts', role: 'status', 'aria-live': 'polite' });
    document.body.append(toasts);
  }
  const element = h('div', { class: `toast toast-${kind}` }, sign(kind), h('span', null, message));
  // The newest good news is enough; what went wrong stays until its time is over.
  toasts.querySelector('.toast-ok')?.remove();
  toasts.append(element);
  setTimeout(() => element.remove(), kind === 'ok' ? 4500 : 9000);
}

/** A button of a dialog. The dialog stays open where `press` gives false. */
export interface Answer {
  label: string;
  kind?: string;
  press?: () => boolean | void;
}

/** A window on top of the page. The promise ends when it is closed, by a button or by Escape. `window` gets a way to close it from the code. */
export function showDialog(title: string, body: Child[], answers: Answer[], kind = '', window: { close: () => void } = { close: () => {} }): Promise<void> {
  return new Promise((resolve) => {
    const dialog = h('dialog', { class: `modal ${kind}`.trim(), 'aria-labelledby': 'dialog-title' });
    const close = () => {
      dialog.close();
      dialog.remove();
      resolve();
    };
    window.close = close;
    const press = ({ press }: Answer) => {
      if (press?.() !== false) close();
    };
    const last = answers[answers.length - 1];
    const submit = (event: Event) => {
      event.preventDefault();
      if (last) press(last);
    };
    // The key Enter in a field means the last button.
    const buttons = answers.map((answer) =>
      answer === last
        ? h('button', { type: 'submit', class: `button ${answer.kind ?? ''}`.trim() }, answer.label)
        : button(answer.label, () => press(answer), answer.kind),
    );
    dialog.append(
      h('h2', { id: 'dialog-title' }, title),
      h('form', { onsubmit: submit }, h('div', { class: 'modal-body' }, body), h('div', { class: 'modal-actions' }, buttons)),
    );
    dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      close();
    });
    document.body.append(dialog);
    dialog.showModal();
  });
}

/** A question on top of the page. Gives the value of the pressed button, or null after Escape. */
export async function ask<T extends string>(
  title: string,
  body: (Node | string)[],
  buttons: { value: T; label: string; kind?: 'main' }[],
): Promise<T | null> {
  let answer: T | null = null;
  const answers = buttons.map(({ value, label, kind }): Answer => ({ label, ...(kind && { kind }), press: () => void (answer = value) }));
  await showDialog(title, body.map((part) => (typeof part === 'string' ? h('p', null, part) : part)), answers);
  return answer;
}

/** Asks for one line of text. Gives null after Escape. `empty` says that nothing is an answer too. */
export async function askText(title: string, label: string, value: string, texts: { cancel: string; use: string }, more: { empty?: string } = {}): Promise<string | null> {
  let answer: string | null = null;
  const input = h('input', { type: 'text', id: 'dialog-text', maxlength: 200, spellcheck: 'false', autocomplete: 'off', placeholder: more.empty });
  input.value = value;
  const use = () => {
    const text = input.value.trim();
    if (!text && more.empty === undefined) {
      input.focus();
      return false;
    }
    answer = text;
    return true;
  };
  const shown = showDialog(title, [h('div', { class: 'value-row stacked' }, h('label', { for: input.id }, label), input)], [
    { label: texts.cancel },
    { label: texts.use, kind: 'main', press: use },
  ]);
  input.focus();
  input.select();
  await shown;
  return answer;
}
