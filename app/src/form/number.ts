// Numbers as people type them.

/** `both` where a comma and a point stand together: `1,234.5` and `1.234,5` are read differently by different people. */
export type Parsed = { value: number } | { problem: 'empty' | 'not_a_number' | 'both' };

const SPACES = /[\s\u00a0\u202f]/g;
const NUMBER = /^[+-]?(\d+([.,]\d*)?|[.,]\d+)([eE][+-]?\d+)?$/;

export function parseNumber(text: string): Parsed {
  const plain = text.replace(SPACES, '').replace(/^\u2212/, '-');
  if (plain === '') return { problem: 'empty' };
  if (plain.includes(',') && plain.includes('.')) return { problem: 'both' };
  if (!NUMBER.test(plain)) return { problem: 'not_a_number' };
  const value = Number(plain.replace(',', '.'));
  return Number.isFinite(value) ? { value } : { problem: 'not_a_number' };
}

/** A number of the file in a field, with all its digits. */
export function writeNumber(value: number, decimalMark: string): string {
  return String(value).replace('.', decimalMark);
}
