// The small windows of the program: how it looks, and what it is.
import type { Language, Theme } from '../api';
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

/** The language and the colours. Both change at once, behind the window. */
export async function lookWindow(frame: Frame): Promise<void> {
  const languages = (Object.keys(LANGUAGES) as Language[]).map((value) => ({ value, label: LANGUAGES[value].name, lang: value }));
  const themes = (['system', 'light', 'dark'] as Theme[]).map((value) => ({ value, label: t(`theme.${value}`) }));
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
  ];
  await showDialog(t('look'), body, [{ label: t('close') }], '', window);
  if (again) await lookWindow(frame);
}

export async function aboutWindow(): Promise<void> {
  const sections = [
    ['responsibility', 'responsibilityText'],
    ['notCovered', 'notCoveredText'],
    ['proof', 'proofText'],
    ['privacy', 'privacyText'],
    ['licence', 'licenceText'],
  ] as const;
  const body = [
    h('h3', null, `COYPU Designer ${store.version}`),
    h('p', null, t('aboutLead')),
    ...sections.flatMap(([title, text]) => [h('h3', null, t(title)), h('p', null, t(text))]),
  ];
  await showDialog(t('aboutTitle'), body, [{ label: t('close') }], 'about');
}
