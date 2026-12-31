// The language of the page.
import type { Language } from '../api';
import { chainage, typeset } from '../form/number';
import { cs } from './cs';
import { COUNTS } from './counts';
import { de } from './de';
import { en, type TextKey, type Texts } from './en';

export type { TextKey } from './en';

export const LANGUAGES: Record<Language, { name: string; texts: Texts }> = {
  cs: { name: 'Čeština', texts: cs },
  en: { name: 'English', texts: en },
  de: { name: 'Deutsch', texts: de },
};

let current: Language = 'en';

export function language(): Language {
  return current;
}

export function setLanguage(language: Language): void {
  current = language;
  document.documentElement.lang = language;
}

/** The first language of the system that the program speaks. */
export function systemLanguage(languages: readonly string[]): Language {
  for (const name of languages) {
    const known = name.slice(0, 2).toLowerCase();
    if (known in LANGUAGES) return known as Language;
    // Whoever reads Slovak reads Czech.
    if (known === 'sk') return 'cs';
  }
  return 'en';
}

/** A text of the page with values in the places of `{}`. */
export function t(key: TextKey, ...values: (string | number)[]): string {
  const parts = LANGUAGES[current].texts[key].split('{}');
  return parts.reduce((text, part, i) => `${text}${values[i - 1] ?? ''}${part}`);
}

/** How many of the limits are kept, or, where one is not, how many are not. */
export function countKept(kept: number, all: number): string {
  return kept === all ? COUNTS[current].kept(all, all) : COUNTS[current].notKept(all - kept, all);
}

/** The mark before the decimals. */
export function decimalMark(): string {
  return current === 'en' ? '.' : ',';
}

/** A number with or without its unit, as people of the language read it. */
export function shown(number: string): string {
  return typeset(number, decimalMark());
}

/** A day and time as people of the language write it. */
export function moment(when: Date): string {
  return new Intl.DateTimeFormat(current === 'en' ? 'en-GB' : current, { dateStyle: 'medium', timeStyle: 'short' }).format(when);
}

/** A stretch of the line, from two stations in metres. */
export function stretch(start: number, end: number): string {
  return chainage(start, end, decimalMark());
}
