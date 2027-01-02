// The small windows of the program: how it looks, and what it is.
import type { Accent, Language, Theme } from '../api';
import { h, showDialog } from '../dom';
import { language, LANGUAGES, t } from '../i18n';
import { store } from '../store';
import type { Frame } from './view';

/** One of a few choices, all of them in view. */
function segment<T extends string>(label: string, choices: { value: T; label: string; lang?: string }[], now: T, choose: (value: T) => void): HTMLElement {
  const buttons = choices.map(({ value, label, lang }) => {
    const press = () => {
      for (const button of buttons) button.setAttribute('aria-pressed', String(button === mine));
      choose(value);
    };
    const mine: HTMLButtonElement = h('button', { type: 'button', lang, 'aria-pressed': String(value === now), onclick: press }, label);
    return mine;
  });
  return h('div', { class: 'choice-row', role: 'group', 'aria-label': label }, h('span', null, label), h('div', { class: 'segment' }, buttons));
}

/** The language and the colours. They change at once, behind the window. The status colours are the same with every accent. */
export async function lookWindow(frame: Frame): Promise<void> {
  const languages = (Object.keys(LANGUAGES) as Language[]).map((value) => ({ value, label: LANGUAGES[value].name, lang: value }));
  const themes = (['light', 'paper', 'dark', 'contrast', 'system'] as const).map((value: Theme) => ({ value, label: t(`theme.${value}`) }));
  const accents = (['blue', 'teal', 'violet', 'graphite'] as const).map((value: Accent) => ({ value, label: t(`accent.${value}`) }));
  let again = false;
  const window = { close: () => {} };
  const body = [
    // The window speaks the new language too, so it is made anew.
    segment(t('language'), languages, language(), (language) => {
      frame.set({ language });
      again = true;
      window.close();
    }),
    segment(t('theme'), themes, store.theme, (theme) => frame.set({ theme })),
    segment(t('accent'), accents, store.accent, (accent) => frame.set({ accent })),
  ];
  await showDialog(t('look'), body, [{ label: t('close') }], 'look', window);
  if (again) await lookWindow(frame);
}

/** What the letters of the name stand for. It is a name, so it is the same in every language. */
const LETTERS = [
  ['C', 'Cant'],
  ['O', 'Optimizer for'],
  ['Y', 'Yielding'],
  ['P', 'Potential and'],
  ['U', 'Utilization'],
] as const;

export async function aboutWindow(): Promise<void> {
  const sections = [
    ['inDevelopment', 'inDevelopmentText'],
    ['responsibility', 'responsibilityText'],
    ['notCovered', 'notCoveredText'],
    ['proof', 'proofText'],
    ['privacy', 'privacyText'],
    ['licence', 'licenceText'],
  ] as const;
  const body = [
    h(
      'div',
      { class: 'about-head' },
      h('span', { class: 'coypu-head', 'aria-hidden': 'true' }),
      h(
        'div',
        null,
        h('p', { class: 'about-name' }, h('b', null, 'COYPU'), ' Designer'),
        h('p', null, t('aboutLead')),
        h('dl', { class: 'letters', lang: 'en' }, LETTERS.flatMap(([letter, words]) => [h('dt', null, letter), h('dd', null, words)])),
        h('p', { class: 'muted' }, t('coypu'), ' ', t('version', store.version)),
      ),
    ),
    ...sections.flatMap(([title, text]) => [h('h3', null, t(title)), h('p', null, t(text))]),
    // As text and not as a link: the program opens no page of the network.
    h('p', null, t('sourceCode', 'https://github.com/surovskyjk/COYPU_Designer')),
  ];
  await showDialog(t('aboutTitle'), body, [{ label: t('close') }], 'about');
}
