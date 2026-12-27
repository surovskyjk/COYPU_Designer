import '@fontsource-variable/inter';
import '@fontsource-variable/jetbrains-mono';
import '@fontsource/stix-two-math/math-400.css';
import './styles/main.css';

import { api, type Language } from './api';
import { append, h, icon, svg, type IconName } from './dom';
import { closeWindow, openFile, save, startNew } from './files';
import { language, LANGUAGES, setLanguage, systemLanguage, t } from './i18n';
import { calculate, failureText, listen, show, store, tell } from './store';
import { aboutView } from './views/about';
import { calculationView } from './views/calculation';
import { examplesView } from './views/examples';
import { methodsView } from './views/methods';
import { reviewView } from './views/review';
import { sheetView } from './views/sheet';
import type { Frame, PageName, View, ViewFactory } from './views/view';

const PAGES: Record<PageName, { view: ViewFactory; icon: IconName }> = {
  calculation: { view: calculationView, icon: 'calculation' },
  sheet: { view: sheetView, icon: 'sheet' },
  review: { view: reviewView, icon: 'review' },
  methods: { view: methodsView, icon: 'methods' },
  examples: { view: examplesView, icon: 'examples' },
  about: { view: aboutView, icon: 'about' },
};

const app = document.getElementById('app') as HTMLElement;
const main = h('main', { id: 'main', class: 'main', tabindex: '-1' });
let page: PageName = 'calculation';
let view: View | undefined;

const frame: Frame = {
  go: (next) => {
    page = next;
    showShell();
    main.scrollTop = 0;
  },
  renew: () => showPage(),
};

function showPage(): void {
  view = PAGES[page].view(frame);
  main.replaceChildren(view.element);
  main.dataset['page'] = page;
}

function logo(): SVGElement {
  return svg(
    'svg',
    { viewBox: '0 0 64 64', width: 34, height: 34, 'aria-hidden': 'true' },
    svg('rect', { x: 2, y: 2, width: 60, height: 60, rx: 16, fill: '#0e1a38' }),
    svg('path', { d: 'M46 18a20 20 0 1 0 0 28', fill: 'none', stroke: '#3a5a92', 'stroke-width': 12, 'stroke-dasharray': '2 4' }),
    svg('path', { d: 'M46 13a24 24 0 1 0 0 38', fill: 'none', stroke: '#f5c400', 'stroke-width': 2.6 }),
    svg('path', { d: 'M46 23a14 14 0 1 0 0 18', fill: 'none', stroke: '#f5c400', 'stroke-width': 2.6 }),
    svg('circle', { cx: 46, cy: 18, r: 4.5, fill: '#a78bfa' }),
  );
}

function showShell(): void {
  const names = Object.keys(PAGES) as PageName[];
  const links = names.map((name) =>
    h(
      'button',
      { type: 'button', class: name === page ? 'active' : null, 'aria-current': name === page ? 'page' : null, title: t(`nav.${name}`), onclick: () => frame.go(name) },
      icon(PAGES[name].icon, 19),
      h('span', null, t(`nav.${name}`)),
    ),
  );
  const languages = (Object.keys(LANGUAGES) as Language[]).map((name) => {
    const active = name === language();
    return h(
      'button',
      { type: 'button', class: active ? 'active' : null, 'aria-pressed': String(active), title: LANGUAGES[name].name, onclick: () => void change(name) },
      name.toUpperCase(),
    );
  });
  const skip = h('button', { type: 'button', class: 'skip', onclick: () => main.focus() }, t('skip'));
  app.replaceChildren();
  append(app, [
    skip,
    h(
      'aside',
      { class: 'sidebar' },
      h('div', { class: 'brand' }, logo(), h('span', { class: 'brand-text' }, h('strong', null, 'COYPU'), h('small', null, 'Designer'))),
      h('nav', { class: 'nav', 'aria-label': t('menu') }, links),
      h(
        'div',
        { class: 'sidebar-foot' },
        h('div', { class: 'lang-switch', role: 'group', 'aria-label': t('language') }, languages),
        h('span', { class: 'version' }, store.version),
      ),
    ),
    main,
  ]);
  showPage();
}

async function change(next: Language): Promise<void> {
  setLanguage(next);
  // Labels, formulas and messages come from the Rust side in the new language.
  store.outcome = null;
  showShell();
  await api.saveSettings(next).catch(tell);
}

/** The keys that every program has for its files. */
function shortcut(event: KeyboardEvent): void {
  if (!(event.ctrlKey || event.metaKey) || event.altKey || document.querySelector('dialog[open]')) return;
  const act = async () => {
    switch (event.key.toLowerCase()) {
      case 's':
        return void (await save(event.shiftKey));
      case 'o':
        if (await openFile()) frame.go('calculation');
        return;
      case 'n':
        if (await startNew()) frame.go('calculation');
        return;
    }
  };
  if ('son'.includes(event.key.toLowerCase())) {
    event.preventDefault();
    void act();
  }
}

/** The web view can load the page anew, by a key and by its menu. That would drop the user's work, so both are off. */
function stay(event: KeyboardEvent | MouseEvent): void {
  const reload =
    event instanceof KeyboardEvent
      ? event.key === 'F5' || ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'r')
      : !(event.target as Element).closest('input') && !getSelection()?.toString();
  if (reload) event.preventDefault();
}

async function start(): Promise<void> {
  const { version, settings, opened, failure } = await api.start();
  setLanguage(settings.language ?? systemLanguage(navigator.languages));
  store.version = version;
  if (opened) {
    show(opened);
  } else {
    const made = await api.create(t('newName'));
    made.calculation.items = [{}];
    show(made);
  }
  listen(
    () => view?.outcome?.(),
    () => view?.head?.(),
  );
  document.addEventListener('keydown', shortcut);
  document.addEventListener('keydown', stay);
  document.addEventListener('contextmenu', stay);
  await api.onCloseRequested(() => void closeWindow());
  showShell();
  void calculate();
  if (failure) tell(failure);
}

start().catch((error: unknown) => {
  app.replaceChildren(h('div', { class: 'fatal' }, h('h1', null, 'COYPU Designer'), h('p', null, failureText(error))));
});
