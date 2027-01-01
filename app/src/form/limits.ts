// The limit of a result, in a window of its own. Which results can have one, and in which units, comes from the Rust
// side; the value is always the user's.
import { api, type Item, type JsonObject, type Outcome } from '../api';
import { h, showDialog, type Answer } from '../dom';
import { language, t } from '../i18n';
import { badTexts, edited, failureText } from '../store';
import { numberInput, row, select, setOptions, textInput, withUnit, type Row } from './controls';
import { nearest, pathText } from './path';
import { Places } from './places';

type Choices = Outcome['can_have_limit'];

/** Opens the limit at a number of the item, or a new one, where `result` is the result that it is for. */
export async function openLimit(item: Item, outcome: Outcome | null, at: { number: number } | { result?: string }): Promise<boolean> {
  const choices: Choices = outcome?.can_have_limit ?? [];
  const limits = item.limits ?? [];
  const number = 'number' in at ? at.number : limits.length;
  const texts = badTexts(item);
  // The window works on a copy. "Cancel" leaves the item as it was.
  const draft: JsonObject = structuredClone(limits[number]) ?? {};
  if (!('number' in at) && at.result) draft['result'] = at.result;
  const unitsOf = (key: unknown) => choices.find((choice) => choice.key === key)?.units;
  const measure = (draft['limit'] ?? {}) as JsonObject;
  let unit = typeof measure['unit'] === 'string' ? measure['unit'] : (unitsOf(draft['result'])?.[0] ?? '1');
  let text = texts.get(pathText(['limits', number, 'limit']));
  let value = typeof measure['value'] === 'number' ? measure['value'] : undefined;
  const typed = new Map<string, string>();
  const places = new Places(typed);
  const rows: Row[] = [];
  const put = (key: string, made: Row, optional = false) => {
    rows.push(made);
    return places.add(['limits', number, key], made, '', optional);
  };
  const write = (key: string, value: string) => {
    if (value) draft[key] = value;
    else delete draft[key];
  };

  // A result of an unfinished calculation has no name yet; its key stands for it.
  const known = choices.map(({ key, label }) => ({ value: key, label }));
  const chosen = String(draft['result'] ?? '');
  if (chosen && !known.some(({ value }) => value === chosen)) known.push({ value: chosen, label: chosen });
  const result = select([{ value: '', label: t('choose') }, ...known], chosen, (key) => {
    write('result', key);
    const units = unitsOf(key);
    if (units && !units.includes(unit)) unit = units[0] ?? '1';
    showUnits();
  });
  const kinds = [
    { value: '', label: t('choose') },
    { value: 'max', label: t('kind.max') },
    { value: 'min', label: t('kind.min') },
  ];
  const kind = select([], '', (value) => write('kind', value));
  setOptions(kind, kinds, String(draft['kind'] ?? ''));

  const input = numberInput(
    { value, text },
    (read) => {
      value = 'value' in read ? read.value : undefined;
      text = 'problem' in read ? read.text : undefined;
    },
    (problem) => valueRow.problem(problem),
  );
  const units = h('div', null);
  const showUnits = () => {
    units.replaceChildren(withUnit(input, unitsOf(draft['result']) ?? [unit], unit, t('limitValue'), (next) => (unit = next)));
  };
  showUnits();
  const valueRow = row(t('limitValue'), input, units);
  const source = textInput(String(draft['source'] ?? ''), 200, (text) => write('source', text));
  const note = textInput(String(draft['note'] ?? ''), 500, (text) => write('note', text));

  const body = [
    put('result', row(t('limitResult'), result, result, { shape: 'stacked' })),
    put('kind', row(t('limitKind'), kind, kind)),
    put('limit', valueRow),
    put('source', row(t('limitSource'), source, source, { shape: 'stacked', optional: true, hint: t('limitSource.hint') }), true),
    put('note', row(t('limitNote'), note, note, { shape: 'stacked', optional: true }), true),
    h('p', { class: 'muted' }, h('small', null, t('limitsIntro'))),
  ];

  let done = false;
  const finish = (next: JsonObject[]) => {
    for (const key of [...texts.keys()]) if (nearest(['limits'], key)) texts.delete(key);
    if (next.length > 0) item.limits = next;
    else delete item.limits;
    edited(t('limit'));
    done = true;
  };
  const use = (): boolean => {
    // A limit that lacks something compares nothing, so the window asks for it before it closes.
    const needed = [!draft['result'], !draft['kind'], value === undefined && text === undefined];
    needed.forEach((needed, i) => {
      if (i === 2 && text !== undefined) return;
      rows[i]?.problem(needed ? t('valueNeeded') : '');
    });
    const wrong = text !== undefined ? 2 : needed.indexOf(true);
    if (wrong >= 0) {
      rows[wrong]?.control.focus();
      return false;
    }
    const next = [...limits];
    next[number] = { ...draft, limit: { value: value as number, unit } };
    void check(next);
    return false;
  };
  /** Closes the window when the Rust side accepts the limit, and else shows why it does not. */
  const check = async (next: JsonObject[]) => {
    try {
      const { refusals } = await api.evaluate({ ...item, limits: next }, language());
      const mine = refusals.filter(({ path }) => nearest([`limits[${number}]`], path));
      // A refusal of the limit as a whole, such as a second one of the same kind, stands at its result.
      places.mark(mine.map(({ path, message }) => ({ path: path === `limits[${number}]` ? `${path}.result` : path, message })), []);
      if (mine.length > 0) return;
      finish(next);
      window.close();
    } catch (error) {
      // A message behind this window would be out of reach.
      rows[0]?.problem(failureText(error));
    }
  };
  const remove: Answer = { label: t('removeLimit'), kind: 'left', press: () => finish(limits.filter((_, i) => i !== number)) };
  const window = { close: () => {} };
  const answers = [...('number' in at ? [remove] : []), { label: t('use'), kind: 'main', press: use }, { label: t('cancel') }];
  const closed = showDialog(t('limit'), body, answers, 'limit-window', window);
  (draft['result'] ? (draft['kind'] ? input : kind) : result).focus();
  await closed;
  return done;
}
