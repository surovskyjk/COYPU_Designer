// New, open, save and export. The Rust side asks for the place and never tells it; the page knows the file's name only.
import { api, isFailure, type ExportKind, type Item, type Opened } from './api';
import { ask } from './dom';
import { language, t } from './i18n';
import { solved, tellNews, warn, type Topic, type Way } from './notice';
import { allBadTexts, editCount, failureText, isSaved, show, store, tell } from './store';

/** True when the open calculation may be left: it is saved, or the user gives the changes up. */
async function mayLeave(): Promise<boolean> {
  if (!store.changed) return true;
  const answer = await ask(t('unsavedTitle'), [t('unsavedText', store.calculation.name)], [
    { value: 'save', label: t('save'), kind: 'main' },
    { value: 'drop', label: t('dontSave') },
    { value: 'cancel', label: t('cancel') },
  ]);
  if (answer === 'drop') return true;
  return answer === 'save' && (await save(false));
}

let busy = false;

/** One file action at a time: a second one would act on a calculation that is about to change. */
async function alone<T>(topic: Topic, action: () => Promise<T>, otherwise: T, ways: () => Way[] = () => []): Promise<T> {
  if (busy) return otherwise;
  busy = true;
  try {
    return await action();
  } catch (error) {
    const text = failureText(error);
    warn(topic, 'error', topic === 'save' && store.changed ? `${text}\n${t('changesStay')}` : text, ways());
    return otherwise;
  } finally {
    busy = false;
  }
}

/** Shows another calculation. What was said about the last one does not hold for it, and its ways would act on the wrong one. */
function begin(opened: Opened): void {
  show(opened);
  for (const topic of ['open', 'save', 'export'] as const) solved(topic);
}

/** Starts a calculation with one empty item. False if the user stays with the open one. */
export async function startNew(): Promise<boolean> {
  if (!(await mayLeave())) return false;
  return alone('open', async () => {
    const opened = await api.create(t('newName'));
    opened.calculation.items = [{}];
    begin(opened);
    return true;
  }, false);
}

export async function openFile(): Promise<boolean> {
  if (!(await mayLeave())) return false;
  return alone('open', async () => {
    const opened = await api.open(language());
    if (opened) {
      begin(opened);
    }
    return opened !== null;
  }, false);
}

/** Makes a new calculation of an example. */
export async function openItem(name: string, item: Item): Promise<boolean> {
  if (!(await mayLeave())) return false;
  return alone('open', async () => {
    const opened = await api.create(name);
    opened.calculation.items = [{ ...structuredClone(item), name }];
    begin(opened);
    return true;
  }, false);
}

/** Saves the calculation. False if it is in no file afterwards. */
export async function save(elsewhere: boolean): Promise<boolean> {
  // The place itself may be the reason, such as a folder where nobody may write.
  const ways = () => [
    { label: t('again'), press: () => void save(elsewhere) },
    { label: t('saveAs'), press: () => void save(true) },
  ];
  const action = async () => {
    const before = { id: store.calculation.id, edits: editCount(), texts: allBadTexts() };
    const write = (replaceChanged: boolean) => api.save(store.calculation, elsewhere, replaceChanged, language());
    let saved: Opened | null;
    try {
      saved = await write(false);
    } catch (error) {
      if (!isFailure(error) || error.code !== 'changed_on_disk') throw error;
      const answer = await ask(t('changedTitle'), [t('changedText', error.detail)], [
        { value: 'replace', label: t('replace') },
        { value: 'cancel', label: t('cancel') },
      ]);
      saved = answer === 'replace' ? await write(true) : null;
    }
    if (!saved) return false;

    isSaved(saved, before.edits);
    const name = saved.file_name ?? '';
    const copy = before.id !== saved.calculation.id;
    const left = before.texts.join('; ');
    const done = t(copy ? 'savedCopy' : 'saved', name);
    solved('save');
    if (left) warn('save', 'warning', `${done}\n${t('badNumbersSaved', left)}`);
    else tellNews(done);
    return true;
  };
  return alone('save', action, false, ways);
}

export async function exportAs(kind: ExportKind): Promise<void> {
  const action = async () => {
    const written = await api.export(store.calculation, kind, language());
    if (!written) return;
    const done = t('exported', written.file_name);
    solved('export');
    if (written.left_out > 0) warn('export', 'warning', `${done}\n${t('leftOut', written.left_out)}`);
    else tellNews(done);
  };
  await alone('export', action, undefined, () => [{ label: t('again'), press: () => void exportAs(kind) }]);
}

export async function closeWindow(): Promise<void> {
  // A question is open already: its answer comes first.
  if (document.querySelector('dialog[open]')) return;
  if (!(await mayLeave())) return;
  await api.closeWindow().catch(tell);
}
