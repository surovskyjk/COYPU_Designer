import '@fontsource/stix-two-math/math-400.css';
import './coypu/dist/coypu.css';
import './styles/main.css';

import { api, type Theme } from './api';
import { h } from './dom';
import { closeWindow, openFile, save, startNew } from './files';
import { language, setLanguage, systemLanguage, t } from './i18n';
import { statusLine } from './results';
import { calculate, failureText, item, listen, nameOf, show, store, tell } from './store';
import { calculationView } from './views/calculation';
import { examplesView } from './views/examples';
import { methodsView } from './views/methods';
import { reviewView } from './views/review';
import { fileGroup } from './views/ribbon';
import { settingsView } from './views/settings';
import { sheetView } from './views/sheet';
import type { Frame, PageName, View, ViewFactory } from './views/view';

const PAGES: Record<PageName, ViewFactory> = {
  calculation: calculationView,
  sheet: sheetView,
  review: reviewView,
  methods: methodsView,
  examples: examplesView,
  settings: settingsView,
};

const app = document.getElementById('app') as HTMLElement;
const skip = h('button', { type: 'button', class: 'skip', onclick: () => main.focus() });
const tabs = h('nav', { class: 'ribbon-tabs' });
const commands = h('div', { class: 'ribbon-page' });
const main = h('main', { id: 'main', class: 'main', tabindex: '-1' });
const file = h('span', { class: 'status-file' });
const outcome = h('span', { class: 'status-outcome' });
const responsibility = h('span', { class: 'status-check' });
const version = h('span', null);
let page: PageName = 'calculation';
let view: View | undefined;

const frame: Frame = {
  go: (next) => {
    page = next;
    showPage();
  },
  renew: () => showPage(),
  set: ({ language: name, theme }) => {
    if (theme) setTheme(theme);
    if (name) {
      setLanguage(name);
      // Labels, formulas and messages come from the Rust side in the new language.
      store.outcome = null;
      void calculate();
    }
    showPage();
    void api.saveSettings({ language: language(), theme: store.theme }).catch(tell);
  },
};

function setTheme(theme: Theme): void {
  store.theme = theme;
  showTheme(theme);
}

/** Without a name of a theme the values of the manual follow the system. */
function showTheme(theme: Theme): void {
  if (theme === 'system') delete document.documentElement.dataset['theme'];
  else document.documentElement.dataset['theme'] = theme;
}

function showPage(): void {
  const names = Object.keys(PAGES) as PageName[];
  skip.textContent = t('skip');
  tabs.setAttribute('aria-label', t('menu'));
  tabs.replaceChildren(
    ...names.map((name) =>
      h('button', { type: 'button', 'aria-current': name === page ? 'page' : null, onclick: () => frame.go(name) }, t(`nav.${name}`)),
    ),
  );
  view = PAGES[page](frame);
  commands.replaceChildren(fileGroup(frame), ...(view.commands ?? []));
  main.replaceChildren(view.element);
  main.dataset['page'] = page;
  showStatus();
}

/** The line at the bottom: the file, the chosen item, and who must check the results. */
function showStatus(): void {
  file.replaceChildren(store.fileName ?? t('notSaved'), store.changed ? h('b', null, ` (${t('changed')})`) : '');
  const now = item();
  outcome.replaceChildren(...(now && store.outcome ? [`${nameOf(now, store.index)}: `, statusLine(store.outcome.status)] : []));
  responsibility.textContent = t('check');
  version.textContent = t('version', store.version);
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
  setTheme(settings.theme);
  store.version = version;
  if (opened) {
    show(opened);
  } else {
    const made = await api.create(t('newName'));
    made.calculation.items = [{}];
    show(made);
  }
  listen(() => {
    view?.outcome?.();
    showStatus();
  }, showStatus);
  document.addEventListener('keydown', shortcut);
  document.addEventListener('keydown', stay);
  document.addEventListener('contextmenu', stay);
  // Paper is light, whatever the window is.
  addEventListener('beforeprint', () => showTheme('light'));
  addEventListener('afterprint', () => showTheme(store.theme));
  await api.onCloseRequested(() => void closeWindow());
  showShell();
  showPage();
  void calculate();
  if (failure) tell(failure);
}

function showShell(): void {
  app.replaceChildren(
    skip,
    h('header', { class: 'ribbon' }, tabs, commands),
    main,
    h('footer', { class: 'status-bar' }, file, outcome, responsibility, version),
  );
}

start().catch((error: unknown) => {
  app.replaceChildren(h('div', { class: 'fatal' }, h('h1', null, 'COYPU Designer'), h('p', null, failureText(error))));
});
