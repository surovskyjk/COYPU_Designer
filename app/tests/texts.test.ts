import { expect, test } from 'vitest';
import readme from '../../README.md?raw';
import { cs } from '../src/i18n/cs';
import { de } from '../src/i18n/de';
import { en, type TextKey } from '../src/i18n/en';
import { systemLanguage } from '../src/i18n';

const keys = Object.keys(en) as TextKey[];
const sources = import.meta.glob('../src/**/*.ts', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const code = Object.entries(sources)
  .filter(([path]) => !/i18n\/(en|cs|de)\.ts$/.test(path))
  .map(([, text]) => text)
  .join('\n');

test.each([
  ['cs', cs],
  ['de', de],
])('every text in %s has the places for its values', (_, texts) => {
  for (const key of keys) {
    expect(texts[key], key).not.toBe('');
    expect(texts[key].split('{}').length, key).toBe(en[key].split('{}').length);
    expect(/[.…]$/.test(texts[key]), key).toBe(/[.…]$/.test(en[key]));
  }
});

test('every text is used', () => {
  // Some keys are put together from a name, for example `nav.${name}`.
  const composed = [...code.matchAll(/`([a-z.]+)\$\{/g)].map((match) => match[1] as string).filter((start) => start.endsWith('.'));
  const unused = keys.filter((key) => !code.includes(`'${key}'`) && !composed.some((start) => key.startsWith(start)));
  // Their names are those of the calculations.
  expect(unused.filter((key) => !['substructure', 'track', 'welded_rail'].includes(key))).toEqual([]);
});

test('the program starts in a language of the system', () => {
  expect(systemLanguage(['cs-CZ', 'en'])).toBe('cs');
  expect(systemLanguage(['sk-SK', 'en'])).toBe('cs');
  expect(systemLanguage(['fr-FR', 'de-AT', 'en'])).toBe('de');
  expect(systemLanguage(['fr'])).toBe('en');
  expect(systemLanguage([])).toBe('en');
});

test('the README says with the same words as the program that it is in development', () => {
  for (const texts of [en, cs]) expect(readme).toContain(`> **${texts.inDevelopment}.** ${texts.inDevelopmentText}\n`);
});
