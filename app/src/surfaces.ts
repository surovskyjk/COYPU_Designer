// The surfaces between the layers with their names and moduli, for the form and for the small section.
import type { Item, Json, JsonObject, Part } from './api';
import { unitText } from './form/fields';
import { writeNumber } from './form/number';
import { decimalMark, shown } from './i18n';

export interface ShownSurface {
  /** Empty where the surface has none. */
  name: string;
  value: string;
  /** Whether the chosen result belongs to it. */
  chosen: boolean;
}

/** A value of the user with its unit, as it was typed. */
export function given(value: Json | undefined): string {
  const { value: number, unit } = (typeof value === 'object' ? value : {}) as JsonObject;
  return typeof number === 'number' ? `${writeNumber(number, decimalMark())} ${unitText(String(unit ?? ''))}`.trim() : '';
}

export function layersOf(item: Item): JsonObject[] {
  const layers = item.substructure?.['layers_from_bottom'];
  return (Array.isArray(layers) ? layers : []) as JsonObject[];
}

/** From the surface under the lowest layer to the top of the last. */
export function surfacesOf(item: Item, part: Part | undefined, chosen: string | undefined): ShownSurface[] {
  const keys = [undefined, ...layersOf(item).map((layer) => `substructure.equivalent_modulus.${String(layer['key'])}`)];
  return keys.map((key, i) => ({
    name: part?.surfaces?.from_bottom[i] ?? '',
    value: key ? shown(part?.shown.find((result) => result.key === key)?.value ?? '') : given(item.substructure?.['subgrade_modulus']),
    chosen: key !== undefined && key === chosen,
  }));
}
