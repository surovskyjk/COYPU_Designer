// The small section of the chosen item along the rail: the wheels, the rail on its sleepers, the layers and what lies
// under them. It is a sketch of the input. It shows places and forces as they were typed, and no height to scale.
import type { Item, Json, JsonObject, Outcome } from '../api';
import { h, svg } from '../dom';
import { LAYER_KINDS, UNDER_LAYERS } from '../form/fields';
import { writeNumber } from '../form/number';
import { decimalMark, t } from '../i18n';
import { given, layersOf, surfacesOf } from '../surfaces';

/** Metres in one of the units of length of the file. The drawing alone uses them, to put the wheels beside each other. */
const METRES: Record<string, number> = { m: 1, cm: 0.01, mm: 0.001 };

function metres(value: Json | undefined): number | undefined {
  const { value: number, unit } = (typeof value === 'object' ? value : {}) as JsonObject;
  const factor = METRES[String(unit)];
  return typeof number === 'number' && factor !== undefined ? number * factor : undefined;
}

interface Band {
  name: string;
  note: string;
  fill: string;
}

const RAIL = 44;
const GUTTER = 216;

/** The layers from top to bottom. The ballast is drawn once, also where the calculation of the layers includes it. */
function bandsOf(item: Item): { ballast: Band; layers: Band[]; ground: Band | undefined } {
  const ballast = { name: t('layerKind.ballast'), note: given(item.track?.['ballast_thickness']), fill: 'stone' };
  const layers = layersOf(item)
    .map((layer, i): Band => {
      const kind = LAYER_KINDS.find(({ value }) => value === layer['kind']);
      const name = typeof layer['name'] === 'string' ? layer['name'] : kind ? t(kind.label) : t('layer', i + 1);
      return { name, note: given(layer['thickness']), fill: { ballast: 'stone', sub_ballast: 'fine', base: 'coarse' }[kind?.value ?? ''] ?? 'plain' };
    })
    .reverse();
  if (!item.substructure) return { ballast, layers, ground: undefined };
  const under = UNDER_LAYERS.find(({ value }) => value === item.substructure?.['under_layers']);
  return { ballast, layers, ground: { name: under ? t(under.label) : '', note: '', fill: under?.value === 'structure' ? 'solid' : 'soil' } };
}

/** Draws the section into a width. `chosen` is the key of the chosen result. */
export function drawSection(item: Item, outcome: Outcome | null, chosen: string | undefined, width: number): SVGElement {
  const w = Math.max(120, width - GUTTER);
  const shapes: SVGElement[] = [];
  const texts: SVGElement[] = [];
  const line = (d: string, kind: string) => shapes.push(svg('path', { d, class: kind }));
  const box = (x: number, y: number, width: number, height: number, kind: string) => svg('rect', { x, y, width, height, class: kind });
  const text = (x: number, y: number, words: string, kind = '', anchor = 'start') => {
    const element = svg('text', { x, y, class: kind, 'text-anchor': anchor });
    element.textContent = words;
    texts.push(element);
    return element;
  };

  // The stretch that is shown reaches a little beyond the outer wheels.
  const wheels = (Array.isArray(item.track?.['wheels']) ? item.track['wheels'] : []) as JsonObject[];
  const placed = wheels.flatMap((wheel) => {
    const x = metres(wheel['position']);
    return x === undefined ? [] : [{ x, wheel }];
  });
  const places = placed.map(({ x }) => x);
  const [low, high] = placed.length > 0 ? [Math.min(...places), Math.max(...places)] : [0, 6];
  const beyond = Math.max(1.5, (high - low) * 0.12);
  const scale = w / (high - low + 2 * beyond);
  const at = (x: number) => (x - low + beyond) * scale;

  const part = outcome?.parts.find(({ type }) => type === 'substructure');
  const surfaces = item.substructure ? surfacesOf(item, part, chosen).reverse() : [];
  const { ballast, layers, ground } = bandsOf(item);
  const included = layers[0]?.fill === 'stone';
  const bands = [...(included ? [] : [ballast]), ...layers, ...(ground ? [ground] : [])];
  // Many layers are drawn thinner; below the height of two lines of text a surface shows its name alone.
  const height = Math.max(20, Math.min(32, Math.round(168 / bands.length)));

  // The rail lies on its sleepers, and these in the ballast.
  const sleeper = RAIL + 8;
  const top = sleeper + 11;
  shapes.push(box(0, sleeper + 4, w, top + 26 - sleeper - 4, 'fill-stone'));
  const [spacing, wide] = [metres(item.track?.['sleeper_spacing']), metres(item.track?.['contact_width'])];
  if (spacing && wide && spacing > 0 && spacing * scale > 5) {
    for (let n = Math.ceil((low - beyond) / spacing); n * spacing < high + beyond; n += 1) {
      shapes.push(box(at(n * spacing) - (wide * scale) / 2, sleeper, wide * scale, 11, 'sleeper'));
    }
  }
  shapes.push(box(-2, RAIL, w + 4, 8, 'sleeper'));
  line(`M0 ${RAIL + 3}H${w}`, 'edge');

  let y = top;
  bands.forEach((band, i) => {
    const high = i === 0 ? 26 : height;
    if (i > 0) shapes.push(box(0, y, w, high, `fill-${band.fill}`));
    // The surfaces begin under the ballast; the top of a ballast in the calculation is the one before.
    const surface = i > 0 ? surfaces[included ? i : i - 1] : undefined;
    if (surface) {
      line(`M0 ${y}H${w + 8}`, surface.chosen ? 'surface chosen' : 'surface');
      if (surface.name) line(`M${w - 16} ${y - 8}h12l-6 7z`, surface.chosen ? 'level chosen' : 'level');
      const two = height >= 30 && surface.value !== '';
      if (surface.name) text(w + 13, y + (two ? -1 : 4), surface.name, surface.chosen ? 'chosen' : '');
      if (two) {
        const letter = svg('tspan', { class: 'letter' });
        letter.textContent = 'E';
        const value = text(w + 13, y + (surface.name ? 14 : 4), '', 'soft');
        value.append(letter, ` ${surface.value}`);
      }
    }
    if (band.name || band.note) {
      const middle = y + high / 2 + 4.5;
      const most = Math.floor((w - 24) / 6.4);
      const name = band.name.length > most ? `${band.name.slice(0, most - 1)}…` : band.name;
      // A thickness is shown whole or not at all: half a number is a wrong one.
      const note = name.length + 1 + band.note.length > most ? '' : ` ${band.note}`.trimEnd();
      texts.push(box(4, middle - 13, (name.length + note.length) * 6.35 + 8, 17, 'under'));
      const thickness = svg('tspan', { class: 'soft' });
      thickness.textContent = note;
      text(8, middle, name).append(thickness);
    }
    y += high;
  });
  line(`M0 ${y}H${w}`, 'edge');

  // The place of the chosen result on the rail.
  const found = outcome?.parts.flatMap(({ calculation }) => calculation?.results ?? []).find(({ key }) => key === chosen);
  const cursor = found?.position?.along_rail_m;
  if (cursor !== undefined && at(cursor) >= 0 && at(cursor) <= w) line(`M${at(cursor)} ${RAIL}V${y}`, 'cursor');

  // Every wheel has its arrow. A number stands there where the one before leaves room for it.
  const units = new Set(placed.map(({ wheel }) => String((wheel['load'] as JsonObject | undefined)?.['unit'] ?? 'kN')));
  const number = (value: number) => writeNumber(value, decimalMark()).replace('-', '\u2212');
  const free = { load: -Infinity, place: -Infinity };
  for (const { x, wheel } of [...placed].sort((one, other) => one.x - other.x)) {
    const middle = at(x);
    line(`M${middle} 17V${RAIL - 3}`, 'force');
    line(`M${middle - 5} ${RAIL - 11}L${middle} ${RAIL - 1}L${middle + 5} ${RAIL - 11}Z`, 'force-head');
    line(`M${middle} ${y}v5`, 'edge');
    const load = (wheel['load'] as JsonObject | undefined)?.['value'];
    const words = { load: typeof load === 'number' ? (units.size === 1 ? number(load) : given(wheel['load'])) : '', place: number(Number(x.toPrecision(6))) };
    for (const [name, words_] of Object.entries(words) as [keyof typeof free, string][]) {
      const half = words_.length * 3.6 + 3;
      if (!words_ || middle - half < free[name]) continue;
      text(middle, name === 'load' ? 12 : y + 17, words_, name === 'load' ? '' : 'soft', 'middle');
      free[name] = middle + half;
    }
  }
  if (placed.length > 0) {
    text(w + 13, 12, units.size === 1 ? `${t('wheelForces')} [${[...units][0]}]` : t('wheelForces'), 'soft');
    text(w + 13, y + 17, `${t('position')} [m]`, 'soft');
  }
  const total = y + 22;
  const label = [t('section'), ...bands.map(({ name, note }) => `${name} ${note}`.trim()).filter(Boolean)].join(', ');
  return svg('svg', { class: 'section-drawing', width, height: total, viewBox: `0 0 ${width} ${total}`, role: 'img', 'aria-label': label }, patterns(), ...shapes, ...texts);
}

/** What the layers are made of. The manual has no patterns yet. */
function patterns(): SVGElement {
  const pattern = (id: string, width: number, height: number, ...shapes: SVGElement[]) =>
    svg('pattern', { id: `pattern-${id}`, width, height, patternUnits: 'userSpaceOnUse' }, svg('rect', { width, height, class: `ground-${id}` }), ...shapes);
  const path = (d: string, kind: string) => svg('path', { d, class: kind });
  const dot = (cx: number, cy: number, r: number, kind: string) => svg('circle', { cx, cy, r, class: kind });
  return svg(
    'defs',
    {},
    pattern('stone', 24, 18, path('M2 4l4-2 5 2-2 5-5 0zM14 3l5 0 2 5-4 2-4-3zM5 12l6-1 2 3-3 3-5-1zM17 12l4 0 2 3-3 2-4-2z', 'stone')),
    pattern('fine', 9, 8, dot(2, 2, 0.9, 'grain'), dot(6.5, 6, 0.9, 'grain')),
    pattern('coarse', 16, 13, dot(4, 4, 1.7, 'pebble'), dot(12, 9.5, 1.7, 'pebble')),
    pattern('soil', 11, 11, path('M0 11L11 0M-2 2L2 -2M9 13L13 9', 'hatch')),
    pattern('solid', 7, 7, path('M0 7L7 0M-1 1L1 -1M6 8L8 6', 'hatch dense')),
  );
}

/** The section with its title. It can be folded away, and draws itself anew when its width changes. */
export function sectionPanel(draw: (width: number) => SVGElement, folded: { now: boolean }, fold: HTMLElement): { element: HTMLElement; show: () => void } {
  const place = h('div', { class: 'section-place' });
  const show = () => {
    const width = place.clientWidth;
    place.hidden = folded.now;
    if (!folded.now && width > 0) place.replaceChildren(draw(width));
  };
  let last = 0;
  new ResizeObserver(() => {
    if (place.clientWidth !== last && place.clientWidth > 0) {
      last = place.clientWidth;
      show();
    }
  }).observe(place);
  const element = h(
    'section',
    { class: 'panel section', 'aria-label': t('section') },
    h('header', { class: 'panel-title' }, h('h2', null, t('section')), h('span', { class: 'muted title-note', title: t('section.note') }, t('section.note')), fold),
    place,
  );
  return { element, show };
}
