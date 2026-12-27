// Results beside their limits.
import type { Check, Outcome, Part, Status } from './api';
import { h, icon, iconButton } from './dom';
import { t } from './i18n';

/** The used share of a limit as a bar. The bar is full from 100 % on; the number says the rest. */
export function meter(check: Check): HTMLElement {
  const passed = check.status === 'passed';
  const fill = h('span');
  // The content security policy allows no style in the markup; this way it is none.
  fill.style.width = `${Math.min(1, Math.max(0, check.utilisation ?? (passed ? 0 : 1))) * 100}%`;
  const verdict = t(passed ? 'kept' : 'notKept');
  return h(
    'span',
    { class: passed ? 'meter ok' : 'meter bad', title: `${t('ofLimit', check.shown_share)}, ${verdict}` },
    h('span', { class: 'bar', 'aria-hidden': 'true' }, fill),
    h('span', { class: 'share' }, check.shown_share),
    icon(passed ? 'check' : 'cross', 16),
    h('span', { class: 'sr-only' }, verdict),
  );
}

export function limitText(check: Check): string {
  return `${check.kind === 'max' ? '≤' : '≥'} ${check.shown_limit}`;
}

export function statusPill(status: Status | undefined): HTMLElement {
  const name = status ?? 'unfinished';
  const icons = { passed: 'check', not_passed: 'cross', not_checked: 'warn', unfinished: 'warn' } as const;
  return h('span', { class: `pill s-${name}` }, icon(icons[name], 14), t(`status.${name}`));
}

export interface RowActions {
  selected?: string | undefined;
  onSelect: (key: string) => void;
  onAddLimit: (key: string) => void;
}

/** The results of one calculation. A click on a row shows the steps that lead to it. */
export function resultRows(part: Part, outcome: Outcome, actions: RowActions): HTMLElement {
  return h(
    'ul',
    { class: 'results' },
    part.shown.map((result) => {
      const checks = outcome.checks.filter((check) => check.result === result.key);
      const active = result.key === actions.selected;
      const canHaveLimit = outcome.can_have_limit.some((choice) => choice.key === result.key);
      return h(
        'li',
        { class: active ? 'result active' : 'result' },
        h(
          'button',
          { type: 'button', class: 'result-main', 'aria-pressed': String(active), onclick: () => actions.onSelect(result.key) },
          h('span', { class: 'result-label' }, result.label, result.place && h('small', null, ` ${t('atPlace', result.place)}`)),
          h('strong', { class: 'result-value' }, result.value),
        ),
        h(
          'div',
          { class: 'result-limits' },
          checks.map((check) =>
            h('div', { class: 'result-limit' }, h('span', { class: 'limit' }, limitText(check)), meter(check), check.warning && h('p', { class: 'warning' }, icon('warn', 14), check.warning)),
          ),
          checks.length === 0 &&
            canHaveLimit &&
            h('span', { class: 'no-limit' }, t('noLimit'), iconButton(t('limitFor', result.label), 'plus', () => actions.onAddLimit(result.key))),
        ),
      );
    }),
  );
}
