// Every item of the calculation with its limits, and the documents for Builder.
import { api, type Item, type Outcome } from '../api';
import { h, panel } from '../dom';
import { exportAs } from '../files';
import { language, shown, t } from '../i18n';
import { limitText, meter, statusLine, tableHead, warningOf } from '../results';
import { nameOf, selectItem, store, tell } from '../store';
import { command, group } from './ribbon';
import type { ViewFactory } from './view';

export const reviewView: ViewFactory = (frame) => {
  const { items } = store.calculation;
  const body = h('div', { class: 'panel-body' }, h('p', { class: 'muted' }, t(items.length > 0 ? 'calculating' : 'noItems')));

  const open = (index: number) => {
    selectItem(index);
    frame.go('calculation');
  };
  if (items.length > 0) {
    api.review(items, language()).then((outcomes) => {
      body.replaceChildren(
        h(
          'table',
          { class: 'data review' },
          tableHead([
            { title: t('limitResult') },
            { title: t('value'), number: true },
            { title: t('limit'), number: true },
            { title: t('used') },
            { title: t('limitSource') },
          ]),
          outcomes.map((outcome, i) => itemRows(items[i] as Item, i, outcome, () => open(i))),
        ),
      );
    }, tell);
  }

  const fromBuilder = items.some((item) => item.element);
  const more = { title: t(fromBuilder ? 'forBuilderText' : 'notForBuilder'), disabled: !fromBuilder };
  return {
    commands: [
      group(
        t('forBuilder'),
        command(t('exportInput'), 'export', () => void exportAs('input'), more),
        command(t('exportResult'), 'export', () => void exportAs('result'), more),
        command(t('exportReport'), 'report', () => void exportAs('report'), more),
      ),
    ],
    element: panel('review', t('nav.review'), [body]),
  };
};

function itemRows(item: Item, index: number, outcome: Outcome, open: () => void): HTMLElement {
  const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
  // Results of which a share has no meaning cannot have a limit, so none is missing there.
  const without = outcome.without_limit.filter((key) => labels.has(key)).map((key) => labels.get(key));
  return h(
    'tbody',
    null,
    h(
      'tr',
      { class: 'item-row' },
      h('th', { scope: 'rowgroup', colspan: 5 }, h('button', { type: 'button', class: 'follow', onclick: open }, nameOf(item, index)), statusLine(outcome.status)),
    ),
    outcome.checks.map((check) =>
      h(
        'tr',
        null,
        h('td', null, labels.get(check.result) ?? check.result, warningOf(check)),
        h('td', { class: 'number value' }, shown(check.shown_value)),
        h('td', { class: 'number' }, limitText(check)),
        h('td', null, meter(check)),
        h('td', { class: 'muted' }, check.source ?? ''),
      ),
    ),
    without.length > 0 && h('tr', null, h('td', { class: 'muted', colspan: 5 }, t('resultsWithoutLimit', without.join(', ')))),
  );
}
