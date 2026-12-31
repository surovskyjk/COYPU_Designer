// The form of one calculation, made from the list in `fields.ts`. It writes into the item and marks what the Rust side
// says about a field. Typing never rebuilds the form; only a change of method or of the rows does.
import type { Item, Json, JsonObject, PartName } from '../api';
import { append, button, h, iconButton } from '../dom';
import { t } from '../i18n';
import { badTexts, edited } from '../store';
import { numberInput, row, select, textInput, withUnit, type Row, type Typed } from './controls';
import { FORM, QUANTITIES, type Field } from './fields';
import { changeOption, newRow } from './lists';
import { getAt, nearest, pathText, setAt, type Path } from './path';
import { Places } from './places';

export interface Form {
  element: HTMLElement;
  places: Places;
}

const isObject = (value: Json | undefined): value is JsonObject => typeof value === 'object' && !Array.isArray(value);

/** `rebuild` makes the form anew and gives the focus to the field at a path. */
export function partForm(item: Item, part: PartName, rebuild: (focus?: string) => void): Form {
  // An item is an object of JSON; the casts below only say so.
  const root = item as unknown as JsonObject;
  const texts = badTexts(item);
  const places = new Places(texts);

  /** Writes a value; one that is taken away leaves no empty text behind. */
  const write = (path: Path, value: Json | undefined) => {
    setAt(root, path, value);
    edited();
  };

  /** Keeps a number in the file and a text that is no number beside it. */
  const take = (path: Path, typed: Typed, made: Row, set: (value: number | undefined) => void) => {
    const key = pathText(path);
    const wrong = 'problem' in typed;
    if (wrong) texts.set(key, typed.text);
    else texts.delete(key);
    made.problem(wrong ? typed.problem : '');
    set('value' in typed ? typed.value : undefined);
  };

  const make = (field: Field, parent: Path, prefix: string, stacked: boolean): HTMLElement[] => {
    const path = [...parent, field.key];
    if (field.kind === 'group') return field.fields.flatMap((inner) => make(inner, path, prefix, stacked));
    const value = getAt(root, path);
    const label = t(field.label);
    const full = prefix ? `${prefix}: ${label}` : label;
    const more = { hint: field.hint && t(field.hint), optional: field.optional, shape: stacked ? ('stacked' as const) : undefined };
    const text = texts.get(pathText(path));

    switch (field.kind) {
      case 'measure': {
        const units = QUANTITIES[field.quantity];
        const start = isObject(value) ? value : {};
        let unit = typeof start['unit'] === 'string' ? start['unit'] : units[0];
        const input = numberInput({ value: numberOf(start['value']), text }, (typed) =>
          take(path, typed, made, (value) => write(path, value === undefined ? undefined : { value, unit })),
        );
        const around = withUnit(input, units, unit, full, (chosen) => {
          // The digits stay as they were typed: the program never changes a number of the user.
          unit = chosen;
          const now = getAt(root, [...path, 'value']);
          write(path, now === undefined ? { unit } : { value: now, unit });
        });
        const made = row(label, input, around, more);
        return [places.add(path, made, full, field.optional)];
      }
      case 'number': {
        const input = numberInput({ value: numberOf(value), text }, (typed) =>
          take(path, typed, made, (value) => write(path, value)),
        );
        const made = row(label, input, input, more);
        return [places.add(path, made, full, field.optional)];
      }
      case 'text': {
        const input = textInput(typeof value === 'string' ? value : '', field.longest, (text) => write(path, text || undefined));
        return [places.add(path, row(label, input, input, more), full, field.optional)];
      }
      case 'choice': {
        const now = isObject(value) ? value : undefined;
        const chosen = field.options.find((option) => option.type === now?.['type']);
        const options = [{ value: '', label: t('choose') }, ...field.options.map(({ type, label }) => ({ value: type, label: t(label) }))];
        const control = select(options, chosen?.type ?? '', (type) => {
          const next = field.options.find((option) => option.type === type);
          for (const key of [...texts.keys()]) if (nearest([pathText(path)], key)) texts.delete(key);
          write(path, next && changeOption(chosen, next, now ?? {}));
          rebuild(pathText(path));
        });
        const made = row(label, control, control, { ...more, shape: more.shape ?? 'wide' });
        return [places.add(path, made, full), ...(chosen?.fields ?? []).flatMap((inner) => make(inner, path, prefix, stacked))];
      }
      case 'list':
        return [list(field, path)];
    }
  };

  const list = (field: Field & { kind: 'list' }, path: Path): HTMLElement => {
    const value = getAt(root, path);
    const rows = (Array.isArray(value) ? value : []) as JsonObject[];
    const layers = field.list === 'layers';
    const change = (next: JsonObject[], focus?: string) => {
      // The numbers of the rows change, and with them the places of texts that are not numbers.
      for (const key of [...texts.keys()]) if (nearest([pathText(path)], key)) texts.delete(key);
      write(path, next);
      rebuild(focus);
    };
    const swap = (a: number, b: number) => {
      const next = [...rows];
      [next[a], next[b]] = [next[b] as JsonObject, next[a] as JsonObject];
      change(next);
    };
    const made = rows.map((values, i) => {
      const title = t(field.row, i + 1);
      const name = typeof values['name'] === 'string' ? values['name'] : '';
      const inner = field.fields.flatMap((inner) => make(inner, [...path, i], name ? `${title} (${name})` : title, true));
      return h(
        'li',
        { class: `list-row ${field.list}` },
        h(
          'div',
          { class: 'list-head' },
          h('strong', null, title),
          h('span', { class: 'list-actions' }, [
            // Layers stand as in the ground: the first of the file is the lowest one.
            layers && iconButton(`${t('moveUp')}: ${title}`, 'up', () => swap(i, i + 1), i === rows.length - 1),
            layers && iconButton(`${t('moveDown')}: ${title}`, 'down', () => swap(i, i - 1), i === 0),
            iconButton(`${t('removeRow')}: ${title}`, 'delete', () => change(rows.filter((_, j) => j !== i))),
          ]),
        ),
        h('div', { class: 'list-fields' }, inner),
      );
    });
    if (layers) made.reverse();
    const first = field.fields[0]?.key ?? '';
    const add = button(
      t(field.add),
      () => change([...rows, newRow(field.list, rows)], pathText([...path, rows.length, first])),
      'small',
      'add',
    );
    const message = h('p', { class: 'problem', role: 'alert' });
    const element = h('div', { class: 'list' }, layers && add, made.length > 0 && h('ol', null, made), !layers && add, message);
    const asRow: Row = {
      element,
      control: add,
      problem: (text) => {
        message.textContent = text;
        element.classList.toggle('wrong', text !== '');
      },
      needed: (needed) => element.classList.toggle('needed', needed),
    };
    return places.add(path, asRow, t(field.label));
  };

  const element = h('form', { class: 'form', onsubmit: (event: Event) => event.preventDefault() });
  for (const { title, fields } of FORM[part]) {
    append(element, [
      h('fieldset', null, title && h('legend', null, t(title)), fields.flatMap((inner) => make(inner, [part], '', false))),
    ]);
  }

  return { element, places };
}

function numberOf(value: Json | undefined): number | undefined {
  return typeof value === 'number' ? value : undefined;
}
