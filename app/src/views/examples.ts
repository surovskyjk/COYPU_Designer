// Examples with known results. They are worked out anew each time this page is opened, in the same way as a
// calculation of the user.
import { api, type Example, type PartName } from '../api';
import { button, h, icon } from '../dom';
import { openItem } from '../files';
import { partForm } from '../form/form';
import { language, t } from '../i18n';
import { stepList } from '../steps';
import { tell } from '../store';
import type { Frame, ViewFactory } from './view';

export const examplesView: ViewFactory = (frame) => {
  const list = h('div', null, h('p', { class: 'hint' }, t('calculating')));
  api.examples(language()).then((examples) => {
    const passed = examples.filter((example) => example.passed).length;
    const all = passed === examples.length;
    const group = (name: Example['group']) => {
      const cards = examples.filter((example) => example.group === name).map((example) => exampleCard(example, frame));
      return h('section', null, h('h2', { class: 'section-title' }, t(name)), h('div', { class: 'examples' }, cards));
    };
    list.replaceChildren(
      h(
        'div',
        { class: all ? 'verdict verified' : 'verdict mismatch', role: 'status' },
        icon(all ? 'check' : 'warn', 20),
        h('div', null, h('strong', null, t('examplesPassed', passed, examples.length)), !all && h('p', null, t('examplesFailed'))),
      ),
      group('easy'),
      group('published'),
    );
  }, tell);
  return {
    element: h(
      'div',
      { class: 'view' },
      h('header', { class: 'view-head' }, h('div', null, h('h1', null, t('nav.examples')), h('p', { class: 'lead' }, t('examplesLead')))),
      list,
    ),
  };
};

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

function exampleCard(example: Example, frame: Frame): HTMLElement {
  const steps = h('div', { class: 'example-steps' });
  const showSteps = async () => {
    if (steps.childElementCount > 0) {
      steps.replaceChildren();
      toggle.lastChild?.replaceWith(t('showSteps'));
      return;
    }
    const outcome = await api.evaluate(example.item, language());
    for (const { sheet } of outcome.parts) {
      if (sheet) steps.append(stepList(sheet, sheet.steps.map((_, number) => number)));
    }
    toggle.lastChild?.replaceWith(t('hideSteps'));
  };
  const toggle = button(t('showSteps'), () => void showSteps().catch(tell), 'ghost small');
  const use = async () => {
    if (await openItem(example.title, example.item)) frame.go('calculation');
  };
  return h(
    'article',
    { class: 'card example' },
    h(
      'div',
      { class: 'card-head' },
      h('h3', null, example.title),
      h('span', { class: example.passed ? 'mark ok' : 'mark bad' }, icon(example.passed ? 'check' : 'cross', 16), t(example.passed ? 'agrees' : 'disagrees')),
    ),
    example.hint && h('p', { class: 'example-hint' }, example.hint),
    example.source && h('p', { class: 'muted' }, h('small', null, `${t('source')}: ${example.source}`)),
    h(
      'div',
      { class: 'table-wrap' },
      h(
        'table',
        { class: 'data comparisons' },
        h('thead', null, h('tr', null, [t('limitResult'), t('expected'), t('calculated'), t('difference'), t('tolerance'), ''].map((name) => h('th', { scope: 'col' }, name)))),
        h(
          'tbody',
          null,
          example.comparisons.map(({ label, shown, passed }) =>
            h(
              'tr',
              null,
              h('td', null, label),
              h('td', { class: 'value' }, shown.expected),
              h('td', { class: 'value' }, shown.calculated),
              h('td', { class: 'value' }, shown.difference),
              h('td', { class: 'value' }, shown.tolerance),
              h('td', null, h('span', { class: passed ? 'mark ok' : 'mark bad' }, icon(passed ? 'check' : 'cross', 14), h('span', { class: 'sr-only' }, t(passed ? 'agrees' : 'disagrees')))),
            ),
          ),
        ),
      ),
    ),
    example.note && h('p', { class: 'hint' }, example.note),
    example.chosen.length > 0 && h('p', { class: 'hint' }, t('chosen', inputNames(example))),
    h('div', { class: 'actions' }, toggle, button(t('openAsCalculation'), () => void use(), 'ghost small')),
    steps,
  );
}
