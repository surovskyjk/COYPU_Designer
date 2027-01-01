// The form of one calculation, made from the list in `fields.ts`. It writes into the item and marks what the Rust side
// says about a field. Typing never rebuilds the form; only a change of method or of the rows does.
import type { Item, Json, JsonObject, Maths, Part, PartName } from '../api';
import { append, button, h, iconButton } from '../dom';
import { t, type TextKey } from '../i18n';
import { maths } from '../maths';
import { badTexts, edited } from '../store';
import { surfacesOf } from '../surfaces';
import { numberInput, row, select, textInput, withUnit, type Row, type Shape, type Typed } from './controls';
import { FORM, QUANTITIES, unitText, type Field, type Section } from './fields';
import { changeOption, commonUnit, newRow, withUnits } from './lists';
import { getAt, nearest, pathText, setAt, type Path } from './path';
import { Places } from './places';
import { askForWheels } from './wheels';

export interface Form {
  element: HTMLElement;
  places: Places;
  /** Shows what the results tell about the fields: their symbols, and the surfaces between the layers. */
  outcome?: (part: Part | undefined, chosen: string | undefined) => void;
}

type Measure = Field & { kind: 'measure' };
type List = Field & { kind: 'list' };

const isObject = (value: Json | undefined): value is JsonObject => typeof value === 'object' && !Array.isArray(value);

/** The symbols of the fields as the formulas have them. An unfinished calculation has no formulas, so they are kept. */
const symbols = new Map<string, Maths>();

/** `rebuild` makes the form anew and gives the focus to the field at a path. */
export function partForm(item: Item, part: PartName, rebuild: (focus?: string) => void): Form {
  // An item is an object of JSON; the casts below only say so.
  const root = item as unknown as JsonObject;
  const texts = badTexts(item);
  const places = new Places(texts);
  /** What shows a surface: the lowest one first. */
  const surfaces: { row: HTMLElement; name: HTMLElement; value: HTMLElement }[] = [];
  const wrongOrder = h('p', { class: 'hint-line', hidden: true }, t('wrongOrder'));

  /** Writes a value; one that is taken away leaves no empty text behind. */
  const write = (path: Path, value: Json | undefined) => {
    setAt(root, path, value);
    edited(places.label(pathText(path)), pathText(path));
  };

  /** Keeps a number in the file and a text that is no number beside it. */
  const take = (path: Path, typed: Typed, set: (value: number | undefined) => void) => {
    const key = pathText(path);
    if ('problem' in typed) texts.set(key, typed.text);
    else texts.delete(key);
    set('value' in typed ? typed.value : undefined);
  };

  /** A number with its unit. `shared` is the unit of a whole column, which is chosen at its head. */
  const measure = (field: Measure, path: Path, full: string, shape?: Shape, shared?: { unit: string }): HTMLElement => {
    const value = getAt(root, path);
    const units = QUANTITIES[field.quantity];
    const start = isObject(value) ? value : {};
    const own = { unit: typeof start['unit'] === 'string' ? start['unit'] : units[0] };
    const used = shared ?? own;
    const input = numberInput(
      { value: numberOf(start['value']), text: texts.get(pathText(path)) },
      (typed) => take(path, typed, (value) => write(path, value === undefined ? undefined : { value, unit: used.unit })),
      (problem) => made.problem(problem),
    );
    const around = shared
      ? input
      : withUnit(input, units, own.unit, full, (chosen) => {
          // The digits stay as they were typed: the program never changes a number of the user.
          own.unit = chosen;
          const now = getAt(root, [...path, 'value']);
          write(path, now === undefined ? { unit: chosen } : { value: now, unit: chosen });
        });
    const made = row(shape === 'cell' ? full : t(field.label), input, around, { hint: field.hint && t(field.hint), optional: field.optional, shape });
    return places.add(path, made, full, field.optional);
  };

  const make = (field: Field, parent: Path, prefix: string, shape?: Shape): HTMLElement[] => {
    const path = [...parent, field.key];
    if (field.kind === 'group') return field.fields.flatMap((inner) => make(inner, path, prefix, shape));
    const value = getAt(root, path);
    const label = t(field.label);
    const full = prefix ? `${prefix}: ${label}` : label;
    const more = { hint: field.hint && t(field.hint), optional: field.optional, shape };

    switch (field.kind) {
      case 'measure':
        return [measure(field, path, full, shape)];
      case 'number': {
        const input = numberInput(
          { value: numberOf(value), text: texts.get(pathText(path)) },
          (typed) => take(path, typed, (value) => write(path, value)),
          (problem) => made.problem(problem),
        );
        const made = row(label, input, h('div', { class: 'measure' }, input), more);
        return [places.add(path, made, full, field.optional)];
      }
      case 'text': {
        const input = textInput(typeof value === 'string' ? value : '', field.longest, (text) => write(path, text || undefined));
        return [places.add(path, row(label, input, input, { ...more, shape: shape ?? 'wide' }), full, field.optional)];
      }
      case 'word': {
        const options = [{ value: '', label: t(field.none) }, ...field.words.map(({ value, label }) => ({ value, label: t(label) }))];
        const control = select(options, typeof value === 'string' ? value : '', (word) => write(path, word || undefined));
        return [places.add(path, row(label, control, control, { shape: shape ?? 'wide' }), full, field.optional)];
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
        const made = row(label, control, control, { ...more, shape: shape ?? 'wide' });
        return [places.add(path, made, full), ...(chosen?.fields ?? []).flatMap((inner) => make(inner, path, prefix, shape))];
      }
      case 'list':
        return [field.list === 'wheels' ? wheels(field, path) : layers(field, path, [])];
    }
  };

  /** The rows of a list, and what changes them. */
  const listAt = (path: Path, kindOfRow: TextKey) => {
    const value = getAt(root, path);
    const rows = (Array.isArray(value) ? value : []) as JsonObject[];
    const change = (step: string, next: JsonObject[], focus?: string) => {
      // The numbers of the rows change, and with them the places of texts that are not numbers.
      for (const key of [...texts.keys()]) if (nearest([pathText(path)], key)) texts.delete(key);
      setAt(root, path, next);
      edited(step);
      rebuild(focus);
    };
    /** The keyboard goes on in the row that takes the place, or at the button for a new one. */
    const remove = (i: number, key: string) => {
      const next = rows.filter((_, j) => j !== i);
      change(`${t('removeRow')}: ${t(kindOfRow, i + 1)}`, next, pathText(next.length > 0 ? [...path, Math.min(i, next.length - 1), key] : path));
    };
    return { rows, change, remove };
  };

  /** A list with the place where the Rust side says what is wrong with it as a whole. */
  const listElement = (field: List, path: Path, add: HTMLButtonElement, ...content: (Node | false)[]): HTMLElement => {
    const message = h('p', { class: 'problem', role: 'alert' });
    const element = h('div', { class: 'list' }, content, message);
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

  /** Wheels stand in a table. Its columns have one unit each, unless the file has several in one column. */
  const wheels = (field: List, path: Path): HTMLElement => {
    const { rows, change, remove } = listAt(path, field.row);
    const columns = field.fields.filter((inner): inner is Measure => inner.kind === 'measure');
    const heads = columns.map((column) => ({ column, shared: commonUnit(rows, column.key, QUANTITIES[column.quantity][0]) }));
    const head = heads.map(({ column, shared }) =>
      h(
        'th',
        { scope: 'col' },
        t(column.label),
        shared &&
          select(
            QUANTITIES[column.quantity].map((value) => ({ value, label: unitText(value) })),
            shared.unit,
            (unit) => {
              shared.unit = unit;
              setAt(root, path, withUnits(rows, column.key, unit));
              edited(t('unitOf', t(column.label)));
            },
            t('unitOf', t(column.label)),
          ),
      ),
    );
    const lines = rows.map((_, i) => {
      const title = t(field.row, i + 1);
      return h(
        'tr',
        null,
        h('th', { scope: 'row' }, title),
        heads.map(({ column, shared }) => h('td', null, measure(column, [...path, i, column.key], `${title}: ${t(column.label)}`, 'cell', shared))),
        h('td', null, iconButton(`${t('removeRow')}: ${title}`, 'delete', () => remove(i, columns[0]?.key ?? ''))),
      );
    });
    // A new wheel has the units of the others.
    const unitOf = (i: number) => heads[i]?.shared?.unit ?? QUANTITIES[(columns[i] as Measure).quantity][0];
    const empty = () => Object.fromEntries(columns.map(({ key }, i) => [key, { unit: unitOf(i) }]));
    const add = button(t(field.add), () => change(t(field.add), [...rows, empty()], pathText([...path, rows.length, columns[0]?.key ?? ''])), 'plain', 'add');
    const several = button(
      t('addWheels'),
      () =>
        void askForWheels(rows.length, unitOf(0), unitOf(1)).then((made) => {
          if (made.length > 0) change(t('addWheels'), [...rows, ...made], pathText([...path, rows.length, columns[0]?.key ?? '']));
        }),
      'plain',
      'add',
    );
    const table =
      rows.length > 0 && h('table', { class: 'loads' }, h('thead', null, h('tr', null, h('td'), head, h('td'))), h('tbody', null, lines));
    return listElement(field, path, add, h('p', { class: 'muted' }, h('small', null, t('load.hint'))), table, h('div', { class: 'actions' }, add, several));
  };

  /** A surface between two layers. Its name comes from the Rust side, because it depends on both. */
  const surface = (i: number): HTMLElement => {
    const [name, value] = [h('b'), h('span', { class: 'surface-value' })];
    const row = h('div', { class: 'surface-row' }, name, value);
    surfaces[i] = { row, name, value };
    return row;
  };

  /** Layers stand as in the track, the lowest one last. `ground` are the fields for what lies under them. */
  const layers = (field: List, path: Path, ground: Field[]): HTMLElement => {
    const { rows, change, remove } = listAt(path, field.row);
    const swap = (a: number, b: number) => {
      const next = [...rows];
      [next[a], next[b]] = [next[b] as JsonObject, next[a] as JsonObject];
      change(t('moveLayer'), next, pathText([...path, b, 'kind']));
    };
    const cards = rows.map((values, i) => {
      const title = t(field.row, i + 1);
      const kind = field.fields.find((inner) => inner.kind === 'word');
      const word = kind?.kind === 'word' ? kind.words.find(({ value }) => value === values['kind']) : undefined;
      const name = typeof values['name'] === 'string' ? values['name'] : word && t(word.label);
      const prefix = name ? `${title} (${name})` : title;
      const [first, ...others] = field.fields.map((inner) => make(inner, [...path, i], prefix, inner === kind ? 'cell' : undefined));
      return h(
        'li',
        { class: 'card' },
        h(
          'div',
          { class: 'card-head' },
          first,
          // The first layer of the file is the lowest one.
          h('span', { class: 'card-actions' }, [
            iconButton(`${t('moveUp')}: ${prefix}`, 'up', () => swap(i, i + 1), i === rows.length - 1 && t('isTop')),
            iconButton(`${t('moveDown')}: ${prefix}`, 'down', () => swap(i, i - 1), i === 0 && t('isBottom')),
            iconButton(`${t('removeRow')}: ${prefix}`, 'delete', () => remove(i, 'kind')),
          ]),
        ),
        others.flat(),
      );
    });
    const add = button(t(field.add), () => change(t(field.add), [newRow('layers', rows), ...rows], pathText([...path, 0, 'kind'])), 'plain', 'add');
    // From top to bottom: the surface on a layer, then the layer.
    const stack = cards.flatMap((card, i) => [card, h('li', null, surface(i + 1))]).reverse();
    const under = ground.length > 0 && h('div', { class: 'card' }, ground.flatMap((inner) => make(inner, [part], inner.kind === 'measure' ? t('under_layers') : '')));
    return listElement(field, path, add, wrongOrder, h('ol', null, stack, h('li', null, surface(0), under)), add);
  };

  const fieldsOf = ({ ground, fields }: Section): HTMLElement[] => {
    const [first, ...others] = fields;
    if (ground && first?.kind === 'list') return [layers(first, [part, first.key], others)];
    return fields.flatMap((inner) => make(inner, [part], ''));
  };

  const element = h('form', { class: 'form', onsubmit: (event: Event) => event.preventDefault() });
  for (const section of FORM[part]) {
    append(element, [h('fieldset', null, h('legend', null, t(section.title)), fieldsOf(section))]);
  }

  return {
    element,
    places,
    outcome: (result, chosen) => {
      for (const { symbol, origin } of result?.sheet?.steps ?? []) {
        if (origin.type === 'input') symbols.set(`${part}.${origin.field}`, symbol);
      }
      for (const { path } of places.all()) {
        const symbol = symbols.get(path);
        if (symbol) places.symbol(path, () => maths(symbol));
      }
      if (part !== 'substructure') return;
      wrongOrder.hidden = result?.surfaces?.in_order !== false;
      surfacesOf(item, result, chosen).forEach(({ name, value, chosen }, i) => {
        const shown = surfaces[i];
        if (!shown) return;
        shown.name.textContent = name || (i > 0 && value ? t('topOfLayer') : '');
        // The modulus of the lowest one is the field below it.
        shown.value.textContent = i > 0 ? value : '';
        shown.row.classList.toggle('chosen', chosen);
        shown.row.classList.toggle('nameless', !name);
      });
    },
  };
}

function numberOf(value: Json | undefined): number | undefined {
  return typeof value === 'number' ? value : undefined;
}
