// Rows of layers and wheels, and the change from one method to another.
import type { Json, JsonObject } from '../api';
import type { Option } from './fields';

/** A key for a new layer that no other layer has. The result of a layer carries its key, so it never changes later. */
export function newLayerKey(layers: JsonObject[]): string {
  const taken = new Set(layers.map((layer) => layer['key']));
  let number = layers.length + 1;
  while (taken.has(`layer_${number}`)) number += 1;
  return `layer_${number}`;
}

export function newRow(list: 'layers' | 'wheels', rows: JsonObject[]): JsonObject {
  return list === 'layers' ? { key: newLayerKey(rows) } : {};
}

/** The object of a newly chosen method. What both methods ask for in the same way is kept. */
export function changeOption(from: Option | undefined, to: Option, value: JsonObject): JsonObject {
  const kept: [string, Json][] = [];
  for (const field of to.fields) {
    const same = from?.fields.find((other) => JSON.stringify(other) === JSON.stringify(field));
    const old = value[field.key];
    if (same && old !== undefined) kept.push([field.key, old]);
  }
  return { type: to.type, ...Object.fromEntries(kept) };
}
