import { h } from '../dom';
import { t } from '../i18n';
import { store } from '../store';
import type { ViewFactory } from './view';

export const aboutView: ViewFactory = () => {
  const sections = [
    ['responsibility', 'responsibilityText'],
    ['notCovered', 'notCoveredText'],
    ['proof', 'proofText'],
    ['privacy', 'privacyText'],
    ['licence', 'licenceText'],
  ] as const;
  return {
    element: h(
      'div',
      { class: 'view about' },
      h('header', { class: 'view-head' }, h('div', null, h('h1', null, 'COYPU Designer'), h('p', { class: 'lead' }, t('aboutLead')), h('p', { class: 'mono' }, t('version', store.version)))),
      sections.map(([title, text]) => h('section', { class: 'card' }, h('h2', null, t(title)), h('p', null, t(text)))),
    ),
  };
};
