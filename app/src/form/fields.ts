// What the form asks for. The keys are those of the calculation file; a test compares this list with its schema.
import type { PartName } from '../api';
import type { TextKey } from '../i18n';

/** The units of every quantity, the usual one first. */
export const QUANTITIES = {
  length: ['mm', 'cm', 'm'],
  distance: ['m', 'cm', 'mm'],
  area: ['cm2', 'mm2', 'm2'],
  section_modulus: ['cm3', 'mm3', 'm3'],
  second_moment: ['cm4', 'mm4', 'm4'],
  force: ['kN', 'N', 'MN'],
  soil_modulus: ['MPa', 'N/mm2', 'kPa', 'Pa', 'GPa'],
  steel_modulus: ['GPa', 'MPa', 'N/mm2', 'kPa', 'Pa'],
  line_force: ['kN/m', 'N/mm', 'N/m'],
  stiffness: ['kN/mm', 'MN/m', 'N/m'],
  track_modulus: ['N/mm2', 'MN/m2', 'N/m2'],
  bedding_modulus: ['N/mm3', 'MN/m3', 'N/m3'],
  speed: ['km/h', 'm/s'],
  temperature: ['degC'],
  thermal_expansion: ['1/K'],
  angle: ['deg', 'rad'],
} as const satisfies Record<string, readonly string[]>;

export type Quantity = keyof typeof QUANTITIES;

interface Common {
  /** The member of the file. */
  key: string;
  label: TextKey;
  hint?: TextKey;
  optional?: boolean;
}

export type Field =
  | (Common & { kind: 'measure'; quantity: Quantity })
  | (Common & { kind: 'number' })
  | (Common & { kind: 'text'; longest: number })
  | (Common & { kind: 'choice'; options: Option[] })
  /** One of several words. */
  | (Common & { kind: 'word'; none: TextKey; words: { value: string; label: TextKey }[] })
  | (Common & { kind: 'list'; list: 'layers' | 'wheels'; row: TextKey; add: TextKey; fields: Field[] })
  /** An object of the file whose fields stand among the others. */
  | { kind: 'group'; key: string; fields: Field[] };

/** One of several laws or methods. The user chooses; the form never does. */
export interface Option {
  type: string;
  label: TextKey;
  fields: Field[];
}

export interface Section {
  title: TextKey;
  /** The list of layers comes first, and the other fields are about what lies under them. */
  ground?: boolean;
  fields: Field[];
}

const measure = (key: string, label: TextKey, quantity: Quantity, more: Partial<Common> = {}): Field => ({
  kind: 'measure',
  key,
  label,
  quantity,
  ...more,
});
const number = (key: string, label: TextKey, more: Partial<Common> = {}): Field => ({ kind: 'number', key, label, ...more });
const choice = (key: string, label: TextKey, options: Option[]): Field => ({ kind: 'choice', key, label, options });

const certainty = { hint: 'certainty.hint' } as const;

/** The kinds from top to bottom, as they lie in the track. */
export const LAYER_KINDS: { value: string; label: TextKey }[] = [
  { value: 'ballast', label: 'layerKind.ballast' },
  { value: 'sub_ballast', label: 'layerKind.sub_ballast' },
  { value: 'base', label: 'layerKind.base' },
];
export const UNDER_LAYERS: { value: string; label: TextKey }[] = [
  { value: 'active_zone', label: 'under_layers.active_zone' },
  { value: 'natural_ground', label: 'under_layers.natural_ground' },
  { value: 'embankment', label: 'under_layers.embankment' },
  { value: 'structure', label: 'under_layers.structure' },
];

export const FORM: Record<PartName, Section[]> = {
  substructure: [
    {
      title: 'group.layers',
      ground: true,
      fields: [
        {
          kind: 'list',
          list: 'layers',
          key: 'layers_from_bottom',
          label: 'layers',
          row: 'layer',
          add: 'addLayer',
          fields: [
            { kind: 'word', key: 'kind', label: 'layerKind', optional: true, none: 'layerKind.none', words: LAYER_KINDS },
            { kind: 'text', key: 'name', label: 'layerName', optional: true, longest: 200 },
            measure('thickness', 'layerThickness', 'length'),
            measure('modulus', 'layerModulus', 'soil_modulus'),
          ],
        },
        { kind: 'word', key: 'under_layers', label: 'under_layers', optional: true, none: 'under_layers.none', words: UNDER_LAYERS },
        measure('subgrade_modulus', 'subgrade_modulus', 'soil_modulus'),
      ],
    },
    {
      title: 'group.method',
      fields: [
        choice('method', 'method', [
          {
            type: 'odemark',
            label: 'method.odemark',
            fields: [number('correction_factor', 'correction_factor'), number('poisson_ratio', 'poisson_ratio')],
          },
          { type: 'ivanov', label: 'method.ivanov', fields: [] },
          { type: 'layered_elastic', label: 'method.layered_elastic', fields: [number('poisson_ratio', 'poisson_ratio')] },
        ]),
        measure('plate_diameter', 'plate_diameter', 'length'),
      ],
    },
  ],
  track: [
    {
      title: 'group.wheels',
      fields: [
        {
          kind: 'list',
          list: 'wheels',
          key: 'wheels',
          label: 'wheels',
          row: 'wheel',
          add: 'addWheel',
          fields: [
            measure('position', 'position', 'distance'),
            measure('load', 'load', 'force', { hint: 'load.hint' }),
          ],
        },
      ],
    },
    {
      title: 'group.rail',
      fields: [
        {
          kind: 'group',
          key: 'rail',
          fields: [
            measure('elasticity', 'elasticity', 'steel_modulus'),
            measure('second_moment', 'second_moment', 'second_moment'),
            measure('section_modulus_foot', 'section_modulus_foot', 'section_modulus'),
            measure('section_modulus_head', 'section_modulus_head', 'section_modulus', { optional: true }),
          ],
        },
      ],
    },
    {
      title: 'group.support',
      fields: [
        choice('foundation', 'foundation', [
          {
            type: 'bedding_modulus',
            label: 'foundation.bedding_modulus',
            fields: [measure('modulus', 'bedding_modulus', 'bedding_modulus')],
          },
          {
            type: 'support_stiffness',
            label: 'foundation.support_stiffness',
            fields: [measure('stiffness', 'stiffness', 'stiffness')],
          },
          {
            type: 'track_modulus',
            label: 'foundation.track_modulus',
            fields: [measure('modulus', 'track_modulus', 'track_modulus')],
          },
        ]),
        measure('sleeper_spacing', 'sleeper_spacing', 'length'),
        measure('contact_width', 'contact_width', 'length', { hint: 'contact_width.hint' }),
        measure('contact_length', 'contact_length', 'length', { hint: 'contact_length.hint' }),
        measure('rail_distance', 'rail_distance', 'length', { hint: 'rail_distance.hint' }),
      ],
    },
    {
      title: 'group.ballast',
      fields: [
        measure('ballast_thickness', 'ballast_thickness', 'length', { hint: 'ballast_thickness.hint' }),
        choice('under_ballast', 'under_ballast', [
          {
            type: 'load_spread',
            label: 'under_ballast.load_spread',
            fields: [measure('angle', 'angle', 'angle', { hint: 'angle.hint' })],
          },
          { type: 'boussinesq', label: 'under_ballast.boussinesq', fields: [] },
        ]),
      ],
    },
    {
      title: 'group.dynamic',
      fields: [
        choice('dynamic', 'method', [
          {
            type: 'eisenmann',
            label: 'dynamic.eisenmann',
            fields: [
              measure('speed', 'speed', 'speed'),
              number('track_condition', 'track_condition', { hint: 'track_condition.hint' }),
              number('certainty_rail', 'certainty_rail', certainty),
              number('certainty_ballast', 'certainty_ballast', certainty),
              number('certainty_formation', 'certainty_formation', certainty),
            ],
          },
          {
            type: 'given',
            label: 'dynamic.given',
            fields: [
              number('rail', 'factor_rail'),
              number('ballast', 'factor_ballast'),
              number('formation', 'factor_formation'),
            ],
          },
        ]),
      ],
    },
  ],
  welded_rail: [
    {
      title: 'group.rail',
      fields: [
        {
          kind: 'group',
          key: 'rail',
          fields: [
            measure('elasticity', 'elasticity', 'steel_modulus'),
            measure('area', 'area', 'area'),
            measure('expansion', 'expansion', 'thermal_expansion'),
          ],
        },
        measure('rail_length', 'rail_length', 'distance'),
      ],
    },
    {
      title: 'group.temperatures',
      fields: [
        measure('lowest_temperature', 'lowest_temperature', 'temperature'),
        measure('highest_temperature', 'highest_temperature', 'temperature'),
        choice('neutral', 'neutral', [
          {
            type: 'given',
            label: 'neutral.given',
            fields: [measure('temperature', 'neutral_temperature', 'temperature')],
          },
          {
            type: 'tensioning',
            label: 'neutral.tensioning',
            fields: [
              measure('rail_temperature', 'rail_temperature', 'temperature'),
              measure('freed_length', 'freed_length', 'distance'),
              measure('extension', 'extension', 'length'),
            ],
          },
        ]),
      ],
    },
    {
      title: 'group.resistance',
      fields: [
        choice('resistance', 'resistance', [
          {
            type: 'constant',
            label: 'resistance.constant',
            fields: [measure('resistance', 'resistance_value', 'line_force')],
          },
          {
            type: 'elastic_plastic',
            label: 'resistance.elastic_plastic',
            fields: [
              measure('resistance', 'resistance_value', 'line_force'),
              measure('elastic_displacement', 'elastic_displacement', 'length'),
            ],
          },
        ]),
      ],
    },
  ],
};

export const PARTS = Object.keys(FORM) as PartName[];

/** A unit as people write it. */
export function unitText(unit: string): string {
  if (unit === '1') return '';
  if (unit === 'degC') return '°C';
  if (unit === 'deg') return '°';
  const raised: Record<string, string> = { '2': '²', '3': '³', '4': '⁴' };
  return unit.replace('.', '·').replace(/(?<=m)[234]/g, (digit) => raised[digit] ?? digit);
}

/** The calculations by the two parts of the track that they belong to. */
export const GROUPS: { title: TextKey; parts: PartName[] }[] = [
  { title: 'superstructure', parts: ['track', 'welded_rail'] },
  { title: 'substructures', parts: ['substructure'] },
];

/** What belongs to a calculation, in the two groups and in the order of the tree. A group of which there is nothing is left out. */
export function grouped<T>(all: T[], partOf: (one: T) => PartName): { title: TextKey; part: PartName; own: T[] }[] {
  const groups = GROUPS.flatMap(({ title, parts }) => parts.map((part) => ({ title, part, own: all.filter((one) => partOf(one) === part) })));
  return groups.filter(({ own }) => own.length > 0);
}

/** A result has the name of its calculation in front. */
export const partOfResult = (key: string): PartName => key.split('.')[0] as PartName;
