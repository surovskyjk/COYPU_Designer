// What the main screen says about a calculation, and what its field for commands finds.
import { expect, test, vi } from 'vitest';
import type { Item, Outcome } from '../src/api';
import { countKept, setLanguage } from '../src/i18n';
import { COUNTS } from '../src/i18n/counts';
import { find, plain, type Found } from '../src/views/finder';
import { stateOf } from '../src/views/tree';

vi.stubGlobal('document', { documentElement: {} });

const outcome = (parts: unknown[], checks: unknown[] = []) => ({ parts, checks }) as unknown as Outcome;
const worked = { type: 'track', refusals: [], missing: [], calculation: {} };
const check = (result: string, status: string) => ({ result, status });

test('the tree has a sign and words for every state of a calculation', () => {
  setLanguage('en');
  const item: Item = { track: {} };
  expect(stateOf({}, 'track', undefined)).toEqual({ sign: 'waiting', text: 'Not entered' });
  expect(stateOf(item, 'track', undefined).sign).toBe('waiting');
  expect(stateOf(item, 'track', outcome([{ ...worked, calculation: undefined }]))).toEqual({ sign: 'waiting', text: 'Unfinished' });
  expect(stateOf(item, 'track', outcome([{ ...worked, refusals: [{}] }]))).toEqual({ sign: 'error', text: 'Not accepted' });
  // What has no limit is worked out, and nothing more is said about it.
  expect(stateOf(item, 'track', outcome([worked], [check('welded_rail.gap', 'not_passed')]))).toEqual({ sign: 'done', text: 'Worked out, no limit' });
  const checks = [check('track.a', 'passed'), check('track.b', 'passed')];
  expect(stateOf(item, 'track', outcome([worked], checks))).toEqual({ sign: 'done', text: '2 of 2 limits kept' });
  expect(stateOf(item, 'track', outcome([worked], [...checks, check('track.c', 'not_passed')]))).toEqual({ sign: 'warning', text: '1 of 3 limits is not kept' });
});

test('a number of limits is said as people say it', () => {
  const { kept, notKept } = COUNTS.cs;
  expect(notKept(1, 3)).toBe('1 ze 3 mezí není dodržena');
  expect(notKept(3, 5)).toBe('3 z 5 mezí nejsou dodrženy');
  expect(notKept(5, 14)).toBe('5 ze 14 mezí není dodrženo');
  expect(notKept(5, 11)).toBe('5 z 11 mezí není dodrženo');
  expect(kept(1, 1)).toBe('1 z 1 meze dodržena');
  expect(kept(12, 12)).toBe('12 ze 12 mezí dodrženo');
  expect(COUNTS.de.notKept(2, 3)).toBe('2 von 3 Grenzwerten sind nicht eingehalten');
  setLanguage('en');
  expect([countKept(3, 3), countKept(1, 3)]).toEqual(['3 of 3 limits kept', '2 of 3 limits are not kept']);
});

test('the field for commands finds words without their marks, from their beginning', () => {
  const found = (group: Found['group'], label: string, note?: string): Found => ({ group, label, ...(note && { note }), run: () => {} });
  const all = [
    found('finder.commands', 'Uložit', 'Ctrl S'),
    found('finder.fields', 'Jistota, pod kolejovým ložem', 'Kolejnice, pražec a lože'),
    found('finder.results', 'Ekvivalentní modul přetvárnosti na zemní pláni', '48,36 MPa'),
    found('finder.results', 'Modul podloží', '52 MPa'),
  ];
  const labels = (typed: string, most = 16) => find(all, typed, most).map(({ label }) => label);
  expect(plain('Zemní PLÁŇ')).toBe('zemni plan');
  expect(labels('zemni pla')).toEqual(['Ekvivalentní modul přetvárnosti na zemní pláni']);
  // The name that begins with the word comes first.
  expect(labels('modul')).toEqual(['Modul podloží', 'Ekvivalentní modul přetvárnosti na zemní pláni']);
  expect(labels('kolejnice jistota')).toEqual(['Jistota, pod kolejovým ložem']);
  // The keys of a command are no name of it.
  expect(labels('ctrl')).toEqual([]);
  // Where no word begins so, a part of a word will do.
  expect(labels('lozit')).toEqual(['Uložit']);
  expect(labels('')).toHaveLength(4);
});
