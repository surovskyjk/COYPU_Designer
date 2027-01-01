// Results beside their limits.
import type { Check, Outcome, Part, Status } from './api';
import { h, sign } from './dom';
import { shown, t } from './i18n';

/** The used share of a limit as a bar. The bar is full from 100 % on; the number says the rest. */
export function meter(check: Check): HTMLElement {
  const passed = check.status === 'passed';
  const fill = h('span');
  // The content security policy allows no style in the markup; this way it is none.
  fill.style.width = `${Math.min(1, Math.max(0, check.utilisation ?? (passed ? 0 : 1))) * 100}%`;
  const verdict = t(passed ? 'kept' : 'notKept');
  return h(
    'span',
    { class: passed ? 'meter' : 'meter over', title: `${t('ofLimit', shown(check.shown_share))}, ${verdict}` },
    h('span', { class: 'bar', 'aria-hidden': 'true' }, fill),
    h('span', { class: 'share' }, shown(check.shown_share)),
    passed ? null : sign('warning'),
    h('span', { class: 'sr-only' }, verdict),
  );
}

export function limitText(check: Check): string {
  return `${check.kind === 'max' ? '≤' : '≥'} ${shown(check.shown_limit)}`;
}

/** What an item gives as a whole, in words. */
export function statusLine(status: Status | undefined): HTMLElement {
  const name = status ?? 'unfinished';
  return h('span', { class: `outcome ${name}` }, name === 'not_passed' && sign('warning'), t(`status.${name}`));
}

/** What a check warns of, below its result. */
export function warningOf(check: Check): HTMLElement | null {
  return check.warning ? h('p', { class: 'warning' }, sign('warning'), check.warning) : null;
}

export interface Column {
  title: string;
  /** Numbers stand at the right, so that their digits are below each other. */
  number?: boolean;
}

export function tableHead(columns: Column[]): HTMLElement {
  return h('thead', null, h('tr', null, columns.map(({ title, number }) => h('th', { scope: 'col', class: number ? 'number' : null }, title))));
}

export interface Row {
  key: string;
  label: string;
  place?: string | undefined;
  value: string;
  checks: Check[];
  canHaveLimit?: boolean;
}

export interface RowActions {
  selected?: string | undefined;
  onSelect: (key: string) => void;
  onAddLimit?: (key: string) => void;
}

export function rowsOf(part: Part, outcome: Outcome): Row[] {
  return part.shown.map(({ key, label, place, value }) => ({
    key,
    label,
    place,
    value,
    checks: outcome.checks.filter((check) => check.result === key),
    canHaveLimit: outcome.can_have_limit.some((choice) => choice.key === key),
  }));
}

/** Results with their limits. A click on a line shows the steps that lead to it. */
export function resultTable(rows: Row[], actions: RowActions): HTMLElement {
  const line = (row: Row): HTMLElement[] => {
    const active = row.key === actions.selected;
    const select = () => actions.onSelect(row.key);
    const limits = row.checks.map((check) => [h('td', { class: 'number' }, limitText(check)), h('td', null, meter(check), warningOf(check))]);
    const add = () => actions.onAddLimit?.(row.key);
    const none = [
      h(
        'td',
        { colspan: 2 },
        row.canHaveLimit && h('button', { type: 'button', class: 'btn link quiet', 'aria-label': t('limitFor', row.label), onclick: add }, t('addLimit')),
      ),
    ];
    const spans = row.checks.length > 1 ? row.checks.length : null;
    const click = (event: MouseEvent) => {
      if (!(event.target as Element).closest('button')) select();
    };
    const name = h(
      'button',
      { type: 'button', class: 'result-main', 'aria-pressed': String(active), onclick: select },
      row.label,
      row.place && h('small', null, ` ${t('atPlace', shown(row.place))}`),
    );
    const kind = active ? 'result active' : 'result';
    return [
      h(
        'tr',
        { class: kind, onclick: click },
        h('td', { rowspan: spans }, name),
        h('td', { class: 'number value', rowspan: spans }, shown(row.value)),
        limits[0] ?? none,
      ),
      ...limits.slice(1).map((cells) => h('tr', { class: kind, onclick: click }, cells)),
    ];
  };
  return h(
    'table',
    { class: 'data results' },
    tableHead([{ title: t('limitResult') }, { title: t('value'), number: true }, { title: t('limit'), number: true }, { title: t('used') }]),
    h('tbody', null, rows.flatMap(line)),
  );
}
