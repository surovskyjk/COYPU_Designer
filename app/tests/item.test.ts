import { expect, test } from 'vitest';
import type { JsonObject } from '../src/api';
import { FORM, type Field, type Option } from '../src/form/fields';
import { changeOption, commonUnit, newLayerKey, newRow, wheelsInRow, withUnits } from '../src/form/lists';
import { getAt, nearest, pathText, setAt } from '../src/form/path';

test('a place is written as the Rust side writes it', () => {
  expect(pathText(['track', 'wheels', 0, 'load'])).toBe('track.wheels[0].load');
  expect(pathText(['limits', 2, 'result'])).toBe('limits[2].result');
});

test('writing a value makes the objects on the way to it', () => {
  const item: JsonObject = {};
  setAt(item, ['track', 'rail', 'elasticity'], { value: 210, unit: 'GPa' });
  setAt(item, ['track', 'wheels', 0, 'load'], { value: 100, unit: 'kN' });
  expect(item).toEqual({ track: { rail: { elasticity: { value: 210, unit: 'GPa' } }, wheels: [{ load: { value: 100, unit: 'kN' } }] } });
  expect(getAt(item, ['track', 'rail', 'elasticity', 'value'])).toBe(210);
  setAt(item, ['track', 'rail', 'elasticity'], undefined);
  expect(getAt(item, ['track', 'rail'])).toEqual({});
  expect(getAt(item, ['welded_rail', 'rail', 'area'])).toBeUndefined();
});

test('a message belongs to the field that holds its place', () => {
  const known = ['track.wheels', 'track.wheels[1].load', 'track.rail_distance', 'track.rail.elasticity'];
  expect(nearest(known, 'track.wheels[1].load.value')).toBe('track.wheels[1].load');
  expect(nearest(known, 'track.wheels[11].load')).toBe('track.wheels');
  expect(nearest(known, 'track.rail')).toBeUndefined();
  expect(nearest(known, 'track.rail_distance')).toBe('track.rail_distance');
});

test('a new layer has a key of its own, also after another one was removed', () => {
  expect(newLayerKey([])).toBe('layer_1');
  expect(newLayerKey([{ key: 'layer_1' }, { key: 'layer_3' }])).toBe('layer_4');
  expect(newLayerKey([{ key: 'layer_2' }])).toBe('layer_3');
  expect(newRow('wheels', [{}])).toEqual({});
});

test('a column of a table has one unit only where that changes no value', () => {
  const load = (value: number, unit: string) => ({ load: { value, unit } });
  expect(commonUnit([], 'load', 'kN')).toEqual({ unit: 'kN' });
  expect(commonUnit([{}, load(100, 'MN')], 'load', 'kN')).toEqual({ unit: 'MN' });
  expect(commonUnit([load(100, 'kN'), load(0.1, 'MN')], 'load', 'kN')).toBeUndefined();
  expect(withUnits([load(100, 'kN'), {}], 'load', 'MN')).toEqual([load(100, 'MN'), { load: { unit: 'MN' } }]);
});

test('several wheels stand at even distances, without digits that only the computer added', () => {
  const places = wheelsInRow(4, 0.1, 0.2, 100, 'm', 'kN').map(({ position }) => (position as JsonObject)['value']);
  expect(places).toEqual([0.1, 0.3, 0.5, 0.7]);
  expect(wheelsInRow(1, -2.5, 0, 112.5, 'cm', 'kN')).toEqual([{ position: { value: -2.5, unit: 'cm' }, load: { value: 112.5, unit: 'kN' } }]);
});

function options(part: 'substructure' | 'track' | 'welded_rail', key: string): Option[] {
  const field = FORM[part].flatMap((section) => section.fields).find((field) => field.key === key) as Field & { kind: 'choice' };
  return field.options;
}

const named = (list: Option[], type: string) => list.find((option) => option.type === type) as Option;

test('another method keeps only what both ask for in the same way', () => {
  const methods = options('substructure', 'method');
  const old = { type: 'odemark', correction_factor: 0.9, poisson_ratio: 0.35 };
  expect(changeOption(named(methods, 'odemark'), named(methods, 'layered_elastic'), old)).toEqual({ type: 'layered_elastic', poisson_ratio: 0.35 });
  expect(changeOption(named(methods, 'odemark'), named(methods, 'ivanov'), old)).toEqual({ type: 'ivanov' });
  expect(changeOption(undefined, named(methods, 'odemark'), {})).toEqual({ type: 'odemark' });

  // Both are called "modulus", but they are different quantities.
  const foundations = options('track', 'foundation');
  const bedding = { type: 'bedding_modulus', modulus: { value: 0.15, unit: 'N/mm3' } };
  expect(changeOption(named(foundations, 'bedding_modulus'), named(foundations, 'track_modulus'), bedding)).toEqual({ type: 'track_modulus' });

  const laws = options('welded_rail', 'resistance');
  const constant = { type: 'constant', resistance: { value: 10, unit: 'kN/m' } };
  expect(changeOption(named(laws, 'constant'), named(laws, 'elastic_plastic'), constant)).toEqual({ ...constant, type: 'elastic_plastic' });
});
