// Small helpers for the page. Text always goes in as text and never as HTML.

type Child = Node | string | number | null | undefined | false;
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
    return i % 2 === 1 ? h('span', { class: 'symbol' }, h('i', null, letter), h('sub', null, index)) : part;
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

/** Icons of 24 × 24, drawn with a line. Launcher has the same. */
const ICONS = {
  calculation: 'M5 3h14v18H5zM8 7h8M8 12h.01M12 12h.01M16 12h.01M8 16.5h.01M12 16.5h.01M16 16.5h.01',
  sheet: 'M6 3h8l4 4v14H6zM14 3v4h4M9 13h6M9 17h6',
  review: 'M4 7h16M4 12h16M4 17h10M17 15l2 2 3-4',
  methods: 'M4 19V5a2 2 0 0 1 2-2h12v16H6a2 2 0 0 0-2 2 2 2 0 0 0 2 2h12M8 7h6',
  examples: 'M2 9l10-5 10 5-10 5zM6 11v5c2 2 10 2 12 0v-5M22 9v6',
  about: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM12 16v-5M12 8h.01',
  check: 'M5 12l5 5 9-10',
  cross: 'M6 6l12 12M18 6 6 18',
  warn: 'M12 3 2 21h20zM12 10v5M12 18h.01',
  plus: 'M12 5v14M5 12h14',
  trash: 'M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14',
  up: 'M12 19V5M6 11l6-6 6 6',
  down: 'M12 5v14M6 13l6 6 6-6',
  copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
  print: 'M7 9V3h10v6M7 17H4V9h16v8h-3M7 14h10v7H7z',
} as const;

export type IconName = keyof typeof ICONS;

export function icon(name: IconName, size = 18): SVGElement {
  const attributes = { viewBox: '0 0 24 24', width: size, height: size, class: 'icon', 'aria-hidden': 'true' };
  return svg('svg', attributes, svg('path', { d: ICONS[name] }));
}

export function button(label: string, onclick: () => void, kind = 'ghost', name?: IconName): HTMLButtonElement {
  return h('button', { type: 'button', class: `btn ${kind}`, onclick }, name && icon(name, 16), label);
}

/** A button that shows only its icon; the label is for a screen reader and the tooltip. */
export function iconButton(label: string, name: IconName, onclick: () => void, disabled = false): HTMLButtonElement {
  return h('button', { type: 'button', class: 'icon-btn', 'aria-label': label, title: label, disabled, onclick }, icon(name, 16));
}

let toasts: HTMLElement | null = null;

/** A short message in the corner. */
export function toast(message: string, kind: 'ok' | 'error' = 'ok'): void {
  if (!toasts) {
    toasts = h('div', { class: 'toasts', role: 'status', 'aria-live': 'polite' });
    document.body.append(toasts);
  }
  const element = h('div', { class: `toast toast-${kind}` }, icon(kind === 'ok' ? 'check' : 'warn', 16), h('span', null, message));
  // The newest good news is enough; what went wrong stays until its time is over.
  toasts.querySelector('.toast-ok')?.remove();
  toasts.append(element);
  setTimeout(() => element.remove(), kind === 'ok' ? 4500 : 9000);
}

/** A question on top of the page. Gives the value of the pressed button, or null after Escape. */
export function ask<T extends string>(
  title: string,
  body: (Node | string)[],
  buttons: { value: T; label: string; kind?: 'primary' | 'danger' | 'ghost' }[],
): Promise<T | null> {
  return new Promise((resolve) => {
    const dialog = h('dialog', { class: 'modal', 'aria-labelledby': 'dialog-title' });
    const done = (value: T | null) => {
      dialog.close();
      dialog.remove();
      resolve(value);
    };
    dialog.append(
      h('h2', { id: 'dialog-title' }, title),
      h('div', { class: 'modal-body' }, ...body.map((part) => (typeof part === 'string' ? h('p', null, part) : part))),
      h('div', { class: 'modal-actions' }, buttons.map(({ value, label, kind }) => button(label, () => done(value), kind))),
    );
    dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      done(null);
    });
    document.body.append(dialog);
    dialog.showModal();
  });
}
