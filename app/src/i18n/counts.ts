// Sentences with a number of limits. Their words change with the number, in each language in another way.
import type { Language } from '../api';

/** The Czech "z" is "ze" where the numeral after it begins with a group of consonants: "ze 3", but "z 5". */
function of(count: number): string {
  const digits = String(count);
  const teens = count > 10 && count < 20;
  const spoken = count < 200 ? (teens || count < 10 ? count % 10 : Number(digits[0])) : Number(digits[0]);
  return [2, 3, 4, 6, 7].includes(spoken) || (count >= 100 && count < 200) ? 'ze' : 'z';
}

const cs = (count: number, all: number, words: [string, string, string]): string => {
  const word = count === 1 ? words[0] : count > 1 && count < 5 ? words[1] : words[2];
  return `${count} ${of(all)} ${all} ${all === 1 ? 'meze' : 'mezí'} ${word}`;
};

interface Counts {
  notKept: (count: number, all: number) => string;
  kept: (count: number, all: number) => string;
}

export const COUNTS: Record<Language, Counts> = {
  en: {
    notKept: (count, all) => `${count} of ${all} ${all === 1 ? 'limit' : 'limits'} ${count === 1 ? 'is' : 'are'} not kept`,
    kept: (count, all) => `${count} of ${all} ${all === 1 ? 'limit' : 'limits'} kept`,
  },
  cs: {
    notKept: (count, all) => cs(count, all, ['není dodržena', 'nejsou dodrženy', 'není dodrženo']),
    kept: (count, all) => cs(count, all, ['dodržena', 'dodrženy', 'dodrženo']),
  },
  de: {
    notKept: (count, all) => `${count} von ${all} ${all === 1 ? 'Grenzwert' : 'Grenzwerten'} ${count === 1 ? 'ist' : 'sind'} nicht eingehalten`,
    kept: (count, all) => `${count} von ${all} ${all === 1 ? 'Grenzwert' : 'Grenzwerten'} eingehalten`,
  },
};
