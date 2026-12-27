// The language, the colours, and what the program is.
import type { Language, Theme } from '../api';
import { h, panel } from '../dom';
import { language, LANGUAGES, t } from '../i18n';
import { store } from '../store';
import { command, group } from './ribbon';
import type { ViewFactory } from './view';

export const settingsView: ViewFactory = (frame) => {
  const languages = (Object.keys(LANGUAGES) as Language[]).map((name) =>
    h(
      'button',
      { type: 'button', class: 'command', lang: name, 'aria-pressed': String(name === language()), onclick: () => frame.set({ language: name }) },
      h('b', { 'aria-hidden': 'true' }, name.toUpperCase()),
      h('span', null, LANGUAGES[name].name),
    ),
  );
  const themes = (['system', 'light', 'dark'] as Theme[]).map((theme) =>
    command(t(`theme.${theme}`), theme, () => frame.set({ theme }), { pressed: theme === store.theme }),
  );
  const sections = [
    ['responsibility', 'responsibilityText'],
    ['notCovered', 'notCoveredText'],
    ['proof', 'proofText'],
    ['privacy', 'privacyText'],
    ['licence', 'licenceText'],
  ] as const;
  return {
    commands: [group(t('language'), ...languages), group(t('theme'), ...themes)],
    element: panel('about', t('aboutTitle'), [
      h(
        'div',
        { class: 'panel-body text' },
        h('h3', null, `COYPU Designer ${store.version}`),
        h('p', null, t('aboutLead')),
        sections.map(([title, text]) => [h('h3', null, t(title)), h('p', null, t(text))]).flat(),
      ),
    ]),
  };
};
