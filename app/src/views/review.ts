// Every item of the calculation with its limits, and the documents for Builder.
import { api, type Item, type Outcome } from '../api';
import { button, h, icon } from '../dom';
import { exportAs } from '../files';
import { language, t } from '../i18n';
import { limitText, meter, statusPill } from '../results';
import { nameOf, selectItem, store, tell } from '../store';
import { fileHead } from './head';
import type { ViewFactory } from './view';

export const reviewView: ViewFactory = (frame) => {
  const head = fileHead(frame);
  const { items } = store.calculation;
  const list = h('div', { class: 'review' }, h('p', { class: 'hint' }, t(items.length > 0 ? 'calculating' : 'noItems')));

  const open = (index: number) => {
    selectItem(index);
    frame.go('calculation');
  };
  if (items.length > 0) {
    api.review(items, language()).then((outcomes) => {
      list.replaceChildren(...outcomes.map((outcome, i) => itemCard(items[i] as Item, i, outcome, () => open(i))));
    }, tell);
  }

  const forBuilder = items.some((item) => item.element);
  return {
    element: h(
      'div',
      { class: 'view' },
      head.element,
      h('p', { class: 'lead' }, t('reviewLead')),
      list,
      h('p', { class: 'responsibility' }, icon('warn', 14), t('check')),
      h(
        'section',
        { class: 'card' },
        h('h2', null, t('forBuilder')),
        h('p', { class: 'muted' }, t(forBuilder ? 'forBuilderText' : 'notForBuilder')),
        forBuilder &&
          h(
            'div',
            { class: 'actions' },
            button(t('exportInput'), () => void exportAs('input')),
            button(t('exportResult'), () => void exportAs('result')),
            button(t('exportReport'), () => void exportAs('report')),
          ),
      ),
    ),
    head: head.update,
  };
};

function itemCard(item: Item, index: number, outcome: Outcome, open: () => void): HTMLElement {
  const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
  // Results of which a share has no meaning cannot have a limit, so none is missing there.
  const without = outcome.without_limit.filter((key) => labels.has(key)).map((key) => labels.get(key));
  const rows = outcome.checks.map((check) =>
    h(
      'tr',
      null,
      h('td', null, labels.get(check.result) ?? check.result, check.warning && h('p', { class: 'warning' }, icon('warn', 14), check.warning)),
      h('td', { class: 'value' }, check.shown_value),
      h('td', { class: 'value' }, limitText(check)),
      h('td', null, meter(check)),
      h('td', { class: 'source' }, check.source ?? ''),
    ),
  );
  return h(
    'section',
    { class: 'card' },
    h('div', { class: 'card-head' }, h('h2', null, button(nameOf(item, index), open, 'link title')), statusPill(outcome.status)),
    rows.length > 0 &&
      h(
        'div',
        { class: 'table-wrap' },
        h(
          'table',
          { class: 'data' },
          h('thead', null, h('tr', null, [t('limitResult'), t('value'), t('limit'), t('used'), t('limitSource')].map((name) => h('th', { scope: 'col' }, name)))),
          h('tbody', null, rows),
        ),
      ),
    without.length > 0 && h('p', { class: 'hint' }, t('resultsWithoutLimit', without.join(', '))),
  );
}
