// Several wheels at once, for example those of a whole wagon.
import type { JsonObject } from '../api';
import { h, showDialog } from '../dom';
import { t, type TextKey } from '../i18n';
import { numberInput, row, typed, type Row } from './controls';
import { unitText } from './fields';
import { wheelsInRow } from './lists';

/** The greatest number of wheels that a calculation takes; the Rust side refuses more. */
export const MOST_WHEELS = 200;

/** Asks for wheels at even distances. Gives none after "Cancel". */
export async function askForWheels(there: number, place: string, force: string): Promise<JsonObject[]> {
  let made: JsonObject[] = [];
  const rows: { row: Row; input: HTMLInputElement }[] = [];
  const ask = (label: TextKey, unit: string) => {
    const input = numberInput({}, () => {}, (problem) => made.problem(problem));
    const made = row(t(label), input, h('div', { class: 'measure' }, input, unit && h('span', { class: 'unit' }, unitText(unit))));
    rows.push({ row: made, input });
    return made.element;
  };
  const fields = [ask('wheels.count', ''), ask('wheels.first', place), ask('wheels.distance', place), ask('load', force)];

  /** The numbers, or none while one of them cannot be used. */
  const numbers = (): number[] | null => {
    const most = MOST_WHEELS - there;
    const found = rows.map(({ row, input }, i) => {
      const read = typed(input.value);
      const value = 'value' in read ? read.value : undefined;
      let problem = 'problem' in read ? read.problem : value === undefined ? t('valueNeeded') : '';
      if (i === 0 && value !== undefined && !(Number.isInteger(value) && value >= 1 && value <= most)) problem = t('wheels.most', most);
      row.problem(problem);
      return problem ? undefined : value;
    });
    const wrong = found.indexOf(undefined);
    rows[wrong]?.input.focus();
    return wrong < 0 ? (found as number[]) : null;
  };
  const use = () => {
    const [count, first, distance, load] = numbers() ?? [];
    if (count === undefined || first === undefined || distance === undefined || load === undefined) return false;
    made = wheelsInRow(count, first, distance, load, place, force);
    return true;
  };
  const shown = showDialog(t('wheels.title'), [...fields, h('p', { class: 'muted' }, h('small', null, t('load.hint')))], [
    { label: t('add'), kind: 'main', press: use },
    { label: t('cancel') },
  ]);
  rows[0]?.input.focus();
  await shown;
  return made;
}
