// Results beside their limits.
import type { Check, Maths, Outcome, Part, Status } from './api';
import { h, sign } from './dom';
import { countKept, shown, t } from './i18n';
import { maths } from './maths';

/** Where the limit stands in the bar. What is over it still has room to show. */
const LIMIT_AT = 75;

/** The used share of a limit as a bar with a mark for the limit. The bar ends at 133 %; the number says the rest. */
export function meter(check: Check): HTMLElement {
  const passed = check.status === 'passed';
  const fill = h('span');
  // The content security policy allows no style in the markup; this way it is none.
  fill.style.width = `${Math.min(100, Math.max(0, check.utilisation ?? (passed ? 0 : 1)) * LIMIT_AT)}%`;
  const verdict = t(passed ? 'kept' : 'notKept');
  return h(
    'span',
    { class: passed ? 'meter' : 'meter over', title: `${t('ofLimit', shown(check.shown_share))}, ${verdict}` },
    h('span', { class: 'bar', 'aria-hidden': 'true' }, fill, h('i')),
    h('span', { class: 'share' }, passed ? null : sign('warning'), shown(check.shown_share)),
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

/** How the limits of these items are kept, with their number; in words alone where nothing has a limit. */
export function limitsLine(outcomes: Outcome[]): HTMLElement {
  const checks = outcomes.flatMap(({ checks }) => checks);
  const [only] = outcomes;
  if (checks.length === 0) return statusLine(outcomes.length === 1 ? only?.status : 'not_checked');
  const kept = checks.filter(({ status }) => status === 'passed').length;
  // The limits of what is unfinished are not among them, so the line must not sound like the whole.
  const unfinished = outcomes.some(
    ({ missing, refusals, parts }) => missing.length > 0 || refusals.length > 0 || parts.some(({ calculation }) => !calculation),
  );
  const line = countKept(kept, checks.length);
  return h('span', { class: kept < checks.length ? 'outcome not_passed' : 'outcome passed' }, kept < checks.length && sign('warning'), unfinished ? `${line}, ${t('someUnfinished')}` : line);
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
  symbol?: Maths | undefined;
  place?: string | undefined;
  value: string;
  checks: Check[];
  canHaveLimit?: boolean;
}

export interface RowActions {
  selected?: string | undefined;
  onSelect: (key: string) => void;
  /** Opens the limit with a number in the item, or a new one for a result. */
  onLimit: (at: { number: number } | { result: string }) => void;
}

/** The results of a calculation. Those with a limit come first, so that a limit that is not kept is in view. */
export function rowsOf(part: Part, outcome: Outcome): Row[] {
  const steps = new Map(part.sheet?.results.map(({ key, step }) => [key, part.sheet?.steps[step]]));
  const rows = part.shown.map(({ key, label, place, value }) => ({
    key,
    label,
    symbol: steps.get(key)?.symbol,
    place,
    value,
    checks: outcome.checks.filter((check) => check.result === key),
    canHaveLimit: outcome.can_have_limit.some((choice) => choice.key === key),
  }));
  return [...rows.filter(({ checks }) => checks.length > 0), ...rows.filter(({ checks }) => checks.length === 0)];
}

/** Results with their limits. A click on a line shows the steps that lead to it. */
export function resultTable(rows: Row[], actions: RowActions): HTMLElement {
  const line = (row: Row): HTMLElement[] => {
    const active = row.key === actions.selected;
    const select = () => actions.onSelect(row.key);
    const change = (check: Check) =>
      h('button', { type: 'button', class: 'limit-value', title: t('changeLimit'), onclick: () => actions.onLimit({ number: check.number }) }, limitText(check));
    const limits = row.checks.map((check) => [h('td', { class: 'number' }, change(check)), h('td', null, meter(check), warningOf(check))]);
    const add = () => actions.onLimit({ result: row.key });
    const none = [
      h(
        'td',
        { class: 'number' },
        row.canHaveLimit && h('button', { type: 'button', class: 'link-button', 'aria-label': t('limitFor', row.label), onclick: add }, t('addLimit')),
      ),
      h('td'),
    ];
    const spans = row.checks.length > 1 ? row.checks.length : null;
    const click = (event: MouseEvent) => {
      if (!(event.target as Element).closest('button')) select();
    };
    const name = h(
      'button',
      { type: 'button', class: 'result-main', 'aria-pressed': String(active), onclick: select },
      row.label,
      row.place && h('small', null, ` ${shown(row.place)}`),
    );
    const kind = active ? 'result active' : 'result';
    return [
      h(
        'tr',
        { class: kind, 'data-key': row.key, onclick: click },
        h('td', { rowspan: spans }, name),
        h('td', { class: 'result-symbol', rowspan: spans }, row.symbol && maths(row.symbol)),
        h('td', { class: 'number value', rowspan: spans }, shown(row.value)),
        limits[0] ?? none,
      ),
      ...limits.slice(1).map((cells) => h('tr', { class: kind, onclick: click }, cells)),
    ];
  };
  return h(
    'table',
    { class: 'data results' },
    tableHead([{ title: t('limitResult') }, { title: '' }, { title: t('value'), number: true }, { title: t('limit'), number: true }, { title: t('used') }]),
    h('tbody', null, rows.flatMap(line)),
  );
}
