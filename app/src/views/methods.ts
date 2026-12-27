// Every method of the program: formulas, symbols, source and validity range.
import { api, type Method } from '../api';
import { h, prose } from '../dom';
import { language, t } from '../i18n';
import { unitText } from '../form/fields';
import { equation, maths } from '../maths';
import { tell } from '../store';
import type { ViewFactory } from './view';

export const methodsView: ViewFactory = () => {
  const list = h('div', { class: 'methods' }, h('p', { class: 'hint' }, t('calculating')));
  const search = h('input', { type: 'search', placeholder: t('search'), 'aria-label': t('search'), spellcheck: 'false' });
  let cards: { element: HTMLElement; text: string }[] = [];
  const none = h('p', { class: 'hint' }, t('nothingFound'));

  const filter = () => {
    const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
    for (const { element, text } of cards) element.hidden = !words.every((word) => text.includes(word));
    none.hidden = cards.some(({ element }) => !element.hidden);
  };
  search.addEventListener('input', filter);

  api.methods(language()).then((methods) => {
    cards = methods.map((method) => {
      const element = methodCard(method, true);
      const symbols = method.laws.flatMap((law) => [law.meaning, ...law.symbols.map(({ meaning }) => meaning)]);
      return { element, text: [method.id, method.title, method.source, method.validity, ...symbols].join(' ').toLowerCase() };
    });
    list.replaceChildren(...cards.map(({ element }) => element), none);
    filter();
  }, tell);

  return {
    element: h(
      'div',
      { class: 'view' },
      h('header', { class: 'view-head' }, h('div', null, h('h1', null, t('nav.methods')), h('p', { class: 'lead' }, t('methodsLead')))),
      h('div', { class: 'search' }, search),
      list,
    ),
  };
};

/** A method with its formulas; in the calculation sheet the steps already show them. */
export function methodCard(method: Method, formulas: boolean): HTMLElement {
  const laws = method.laws.map((law) =>
    h(
      'div',
      { class: 'law' },
      h('p', { class: 'law-meaning' }, law.meaning),
      law.formula ? equation([law.symbol, law.formula]) : h('div', { class: 'equation' }, maths(law.symbol)),
      law.how && h('p', { class: 'how' }, law.how),
      law.symbols.length > 0 &&
        h(
          'ul',
          { class: 'symbols' },
          law.symbols.map(({ symbol, meaning, unit }) => {
            const text = unitText(unit);
            return h('li', null, maths(symbol), ' ', h('span', null, meaning), text && h('small', null, ` ${text}`));
          }),
        ),
    ),
  );
  return h(
    'article',
    { class: 'card method' },
    h('div', { class: 'card-head' }, h(formulas ? 'h2' : 'h4', null, method.title), h('code', null, method.id)),
    formulas && laws,
    method.remark && h('p', { class: 'muted' }, prose(method.remark)),
    h('dl', { class: 'facts' }, h('dt', null, t('source')), h('dd', null, method.source), h('dt', null, t('validity')), h('dd', null, method.validity)),
  );
}
