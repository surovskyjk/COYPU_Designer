// Examples with known results. They are worked out anew each time this page is opened, in the same way as a
// calculation of the user.
import { api, type Example, type PartName } from '../api';
import { button, entry, h, panel, roving, sign } from '../dom';
import { openItem } from '../files';
import { partForm } from '../form/form';
import { language, shown, t } from '../i18n';
import { calculating, failed } from '../notice';
import { tableHead } from '../results';
import { stepList } from '../steps';
import { failureText } from '../store';
import type { Frame, ViewFactory } from './view';

/** The example that was read last, also after a look at another page. */
let chosen = '';

export const examplesView: ViewFactory = (frame) => {
  const summary = h('p', { class: 'summary', role: 'status' });
  const list = h('div', { class: 'entries' });
  const detail = h('div', { class: 'detail' });
  const rove = roving(list, ['ArrowUp', 'ArrowDown'], '[aria-pressed="true"]');

  const show = (examples: Example[]) => {
    const now = examples.find(({ id }) => id === chosen) ?? examples[0];
    const group = (name: Example['group']) => [
      h('h3', null, t(name)),
      ...examples
        .filter((example) => example.group === name)
        .map((example) =>
          entry(
            example === now,
            () => {
              chosen = example.id;
              const { scrollTop } = list;
              show(examples);
              list.scrollTop = scrollTop;
              list.querySelector<HTMLElement>('[aria-pressed="true"]')?.focus({ preventScroll: true });
            },
            agreement(example.passed),
            h('span', null, example.title),
          ),
        ),
    ];
    list.replaceChildren(...group('easy'), ...group('published'));
    rove();
    detail.replaceChildren(...(now ? [examplePanel(now, frame)] : []));
  };

  const work = () => {
    detail.replaceChildren();
    list.replaceChildren(calculating());
    api.examples(language()).then(
      (examples) => {
        const passed = examples.filter((example) => example.passed).length;
        const all = passed === examples.length;
        if (!all) summary.classList.add('error');
        summary.replaceChildren(t('examplesPassed', passed, examples.length), all ? '' : ` ${t('examplesFailed')}`);
        show(examples);
      },
      (error: unknown) => list.replaceChildren(failed(failureText(error), work)),
    );
  };
  work();
  return { element: h('div', { class: 'split' }, panel('list', t('nav.examples'), [summary, list]), detail) };
};

function agreement(passed: boolean): HTMLElement {
  return h('span', { class: passed ? 'mark ok' : 'mark error' }, sign(passed ? 'ok' : 'error'), h('span', { class: 'sr-only' }, t(passed ? 'agrees' : 'disagrees')));
}

/** The names of inputs given as JSON pointers, in the words of the form. */
function inputNames(example: Example): string {
  const names = example.chosen.map((pointer) => {
    const [part, ...rest] = pointer.split('/').slice(1);
    // The form knows how every field is called; it is not shown here.
    const { places } = partForm(structuredClone(example.item), part as PartName, () => {});
    return places.label([part, ...rest].join('.'));
  });
  return names.join(', ');
}

function examplePanel(example: Example, frame: Frame): HTMLElement {
  const steps = h('div');
  const work = () => {
    steps.replaceChildren(calculating());
    api.evaluate(example.item, language()).then(
      ({ parts }) => steps.replaceChildren(...parts.flatMap(({ sheet }) => (sheet ? [stepList(sheet, sheet.steps.map((_, number) => number))] : []))),
      (error: unknown) => steps.replaceChildren(failed(failureText(error), work)),
    );
  };
  work();
  const use = async () => {
    if (await openItem(example.title, example.item)) frame.go('calculation');
  };
  const columns = [
    { title: t('limitResult') },
    { title: t('expected'), number: true },
    { title: t('calculated'), number: true },
    { title: t('difference'), number: true },
    { title: t('tolerance'), number: true },
    { title: '' },
  ];
  const rows = example.comparisons.map(({ label, shown: texts, passed }) =>
    h(
      'tr',
      null,
      h('td', null, label),
      [texts.expected, texts.calculated, texts.difference, texts.tolerance].map((value) => h('td', { class: 'number' }, shown(value))),
      h('td', null, agreement(passed)),
    ),
  );
  const body = h(
    'div',
    { class: 'panel-body' },
    example.hint && h('p', { class: 'example-hint' }, example.hint),
    example.source && h('p', null, `${t('source')}: ${example.source}`),
    h('div', { class: 'table-wrap' }, h('table', { class: 'data comparisons' }, tableHead(columns), h('tbody', null, rows))),
    example.note && h('p', { class: 'muted' }, example.note),
    example.chosen.length > 0 && h('p', { class: 'muted' }, t('chosen', inputNames(example))),
    h('h3', null, t('steps')),
    steps,
  );
  return panel('example', example.title, [body], [button(t('openAsCalculation'), () => void use(), 'small')]);
}
