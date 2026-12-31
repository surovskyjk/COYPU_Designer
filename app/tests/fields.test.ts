// The form asks for exactly what the calculation file can hold, and calls optional what the input format does.
import { expect, test } from 'vitest';
import calculation from '../../schemas/coypu-designer-calculation-1.schema.json';
import input from '../../schemas/coypu-designer-input-1.schema.json';
import { FORM, grouped, GROUPS, partOfResult, PARTS, QUANTITIES, unitText, type Field } from '../src/form/fields';
import { MOST_WHEELS } from '../src/form/wheels';

interface Schema {
  $ref?: string;
  type?: string;
  const?: string;
  enum?: string[];
  properties?: Record<string, Schema>;
  required?: string[];
  items?: Schema;
  oneOf?: Schema[];
  maxLength?: number;
  maxItems?: number;
}

type Definitions = Record<string, Schema>;
const file = calculation.$defs as unknown as Definitions;
const strict = input.$defs as unknown as Definitions;

function resolve(schema: Schema, definitions: Definitions): Schema {
  return schema.$ref ? resolve(definitions[schema.$ref.split('/').pop() ?? ''] as Schema, definitions) : schema;
}

/** Compares fields with an object of the file; `strictly` is the same object in the input format. */
function compare(fields: Field[], object: Schema, strictly: Schema, place: string): void {
  const properties = object.properties ?? {};
  // The type of a method is what the choice itself writes; the key of a layer is made by the form.
  const asked = Object.keys(properties).filter((key) => key !== 'type' && key !== 'key');
  expect(fields.map(({ key }) => key).sort(), place).toEqual(asked.sort());
  for (const field of fields) {
    const here = `${place}.${field.key}`;
    const schema = resolve(properties[field.key] as Schema, file);
    const wanted = resolve(strictly.properties?.[field.key] as Schema, strict);
    const optional = 'optional' in field && field.optional === true;
    expect(optional, `${here} is optional`).toBe(!strictly.required?.includes(field.key));
    switch (field.kind) {
      case 'group':
        compare(field.fields, schema, wanted, here);
        break;
      case 'measure':
        expect([...QUANTITIES[field.quantity]].sort(), here).toEqual([...(schema.properties?.['unit']?.enum ?? [])].sort());
        break;
      case 'number':
        expect(schema.type, here).toBe('number');
        break;
      case 'text':
        expect([schema.type, schema.maxLength], here).toEqual(['string', field.longest]);
        break;
      case 'word':
        expect(field.words.map(({ value }) => value).sort(), here).toEqual([...(schema.enum ?? [])].sort());
        break;
      case 'choice': {
        const types = (schema.oneOf ?? []).map((option) => option.properties?.['type']?.const);
        expect(field.options.map(({ type }) => type).sort(), here).toEqual(types.sort());
        for (const option of field.options) {
          const same = (one: Schema) => one.properties?.['type']?.const === option.type;
          compare(option.fields, schema.oneOf?.find(same) as Schema, wanted.oneOf?.find(same) as Schema, `${here}(${option.type})`);
        }
        break;
      }
      case 'list':
        compare(field.fields, resolve(schema.items as Schema, file), resolve(wanted.items as Schema, strict), `${here}[]`);
        break;
    }
  }
}

test.each(PARTS)('the form of %s asks for what the file holds', (part) => {
  const fields = FORM[part].flatMap((section) => section.fields);
  compare(fields, file[part] as Schema, strict[part] as Schema, part);
});

test('the tree shows every calculation once, under superstructure or substructure', () => {
  expect(GROUPS.map(({ title }) => title)).toEqual(['superstructure', 'substructures']);
  expect(GROUPS.flatMap(({ parts }) => parts).sort()).toEqual([...PARTS].sort());
});

test('the window for several wheels stops where the format does', () => {
  expect(MOST_WHEELS).toBe((file['track'] as Schema).properties?.['wheels']?.maxItems);
});

test('every calculation of an item has a form', () => {
  const item = Object.keys((file['item'] as Schema).properties ?? {});
  expect([...PARTS, 'name', 'element', 'limits'].sort()).toEqual(item.sort());
});

test('results stand in the two groups, the superstructure first', () => {
  const keys = ['substructure.equivalent_modulus.base', 'welded_rail.break_gap', 'track.deflection', 'track.uplift'];
  const lines = grouped(keys, partOfResult).map(({ title, own }) => [title, ...own]);
  expect(lines).toEqual([
    ['superstructure', 'track.deflection', 'track.uplift'],
    ['superstructure', 'welded_rail.break_gap'],
    ['substructures', 'substructure.equivalent_modulus.base'],
  ]);
});

test('units read as people write them', () => {
  const written = ['1', 'degC', 'deg', 'kN.m', 'N/mm2', 'MN/m3', 'cm4', '1/K', 'km/h'].map(unitText);
  expect(written).toEqual(['', '°C', '°', 'kN·m', 'N/mm²', 'MN/m³', 'cm⁴', '1/K', 'km/h']);
});
