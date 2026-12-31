// Every method of the program: formulas, symbols, source and validity range.
import { api, type ListedMethod, type Method } from '../api';
import { entry, h, panel, prose, roving } from '../dom';
import { language, t } from '../i18n';
import { grouped, unitText } from '../form/fields';
import { equation, maths } from '../maths';
import { calculating, empty, failed } from '../notice';
import { failureText } from '../store';
import type { ViewFactory } from './view';

/** The method that was read last, also after a look at another page. */
let chosen = '';

/** Shows a method the next time that the page is open. */
export function chooseMethod(method: ListedMethod): void {
  chosen = nameIn(method);
}

const nameIn = ({ part, id }: ListedMethod): string => `${part}.${id}`;

export const methodsView: ViewFactory = () => {
  const list = h('div', { class: 'entries' });
  const detail = h('div', { class: 'detail' });
  const search = h('input', { type: 'search', placeholder: t('search'), 'aria-label': t('search'), spellcheck: 'false' });
  let methods: { method: ListedMethod; text: string }[] = [];
  const rove = roving(list, ['ArrowUp', 'ArrowDown'], '[aria-pressed="true"]');

  const show = () => {
    // Nothing can be searched before the methods are here.
    if (methods.length === 0) return;
    const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
    const found = methods.filter(({ text }) => words.every((word) => text.includes(word))).map(({ method }) => method);
    const groups = grouped(found, ({ part }) => part);
    const method = found.find((one) => nameIn(one) === chosen) ?? groups[0]?.own[0];
    const line = (one: ListedMethod) =>
      entry(
        one === method,
        () => {
          chooseMethod(one);
          show();
          list.querySelector<HTMLElement>('[aria-pressed="true"]')?.focus();
        },
        one.title,
      );
    // As in the tree: the two groups, and in them the calculations.
    const lines = groups.flatMap(({ title, part, own }) => [h('h3', null, `${t(title)}: ${t(part)}`), ...own.map(line)]);
    list.replaceChildren(...(lines.length > 0 ? lines : [empty(t('nothingFor', search.value.trim()), t('searchOther'))]));
    rove();
    detail.replaceChildren(...(method ? [panel('method', method.title, [h('div', { class: 'panel-body' }, methodText(method, true))])] : []));
  };
  search.addEventListener('input', show);

  const read = () => {
    list.replaceChildren(calculating());
    api.methods(language()).then(
      (all) => {
        methods = all.map((method) => {
          const symbols = method.laws.flatMap((law) => [law.meaning, ...law.symbols.map(({ meaning }) => meaning)]);
          return { method, text: [method.id, t(method.part), method.title, method.source, method.validity, ...symbols].join(' ').toLowerCase() };
        });
        show();
      },
      (error: unknown) => list.replaceChildren(failed(failureText(error), read)),
    );
  };
  read();

  return {
    element: h('div', { class: 'split' }, panel('list', t('nav.methods'), [h('div', { class: 'search' }, search), list]), detail),
  };
};

/** What a method is; in the calculation sheet the steps already show its formulas. */
export function methodText(method: Method, formulas: boolean): HTMLElement[] {
  const laws = method.laws.map((law) =>
    h(
      'div',
      { class: 'law' },
      h('h3', null, law.meaning),
      law.formula ? equation([law.symbol, law.formula]) : h('div', { class: 'equation' }, maths(law.symbol)),
      law.how && h('p', { class: 'how' }, law.how),
      law.symbols.length > 0 &&
        h(
          'table',
          { class: 'where', 'aria-label': t('where') },
          h('tbody', null, law.symbols.map(({ symbol, meaning, unit }) => h('tr', null, [maths(symbol), meaning, unitText(unit)].map((cell) => h('td', null, cell))))),
        ),
    ),
  );
  return [
    ...(formulas ? laws : []),
    ...(method.remark ? [h('p', null, prose(method.remark))] : []),
    h(
      'dl',
      { class: 'facts' },
      ...[
        [t('source'), method.source],
        [t('validity'), method.validity],
        [t('methodId'), method.id],
      ].flatMap(([name, text]) => [h('dt', null, name), h('dd', null, text)]),
    ),
  ];
}
