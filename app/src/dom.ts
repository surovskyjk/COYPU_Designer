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

/** Icons of 24 × 24, drawn with a line. Most are those of COYPU Builder and COYPU, so that a command looks the same there. */
const ICONS = {
  new: 'M6 3h8l4 4v14H6zM12 11v6M9 14h6',
  open: 'M3 7h6l2 2h10v10H3z',
  save: 'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM7 3v6h10V3M7 21v-7h10v7',
  saveAs: 'M12 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v6M7 3v5h6V3M18 14v7M14.5 17.5h7',
  copy: 'M10 8h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-8a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2zM16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2',
  trash: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5',
  export: 'M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3M12 4v11M8 11l4 4 4-4',
  report: 'M5 3h9l5 5v13H5zM14 3v5h5M9 13h6M9 17h6',
  print: 'M7 9V3h10v6M7 17H4V9h16v8h-3M7 14h10v7H7z',
  system: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 4v16M15 5v14M18 7.5v9',
  light: 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2',
  dark: 'M20 14a8 8 0 1 1-10-10 7 7 0 0 0 10 10z',
  check: 'M5 12l5 5 9-10',
  cross: 'M6 6l12 12M18 6 6 18',
  warn: 'M12 3 2 21h20zM12 10v5M12 18h.01',
  plus: 'M12 5v14M5 12h14',
  up: 'M12 19V5M6 11l6-6 6 6',
  down: 'M12 5v14M6 13l6 6 6-6',
} as const;

export type IconName = keyof typeof ICONS;

export function icon(name: IconName, size = 18): SVGElement {
  const attributes = { viewBox: '0 0 24 24', width: size, height: size, class: 'icon', 'aria-hidden': 'true' };
  return svg('svg', attributes, svg('path', { d: ICONS[name] }));
}

export function button(label: string, onclick: () => void, kind = '', name?: IconName): HTMLButtonElement {
  return h('button', { type: 'button', class: `btn ${kind}`.trim(), onclick }, name && icon(name, 16), label);
}

/** A button that shows only its icon; the label is for a screen reader and the tooltip. */
export function iconButton(label: string, name: IconName, onclick: () => void, disabled = false): HTMLButtonElement {
  return h('button', { type: 'button', class: 'icon-btn', 'aria-label': label, title: label, disabled, onclick }, icon(name, 16));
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
  buttons: { value: T; label: string; kind?: 'primary' | 'danger' }[],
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
