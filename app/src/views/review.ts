// Every item of the calculation with its limits, and the documents for Builder.
import { api, type Check, type Item, type Outcome } from '../api';
import { h, panel } from '../dom';
import { exportAs } from '../files';
import { grouped, GROUPS, partOfResult } from '../form/fields';
import { language, shown, t } from '../i18n';
import { calculating, failed } from '../notice';
import { limitsLine, limitText, meter, statusLine, tableHead, warningOf } from '../results';
import { failureText, nameOf, selectItem, store } from '../store';
import { command, group, noItems } from './ribbon';
import type { ViewFactory } from './view';

export const reviewView: ViewFactory = (frame) => {
  const { items } = store.calculation;
  const count = h('span', { class: 'grow', role: 'status' });
  const body = h('div', { class: 'panel-body' });

  /** To the item, or to one of its results. */
  const open = (index: number, key?: string) => {
    selectItem(index);
    if (key) {
      store.part = partOfResult(key);
      store.selected[store.part] = key;
    }
    frame.go('calculation');
  };
  const work = () => {
    body.replaceChildren(calculating());
    api.review(items, language()).then(
      (outcomes) => {
        count.replaceChildren(limitsLine(outcomes));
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
            outcomes.map((outcome, i) => itemRows(items[i] as Item, i, outcome, (key) => open(i, key))),
          ),
        );
      },
      (error: unknown) => body.replaceChildren(failed(failureText(error), work)),
    );
  };
  if (items.length > 0) work();
  else body.append(noItems(frame));

  const fromBuilder = items.some((item) => item.element);
  const more = { title: t('forBuilderText'), off: !fromBuilder && t('notForBuilder') };
  return {
    commands: [
      group(
        t('forBuilder'),
        command(t('exportInput'), 'export', () => void exportAs('input'), more),
        command(t('exportResult'), 'export', () => void exportAs('result'), more),
        command(t('exportReport'), 'report', () => void exportAs('report'), more),
      ),
    ],
    element: panel('review', t('nav.review'), [body], [count]),
  };
};

function itemRows(item: Item, index: number, outcome: Outcome, open: (key?: string) => void): HTMLElement {
  const labels = new Map(outcome.can_have_limit.map(({ key, label }) => [key, label]));
  // Results of which a share has no meaning cannot have a limit, so none is missing there.
  const without = outcome.without_limit.filter((key) => labels.has(key)).map((key) => labels.get(key));
  const groups = grouped(outcome.checks, ({ result }) => partOfResult(result));
  const row = (check: Check) =>
    h(
      'tr',
      null,
      h(
        'td',
        null,
        h('button', { type: 'button', class: 'follow', onclick: () => open(check.result) }, labels.get(check.result) ?? check.result),
        warningOf(check),
      ),
      h('td', { class: 'number value' }, shown(check.shown_value)),
      h('td', { class: 'number' }, limitText(check)),
      h('td', null, meter(check)),
      h('td', { class: 'muted' }, check.source ?? ''),
    );
  return h(
    'tbody',
    null,
    h(
      'tr',
      { class: 'item-row' },
      h('th', { scope: 'rowgroup', colspan: 5 }, h('button', { type: 'button', class: 'follow', onclick: () => open() }, nameOf(item, index)), statusLine(outcome.status)),
    ),
    GROUPS.flatMap(({ title }) => {
      const own = groups.filter((group) => group.title === title).flatMap(({ own }) => own);
      return own.length > 0 ? [h('tr', { class: 'group-row' }, h('th', { scope: 'rowgroup', colspan: 5 }, t(title))), ...own.map(row)] : [];
    }),
    without.length > 0 &&
      h(
        'tr',
        null,
        h('td', { class: 'muted', colspan: 5 }, h('details', null, h('summary', null, t('resultsWithoutLimit', without.length)), h('p', null, without.join(', ')))),
      ),
  );
}
