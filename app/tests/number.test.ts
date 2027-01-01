import { expect, test } from 'vitest';
import { chainage, isSum, parseNumber, typeset, writeNumber } from '../src/form/number';

test.each([
  ['210', 210],
  ['0,15', 0.15],
  ['0.15', 0.15],
  [',5', 0.5],
  ['5,', 5],
  ['-30', -30],
  ['\u221230', -30],
  ['+3', 3],
  [' 12 500 ', 12500],
  ['12\u00a0500,25', 12500.25],
  ['1.15e-5', 1.15e-5],
  ['1,15E-5', 1.15e-5],
])('%j is a number', (text, value) => {
  for (const mark of ['.', ',']) expect(parseNumber(text, mark)).toEqual({ value });
});

test.each(['x', '1e', '1e-', '1,2,3', '1.2.3', '--1', '0x10', 'Infinity', 'NaN', '1e999', '12 mm', '½'])('%j is not a number', (text) => {
  expect(parseNumber(text, '.')).toEqual({ problem: 'not_a_number' });
});

test.each([
  ['300+64', 364],
  ['900/2', 450],
  ['2,5 + 1.8', 4.3],
  ['0.1+0.2', 0.3],
  ['10-2*3', 4],
  ['10-4/2-1', 7],
  ['-5+2', -3],
  ['5--2', 7],
  ['3*-2', -6],
  ['1e3-1', 999],
  ['12 500 + 3', 12503],
  ['3\u00d72\u00b72\u00f74', 3],
  ['7\u22122', 5],
  ['1/3', 0.333333333333],
])('the sum %j gives its result', (text, value) => {
  for (const mark of ['.', ',']) expect(parseNumber(text, mark)).toEqual({ value });
  expect(isSum(text)).toBe(true);
});

test.each(['300+', '300+64+', '+', '3**2', '2+x', '(1+2)*3', '1/0', '0/0', '1e308*10', '2+3 mm', '1:2'])('%j is no sum that can be worked out', (text) => {
  expect(parseNumber(text, '.')).toEqual({ problem: 'not_a_number' });
});

test('a plain number is no sum and keeps its digits', () => {
  for (const text of ['-30', '\u221230', '1.15e-5', '1E+3', '0,1234567890123456']) expect(isSum(text)).toBe(false);
});

test('a number in a sum that could be read in two ways is refused and named', () => {
  expect(parseNumber('5+1,234', '.')).toEqual({ problem: 'two_ways', part: '1,234' });
  expect(parseNumber('5+1,234', ',')).toEqual({ value: 6.234 });
});

test('a comma and a point together are read differently by different people', () => {
  expect(parseNumber('1.234,5', '.')).toEqual({ problem: 'both' });
  expect(parseNumber('1,234.5', '.')).toEqual({ problem: 'both' });
});

test('a mark that could stand for thousands is refused', () => {
  for (const text of ['1,234', '-12,500', '210,000']) {
    expect(parseNumber(text, '.')).toEqual({ problem: 'two_ways' });
    expect(parseNumber(text, ',')).toHaveProperty('value');
  }
  expect(parseNumber('1.234', ',')).toEqual({ problem: 'two_ways' });
  // Nobody writes thousands like these.
  expect(parseNumber('0,288', '.')).toEqual({ value: 0.288 });
  expect(parseNumber('1234,567', '.')).toEqual({ value: 1234.567 });
  expect(parseNumber('1,2345', '.')).toEqual({ value: 1.2345 });
});

test('nothing is no number and no mistake', () => {
  expect(parseNumber('  ', '.')).toEqual({ problem: 'empty' });
});

test.each([0.1, 1.234, 210.125, 1.15e-5, 1e-7, 210, -30.25, 1 / 3, 1e21])('%d comes back from its field unchanged', (value) => {
  for (const mark of ['.', ',']) expect(parseNumber(writeNumber(value, mark), mark)).toEqual({ value });
});

test.each([
  ['-2.46 m', '\u22122.46 m', '.'],
  ['-2,46 m', '\u22122,46 m', ','],
  ['1235 kN', '1,235 kN', '.'],
  ['1235 kN', '1\u202f235 kN', ','],
  ['-1234567,1234 N', '\u22121\u202f234\u202f567,1234 N', ','],
  // Digits after the decimal mark, short numbers, powers and a missing value stay as they are.
  ['0.08894 mm', '0.08894 mm', '.'],
  ['0,0000001 %', '0,0000001 %', ','],
  ['999 cm\u2074', '999 cm\u2074', ','],
  ['1.234\u00b710^(\u22125)', '1.234\u00b710^(\u22125)', '.'],
  ['\u2013', '\u2013', ','],
])('%j is set as %j', (text, set, mark) => {
  expect(typeset(text, mark)).toBe(set);
});

test('a stretch of the line stands in kilometres with three decimals', () => {
  expect(chainage(1200, 1450, ',')).toBe('km 1,200\u20131,450');
  expect(chainage(1200.4, 12_345_678, '.')).toBe('km 1.200\u201312,345.678');
  expect(chainage(-50, 0, ',')).toBe('km \u22120,050\u20130,000');
});
