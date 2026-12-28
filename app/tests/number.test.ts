import { expect, test } from 'vitest';
import { parseNumber, writeNumber } from '../src/form/number';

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

test.each(['x', '1e', '1,2,3', '1.2.3', '--1', '1-2', '0x10', 'Infinity', 'NaN', '1e999', '12 mm', '½'])('%j is not a number', (text) => {
  expect(parseNumber(text, '.')).toEqual({ problem: 'not_a_number' });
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
