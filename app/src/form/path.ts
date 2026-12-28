// Places in an item, written as the Rust side writes them: `track.wheels[0].load`.
import type { Json, JsonObject } from '../api';

export type Path = readonly (string | number)[];

export function pathText(path: Path): string {
  return path.reduce<string>((text, key) => {
    if (typeof key === 'number') return `${text}[${key}]`;
    return text === '' ? key : `${text}.${key}`;
  }, '');
}

export function getAt(root: Json | undefined, path: Path): Json | undefined {
  let value = root;
  for (const key of path) {
    if (typeof value !== 'object' || value === null) return undefined;
    value = (value as Record<string | number, Json | undefined>)[key];
  }
  return value;
}

/** Writes a value and makes the objects on the way to it. `undefined` takes the value away. */
export function setAt(root: JsonObject, path: Path, value: Json | undefined): void {
  let holder: Record<string | number, Json | undefined> = root as Record<string, Json | undefined>;
  path.forEach((key, i) => {
    if (i === path.length - 1) {
      if (value === undefined) delete holder[key];
      else holder[key] = value;
      return;
    }
    const next = holder[key];
    if (typeof next === 'object') {
      holder = next as typeof holder;
    } else {
      const made: Json = typeof path[i + 1] === 'number' ? [] : {};
      holder[key] = made;
      holder = made as typeof holder;
    }
  });
}

/** The longest of the known places that holds the wanted one. */
export function nearest(known: Iterable<string>, wanted: string): string | undefined {
  let best: string | undefined;
  for (const place of known) {
    const holds = wanted === place || (wanted.startsWith(place) && '.['.includes(wanted.charAt(place.length)));
    if (holds && (best === undefined || place.length > best.length)) best = place;
  }
  return best;
}
