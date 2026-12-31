// What the program says about its own work. What has worked stands in the line at the bottom until something else
// happens. What has failed, or needs a look, stays above the work until it is solved or closed; nothing goes away by itself.
import { button, h, iconButton, sign } from './dom';
import { t } from './i18n';

let line: HTMLElement | null = null;
let above: HTMLElement | null = null;
/** The place in the line at the bottom. */
export const news = () => (line ??= h('span', { class: 'status-step', role: 'status' }));
/** The place above the work. */
export const messages = () => (above ??= h('div', { class: 'messages' }));

/** A button that goes away when it is pressed hands the keyboard to the page, not to nothing. */
const leaving = (press: () => void) => () => {
  document.querySelector('main')?.focus({ preventScroll: true });
  press();
};

/** What a message is about. A new one takes the place of the last about the same, and success takes it away. */
export type Topic = 'open' | 'save' | 'export' | 'copy' | 'other';

export interface Way {
  label: string;
  press: () => void;
}

const shown = new Map<Topic, HTMLElement>();

export function tellNews(text: string): void {
  news().textContent = text;
}

/** Shows a message with ways to go on. Its first line says what has happened. */
export function warn(topic: Topic, kind: 'warning' | 'error', text: string, ways: Way[] = []): void {
  solved(topic);
  // The line at the bottom may still tell of an earlier success.
  tellNews('');
  const [first = '', ...rest] = text.split('\n');
  const message = h(
    'div',
    { class: `message ${kind}`, role: kind === 'error' ? 'alert' : 'status' },
    sign(kind),
    h(
      'div',
      { class: 'grow' },
      h('b', null, first),
      rest.map((line) => h('div', null, line)),
      ways.length > 0 && h('div', { class: 'actions' }, ways.map(({ label, press }) => button(label, press, 'link'))),
    ),
    iconButton(t('close'), 'close', leaving(() => solved(topic))),
  );
  shown.set(topic, message);
  messages().append(message);
}

export function solved(topic: Topic): void {
  shown.get(topic)?.remove();
  shown.delete(topic);
}

/** What stands in a place that has nothing to show yet: what to do first, and ways to do it. */
export function empty(title: string, text: string, ...ways: HTMLElement[]): HTMLElement {
  return h('div', { class: 'empty' }, h('b', null, title), text && h('span', { class: 'soft' }, text), ways.length > 0 && h('div', { class: 'actions' }, ways));
}

/** What stands in the place of results that could not be worked out. */
export function failed(text: string, again: () => void): HTMLElement {
  return h('div', { class: 'empty', role: 'alert' }, h('b', { class: 'mark error' }, sign('error'), t('calculationFailed')), h('span', { class: 'soft' }, text), button(t('again'), leaving(again)));
}

/** What stands in the place of results until they come. A wait that people do not notice shows no words. */
export function calculating(noticed = false): HTMLElement {
  const text = h('p', { class: 'muted', role: 'status' }, noticed && t('calculating'));
  if (!noticed) setTimeout(() => (text.textContent = t('calculating')), 400);
  return text;
}

/** The old results stay in view, but nobody should take them for those of the input. */
export function outdated(): HTMLElement {
  return h('div', { class: 'outdated', role: 'status' }, sign('outdated'), h('div', null, t('outdated')));
}
