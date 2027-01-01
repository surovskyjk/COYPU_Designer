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

// The icons and signs of the COYPU design manual, as they are in its files.
const FILES = import.meta.glob<string>('./coypu/icons/**/*.svg', { query: '?raw', import: 'default', eager: true });

export type IconName = 'add' | 'copy' | 'delete' | 'down' | 'export' | 'file' | 'open' | 'print' | 'report' | 'save' | 'up' | keyof typeof OWN;
/** Warning: a limit of the user is not kept. Error: something cannot be used or has failed. Ok: something has worked. */
export type SignName = 'error' | 'ok' | 'warning';

/** The manual has no icons for the choice of colours yet, so these stay until that choice has its own window. */
const OWN = {
  system: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 4v16M15 5v14M18 7.5v9',
  light: 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2',
  dark: 'M20 14a8 8 0 1 1-10-10 7 7 0 0 0 10 10z',
} as const;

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
  // The manual has the arrow down alone.
  if (name === 'up') return drawing('down', size, 'icon turned');
  if (!(name in OWN)) return drawing(name, size, 'icon');
  const line = { fill: 'none', stroke: 'currentColor', 'stroke-width': 1.75, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' };
  const attributes = { viewBox: '0 0 24 24', width: size, height: size, class: 'icon', 'aria-hidden': 'true', ...line };
  return svg('svg', attributes, svg('path', { d: OWN[name as keyof typeof OWN] }));
}

/** The sign of a state. Its colour never says anything alone: words stand beside it, for the eye or for a screen reader. */
export function sign(name: SignName): SVGElement {
  return drawing(`signs/${name}`, 16, `sign ${name}`);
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
  const element = h('div', { class: `toast toast-${kind}` }, sign(kind), h('span', null, message));
  // The newest good news is enough; what went wrong stays until its time is over.
  toasts.querySelector('.toast-ok')?.remove();
  toasts.append(element);
  setTimeout(() => element.remove(), kind === 'ok' ? 4500 : 9000);
}

/** A question on top of the page. Gives the value of the pressed button, or null after Escape. */
export function ask<T extends string>(
  title: string,
  body: (Node | string)[],
  buttons: { value: T; label: string; kind?: 'primary' }[],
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
