// Numbers as people type them.

/**
 * `both` where a comma and a point stand together: `1,234.5` and `1.234,5` are read differently by different people.
 * `two_ways` where the mark that is not the decimal mark of the language stands before three digits: in English `1,234`
 * can be a thousand times `1.234`.
 */
export type Parsed = { value: number } | { problem: 'empty' | 'not_a_number' | 'both' | 'two_ways' };

const SPACES = /[\s\u00a0\u202f]/g;
const PERHAPS_THOUSANDS = /^[+-]?[1-9]\d{0,2}([.,])\d{3}$/;
const NUMBER = /^[+-]?(\d+([.,]\d*)?|[.,]\d+)([eE][+-]?\d+)?$/;

export function parseNumber(text: string, decimalMark: string): Parsed {
  const plain = text.replace(SPACES, '').replace(/^\u2212/, '-');
  if (plain === '') return { problem: 'empty' };
  if (plain.includes(',') && plain.includes('.')) return { problem: 'both' };
  const mark = PERHAPS_THOUSANDS.exec(plain)?.[1];
  if (mark !== undefined && mark !== decimalMark) return { problem: 'two_ways' };
  if (!NUMBER.test(plain)) return { problem: 'not_a_number' };
  const value = Number(plain.replace(',', '.'));
  return Number.isFinite(value) ? { value } : { problem: 'not_a_number' };
}

/** A number of the file in a field, with all its digits. */
export function writeNumber(value: number, decimalMark: string): string {
  return String(value).replace('.', decimalMark);
}

/**
 * A number of the Rust side as the design manual sets it: with a minus sign, and with a comma in English or a narrow
 * space in Czech and German between the thousands. It changes no digit; `text` may go on with a unit.
 */
export function typeset(text: string, decimalMark: string): string {
  const between = decimalMark === '.' ? ',' : '\u202f';
  return text.replace(/^-/, '\u2212').replace(/\d+/, (whole) => whole.replace(/\B(?=(\d{3})+$)/g, between));
}

/** Two stations in metres as places on the line, `km 1.200–1.450`. */
export function chainage(start: number, end: number, decimalMark: string): string {
  const kilometres = (metres: number) => typeset((Math.round(metres) / 1000).toFixed(3).replace('.', decimalMark), decimalMark);
  return `km ${kilometres(start)}\u2013${kilometres(end)}`;
}
