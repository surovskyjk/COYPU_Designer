// The path of something missing leads to the fields where it is entered.
import { expect, test } from 'vitest';
import type { Row } from '../src/form/controls';
import { Places } from '../src/form/places';

function form(): { places: Places; marked: Set<string> } {
  const places = new Places(new Map());
  const marked = new Set<string>();
  const add = (path: string[], optional = false) => {
    const name = path.join('.');
    const needed = (needed: boolean) => void (needed ? marked.add(name) : marked.delete(name));
    places.add(path, { element: {}, control: {}, problem: () => {}, needed } as unknown as Row, name, optional);
  };
  add(['track', 'rail', 'elasticity']);
  add(['track', 'rail', 'second_moment']);
  add(['track', 'rail', 'section_modulus_head'], true);
  add(['track', 'rail_distance']);
  return { places, marked };
}

test('a group that is empty as a whole means its fields, but not the optional ones', () => {
  const { places, marked } = form();
  expect(places.needed(['track.rail'])).toEqual(['track.rail.elasticity', 'track.rail.second_moment']);
  places.mark([], ['track.rail']);
  expect([...marked]).toEqual(['track.rail.elasticity', 'track.rail.second_moment']);
});

test('a path within a field means the field', () => {
  const { places, marked } = form();
  expect(places.needed(['track.rail_distance'])).toEqual(['track.rail_distance']);
  places.mark([], ['track.rail.elasticity.value']);
  expect([...marked]).toEqual(['track.rail.elasticity']);
});
