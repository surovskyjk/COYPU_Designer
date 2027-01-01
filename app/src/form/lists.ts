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

const unitOf = (value: Json | undefined): Json | undefined =>
  typeof value === 'object' && !Array.isArray(value) ? value['unit'] : undefined;

/**
 * The unit that a column of a table has in all its rows, and `usual` where no row has one yet. None where the file has
 * several: one unit for all of them would then change what the numbers mean.
 */
export function commonUnit(rows: JsonObject[], key: string, usual: string): { unit: string } | undefined {
  const units = new Set(rows.map((row) => unitOf(row[key])).filter((unit) => typeof unit === 'string'));
  if (units.size > 1) return undefined;
  const [unit = usual] = units;
  return { unit };
}

/** The rows with another unit in one column. The digits stay as they were typed. */
export function withUnits(rows: JsonObject[], key: string, unit: string): JsonObject[] {
  for (const row of rows) row[key] = { ...(row[key] as JsonObject | undefined), unit };
  return rows;
}

/** Wheels of one load at even distances. The places are rounded where only the way of calculating adds digits. */
export function wheelsInRow(count: number, first: number, distance: number, load: number, place: string, force: string): JsonObject[] {
  return Array.from({ length: count }, (_, i) => ({
    position: { value: Number((first + i * distance).toPrecision(12)), unit: place },
    load: { value: load, unit: force },
  }));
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
