import '@fontsource/stix-two-math/math-400.css';
import './coypu/dist/coypu.css';
import './styles/main.css';

import { api, type Theme } from './api';
import { h, icon, sign } from './dom';
import { closeWindow, exportAs, openFile, save, startNew } from './files';
import { canRedo, canUndo, redo, seal, undo, type Place } from './history';
import { language, setLanguage, systemLanguage, t } from './i18n';
import { statusLine } from './results';
import { calculate, failureText, forgetOutcomes, item, listen, returned, show, store, tell } from './store';
import { calculationView, limitsLine } from './views/calculation';
import { examplesView } from './views/examples';
import { finder, type Found } from './views/finder';
import { chooseMethod, methodsView } from './views/methods';
import { reviewView } from './views/review';
import { addItem, begin, command, copyItem, fileGroup, group, removeItem, renameCalculation, renameItem } from './views/ribbon';
import { sheetView } from './views/sheet';
import type { Frame, PageName, View, ViewFactory } from './views/view';
import { aboutWindow, lookWindow } from './views/windows';

const PAGES: Record<PageName, ViewFactory> = {
  calculation: calculationView,
  review: reviewView,
  sheet: sheetView,
  methods: methodsView,
  examples: examplesView,
};

const app = document.getElementById('app') as HTMLElement;
const skip = h('button', { type: 'button', class: 'skip', onclick: () => main.focus() });
const tabs = h('nav', { class: 'tabs' });
const name = h('button', { type: 'button', class: 'calculation-name', onclick: () => void renameCalculation(frame) });
const back = h('button', { type: 'button', class: 'button square', onclick: () => step(undo()) }, icon('undo'));
const again = h('button', { type: 'button', class: 'button square', onclick: () => step(redo()) }, icon('redo'));
const search = h('div', { class: 'finder-place' });
const commands = h('div', { class: 'ribbon' });
const main = h('main', { id: 'main', class: 'page', tabindex: '-1' });
const saved = h('b');
const file = h('span', { class: 'status-file' });
const outcome = h('span', { class: 'status-outcome' });
const responsibility = h('span', { class: 'status-check' });
const version = h('span', { class: 'status-version' });
let page: PageName = 'calculation';
let view: View | undefined;
let toFinder = () => {};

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
      forgetOutcomes();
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

/** Where the keyboard was, so that it is there again when the page has been made anew. */
function keepFocus(): () => void {
  const before = document.activeElement;
  const place = ['.tree', '.tabs', '.ribbon'].find((place) => before?.closest(place));
  const label = before?.textContent;
  return () => {
    // A page may already have given the focus to a field.
    if (!place || document.activeElement?.matches('input, select')) return;
    const buttons = [...document.querySelectorAll<HTMLButtonElement>(`${place} button`)];
    const same = place === '.ribbon' ? buttons.find(({ textContent }) => textContent === label) : buttons.find((button) => button.hasAttribute('aria-current'));
    same?.focus({ preventScroll: place === '.ribbon' });
  };
}

function showPage(): void {
  const giveBack = keepFocus();
  const names = Object.keys(PAGES) as PageName[];
  skip.textContent = t('skip');
  tabs.setAttribute('aria-label', t('menu'));
  tabs.replaceChildren(
    ...names.map((name) =>
      h('button', { type: 'button', 'aria-current': name === page ? 'page' : null, 'data-name': t(`nav.${name}`), onclick: () => frame.go(name) }, t(`nav.${name}`)),
    ),
  );
  for (const [button, label] of [[back, t('undo')], [again, t('redo')]] as const) {
    button.title = label;
    button.setAttribute('aria-label', label);
  }
  const field = finder({
    commands: allCommands,
    field: (part, path) => goTo({ index: store.index, part, field: path }),
    result: (key) => {
      const part = key.split('.')[0] as Place['part'];
      store.selected[part] = key;
      goTo({ index: store.index, part, field: '' });
    },
    method: (id) => {
      chooseMethod(id);
      frame.go('methods');
    },
  });
  toFinder = field.focus;
  search.replaceChildren(field.element);
  view = PAGES[page](frame);
  commands.replaceChildren(
    fileGroup(frame),
    ...(view.commands ?? []),
    h('span', { class: 'grow' }),
    group(
      t('look'),
      command(t('about'), 'help', () => void aboutWindow()),
      command(t('look'), 'settings', () => void lookWindow(frame)),
    ),
  );
  main.replaceChildren(view.element);
  main.dataset['page'] = page;
  showStatus();
  giveBack();
}

function goTo({ part, field }: Place): void {
  store.part = part;
  store.field = field;
  frame.go('calculation');
}

/** Shows the place of a change that was taken back or made again. */
function step(place: Place | undefined): void {
  if (!place) return;
  returned(place);
  frame.go('calculation');
}

/** Everything that a button does, also on another page, for the field of commands. */
function allCommands(): Found[] {
  const make = (label: string, run: () => void, note = ''): Found => ({ group: 'finder.commands', label, note, run });
  const go = (name: PageName) => make(t(`nav.${name}`), () => frame.go(name));
  const ofItem = item()
    ? [
        make(t('copyItem'), () => copyItem(frame)),
        make(t('renameItem'), () => void renameItem(frame)),
        make(t('removeItem'), () => void removeItem(frame)),
        ...(view?.actions ?? []).map(({ label, run }) => make(label, run)),
      ]
    : [];
  return [
    make(t('new'), () => void begin(frame, startNew), 'Ctrl N'),
    make(t('open'), () => void begin(frame, openFile), 'Ctrl O'),
    make(t('save'), () => void save(false), 'Ctrl S'),
    make(t('saveAs'), () => void save(true), 'Ctrl Shift S'),
    make(t('addItem'), () => addItem(frame)),
    ...ofItem,
    make(t('renameCalculation'), () => void renameCalculation(frame)),
    ...(Object.keys(PAGES) as PageName[]).map(go),
    make(t('exportLatex'), () => void exportAs('sheet_latex')),
    make(t('exportMarkdown'), () => void exportAs('sheet_markdown')),
    make(t('look'), () => void lookWindow(frame)),
    make(t('about'), () => void aboutWindow()),
  ];
}

/** What changes with every change of the user: the name, undo and redo, and the line at the bottom. */
function showStatus(): void {
  name.textContent = store.calculation.name;
  name.title = t('renameCalculation');
  back.disabled = !canUndo();
  again.disabled = !canRedo();
  saved.textContent = t(store.changed ? 'notIsSaved' : 'isSaved');
  saved.hidden = !store.changed && store.fileName === null;
  file.textContent = store.fileName ?? t('notSaved');
  const { outcome: now } = store;
  const over = now?.checks.some(({ status }) => status !== 'passed');
  outcome.replaceChildren(
    ...(!item() || !now ? [] : now.checks.length > 0 ? [over ? sign('warning') : '', limitsLine(now)] : [statusLine(now.status)]),
  );
  responsibility.textContent = t('check');
  version.textContent = t('version', store.version);
}

/** Typing in a field of the calculation is taken back by the program, in any other field by the field itself. */
function ownsUndo(target: EventTarget | null): boolean {
  return !(target instanceof HTMLInputElement) || target.closest('.form') !== null;
}

/** The keys that every program has for its files, and those of the header. */
function shortcut(event: KeyboardEvent): void {
  if (!(event.ctrlKey || event.metaKey) || event.altKey || document.querySelector('dialog[open]')) return;
  const keys: Record<string, () => void> = {
    s: () => void save(event.shiftKey),
    o: () => void begin(frame, openFile),
    n: () => void begin(frame, startNew),
    k: () => toFinder(),
    ...(ownsUndo(event.target) && {
      z: () => step(event.shiftKey ? redo() : undo()),
      y: () => step(redo()),
    }),
  };
  const act = keys[event.key.toLowerCase()];
  if (!act) return;
  event.preventDefault();
  act();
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
  document.addEventListener('focusout', seal);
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
  const brand = h('span', { class: 'brand' }, h('span', { class: 'badge', 'aria-hidden': 'true' }), h('span', null, h('b', null, 'COYPU'), ' Designer'));
  app.replaceChildren(
    skip,
    h('header', { class: 'head' }, brand, tabs, h('span', { class: 'grow' }), name, back, again, search),
    commands,
    main,
    h('footer', { class: 'status' }, saved, file, outcome, h('span', { class: 'grow' }), responsibility, version),
  );
}

start().catch((error: unknown) => {
  app.replaceChildren(h('div', { class: 'fatal' }, h('h1', null, 'COYPU Designer'), h('p', null, failureText(error))));
});
