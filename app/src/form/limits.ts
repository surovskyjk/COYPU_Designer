// The limits of an item. Which results can have one, and in which units, comes from the Rust side.
import type { Item, JsonObject, Outcome } from '../api';
import { append, button, h, iconButton } from '../dom';
import { t, type TextKey } from '../i18n';
import { badTexts, edited } from '../store';
import { numberInput, row, select, setOptions, textInput, withUnit, type Row } from './controls';
import type { Form } from './form';
import { nearest, pathText, setAt } from './path';
import { Places } from './places';

type Choices = Outcome['can_have_limit'];

export interface LimitsForm extends Form {
  /** Takes over the results that can have a limit. */
  offer: (choices: Choices) => void;
}

/** A new limit for a result, or for one still to be chosen. The value is always the user's. */
export function newLimit(choice?: Choices[number]): JsonObject {
  return choice ? { result: choice.key, limit: { unit: choice.units[0] ?? '1' } } : {};
}

export function limitsForm(item: Item, rebuild: (focus?: string) => void): LimitsForm {
  const limits = item.limits ?? [];
  const texts = badTexts(item);
  const places = new Places(texts);
  /** What is made anew when other results can have a limit. */
  const offered: (() => void)[] = [];
  let choices: Choices = [];

  const change = (next: JsonObject[], focus?: string) => {
    for (const key of [...texts.keys()]) if (nearest(['limits'], key)) texts.delete(key);
    item.limits = next;
    edited();
    rebuild(focus);
  };

  const rows = limits.map((limit, i) => {
    const title = `${t('limit')} ${i + 1}`;
    const put = (key: string, label: TextKey, made: Row) =>
      places.add(['limits', i, key], made, `${title}: ${t(label)}`);
    const set = (key: string, value: string | undefined) => {
      setAt(limit, [key], value);
      edited();
    };

    const chooser = select([], '', (key) => {
      const units = choices.find((choice) => choice.key === key)?.units ?? [];
      const old = limit['limit'] as JsonObject | undefined;
      setAt(limit, ['result'], key || undefined);
      // A number in a unit that does not fit the new result was a limit for something else.
      if (key && !units.includes(String(old?.['unit']))) {
        limit['limit'] = { unit: units[0] ?? '1' };
        texts.delete(pathText(['limits', i, 'limit']));
      }
      edited();
      rebuild(pathText(['limits', i, 'result']));
    });
    const showResults = () => {
      const chosen = String(limit['result'] ?? '');
      const known = choices.map(({ key, label }) => ({ value: key, label }));
      // A result of an unfinished calculation has no name yet; its key stands for it.
      if (chosen && !known.some(({ value }) => value === chosen)) known.push({ value: chosen, label: chosen });
      setOptions(chooser, [{ value: '', label: t('choose') }, ...known], chosen);
    };

    const kinds = [
      { value: '', label: t('choose') },
      { value: 'max', label: t('kind.max') },
      { value: 'min', label: t('kind.min') },
    ];
    const kind = select(kinds, String(limit['kind'] ?? ''), (value) => set('kind', value || undefined));

    const measure = (limit['limit'] ?? {}) as JsonObject;
    let unit = String(measure['unit'] ?? '1');
    const place = pathText(['limits', i, 'limit']);
    const text = texts.get(place);
    const value = typeof measure['value'] === 'number' ? measure['value'] : undefined;
    const input = numberInput({ value, text }, (typed) => {
      const wrong = 'problem' in typed;
      if (wrong) texts.set(place, typed.text);
      else texts.delete(place);
      valueRow.problem(wrong ? typed.problem : '');
      limit['limit'] = 'value' in typed ? { value: typed.value, unit } : { unit };
      edited();
    });
    const units = h('span', { class: 'units' });
    const showUnits = () => {
      const known = choices.find((choice) => choice.key === limit['result'])?.units ?? [unit];
      units.replaceChildren(
        withUnit(input, known, unit, t('limitValue'), (next) => {
          unit = next;
          limit['limit'] = { ...(limit['limit'] as JsonObject | undefined), unit };
          edited();
        }),
      );
    };
    offered.push(showResults, showUnits);
    showResults();
    showUnits();

    const valueRow = row(t('limitValue'), input, units, { shape: 'stacked' });
    const source = textInput(String(limit['source'] ?? ''), 200, (value) => set('source', value || undefined));
    const note = textInput(String(limit['note'] ?? ''), 500, (value) => set('note', value || undefined));
    const loose = { shape: 'stacked', optional: true } as const;
    return h(
      'li',
      { class: 'list-row limits' },
      h(
        'div',
        { class: 'list-head' },
        h('strong', null, title),
        iconButton(`${t('removeRow')}: ${title}`, 'trash', () => change(limits.filter((_, j) => j !== i))),
      ),
      h(
        'div',
        { class: 'list-fields' },
        put('result', 'limitResult', row(t('limitResult'), chooser, chooser, { shape: 'stacked' })),
        put('kind', 'limitKind', row(t('limitKind'), kind, kind, { shape: 'stacked' })),
        put('limit', 'limitValue', valueRow),
        put('source', 'limitSource', row(t('limitSource'), source, source, { ...loose, hint: t('limitSource.hint') })),
        put('note', 'limitNote', row(t('limitNote'), note, note, loose)),
      ),
    );
  });

  const element = h('form', { class: 'form', onsubmit: (event: Event) => event.preventDefault() });
  append(element, [
    h('p', { class: 'muted' }, t('limitsIntro')),
    rows.length > 0 ? h('ol', null, rows) : h('p', { class: 'hint' }, t('noLimits')),
    button(t('addLimit'), () => change([...limits, newLimit()], `limits[${limits.length}].result`), 'ghost small', 'plus'),
  ]);

  return {
    element,
    places,
    offer: (next) => {
      if (JSON.stringify(choices) === JSON.stringify(next)) return;
      choices = next;
      for (const show of offered) show();
    },
  };
}
