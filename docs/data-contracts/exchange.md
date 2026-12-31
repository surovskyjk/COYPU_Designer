# Formats, version 1

Three JSON documents in UTF-8:

| `format` | Holds | Schema | Decision |
|---|---|---|---|
| `coypu-designer-input` | what is to be calculated, from Builder or another program | [input](../../schemas/coypu-designer-input-1.schema.json) | [ADR 0004](../adr/0004-exchange-format.md) |
| `coypu-designer-result` | what came out | [result](../../schemas/coypu-designer-result-1.schema.json) | [ADR 0004](../adr/0004-exchange-format.md) |
| `coypu-designer-calculation` | Designer's own file, `.coypud`: what the user entered, finished or not | [calculation](../../schemas/coypu-designer-calculation-1.schema.json) | [ADR 0006](../adr/0006-calculation-file.md) |

The folder [examples](../../examples) has some of each. Input and result are the exchange with other programs; the calculation file is
described [at the end](#calculation-file).

The schemas fix names, types and units. The program also checks validity ranges, unique keys, ordered stations and that a limit
names an existing result.

**Version 1 is not released yet.** Until the first release it can still gain optional members. After that every new member raises `version`,
because the documents are read strictly.

**File names.** What a file holds is told by `format`, not by its name. In a project folder the names `<name>.input.designer.json` and
`<name>.result.designer.json` are recommended, so that other programs find both by the same ending.

## Input

| Field | Meaning |
|---|---|
| `format`, `version` | `"coypu-designer-input"` and `1`. Any other version is refused |
| `application` | optional: `name` and `version` of the writing program |
| `sources[]` | optional: the files the document was made from, each with `name`, without its folder, and `sha256` of its bytes. The result repeats them. A program such as COYPU Launcher can tell from them that a newer file exists |
| `project` | `id` and `revision` as in Builder; `name` optional |
| `elements[]` | 1 to 10,000 elements |

An element:

| Field | Meaning |
|---|---|
| `id` | Builder's permanent id: 32 lowercase hexadecimal characters, no dashes. Any version of UUID; an id that is no UUID, such as Builder's `stops`, names no element here |
| `name` | optional, for the reader |
| `alignment` | `id`, `station_start_m`, `station_end_m`: absolute stations in metres as in Builder, not in kilometres, the first below the last; they need not begin at 0. The same `id` may appear again with another range |
| `substructure`, `track`, `welded_rail` | at least one of the calculations below |
| `limits[]` | optional |

A value with a unit is `{"value": 60, "unit": "MPa"}`:

| Quantity | Units |
|---|---|
| length | `m`, `cm`, `mm` |
| area; section modulus; second moment of area | `m2`, `cm2`, `mm2`; `m3`, `cm3`, `mm3`; `m4`, `cm4`, `mm4` |
| force | `N`, `kN`, `MN` |
| pressure, stress, modulus | `Pa`, `kPa`, `MPa`, `GPa`, `N/mm2` |
| longitudinal resistance | `N/m`, `kN/m`, `N/mm` |
| stiffness of a support | `N/m`, `kN/mm`, `MN/m` |
| track modulus; bedding modulus | `N/m2`, `MN/m2`, `N/mm2`; `N/m3`, `MN/m3`, `N/mm3` |
| speed; temperature; thermal expansion; angle | `m/s`, `km/h`; `degC`; `1/K`; `rad`, `deg` |

### `substructure`

`method`: `{"type": "odemark", "correction_factor", "poisson_ratio"}`, `{"type": "ivanov"}` or
`{"type": "layered_elastic", "poisson_ratio"}`. Then `plate_diameter`, `subgrade_modulus`, optional `under_layers`, and `layers_from_bottom[]` with
`key` (`a-z`, `0-9`, `_`; unique in the element), optional `name` and `kind`, `thickness` and `modulus`.

`kind` and `under_layers` say what the layers are. They give the surfaces, and the labels of the results, their names. They change no number.

| `kind` | Meaning |
|---|---|
| `ballast` | the ballast, where the calculation includes it; in Czech *kolejové lože* |
| `sub_ballast` | a layer between the ballast and the subgrade surface; *konstrukční vrstva* |
| `base` | a layer under the subgrade surface, for weak ground; *podkladní vrstva* |

| Surface | Lies under | In Czech |
|---|---|---|
| formation | the ballast | *pláň tělesa železničního spodku* |
| subgrade surface | the lowest `sub_ballast` layer | *zemní pláň* |
| underside of the base layer | the lowest `base` layer | *subpláň* |

`under_layers` is what lies under the lowest layer, where `subgrade_modulus` belongs: `active_zone`, `natural_ground`, `embankment` or `structure`, such as a
bridge or a culvert. The program does not calculate the structure: its modulus is the user's input. A surface has no name where the kinds do not
say it, between two layers of one kind, on a structure without a `base` layer, and while the kinds contradict the order of the layers.

### `track`

All for one rail.

| Field | Meaning |
|---|---|
| `rail` | `elasticity`, `second_moment`, `section_modulus_foot`, optional `section_modulus_head` |
| `foundation` | `{"type": "track_modulus", "modulus"}`, `{"type": "support_stiffness", "stiffness"}` or `{"type": "bedding_modulus", "modulus"}` |
| `sleeper_spacing` | distance of the sleepers' middles |
| `contact_width`, `contact_length` | loaded area under one rail: along and across the track |
| `rail_distance` | distance between the middles of the two rails |
| `ballast_thickness` | under the sleeper |
| `under_ballast` | `{"type": "load_spread", "angle"}`, from the vertical, or `{"type": "boussinesq"}` |
| `wheels[]` | `position` along the rail and static `load` of the wheel, half the axle load |
| `dynamic` | `{"type": "eisenmann", "speed", "track_condition", "certainty_rail", "certainty_ballast", "certainty_formation"}` or `{"type": "given", "rail", "ballast", "formation"}`: for the rail and the sleeper load, for the pressure on the ballast, and for the pressure under it |

### `welded_rail`

`rail` with `elasticity`, `area` and `expansion`; `neutral` as `{"type": "given", "temperature"}` or
`{"type": "tensioning", "rail_temperature", "freed_length", "extension"}`; `lowest_temperature` and `highest_temperature` of the rail;
`resistance` for one rail as `{"type": "constant", "resistance"}` or `{"type": "elastic_plastic", "resistance", "elastic_displacement"}`;
`rail_length`.

### `limits[]`

`result` (a key below), `kind` (`max` or `min`), `limit` (a value above zero with a unit of the result's quantity), and optional
`source` (a short reference, at most 200 characters) and `note` (at most 500).

## Result

`application`, `sources` as in the input, `calculation`, `notice`, `project`, `input_fingerprint`, `summary` and `elements[]` in the order of the input. An element repeats `id`,
`name` and `alignment`, and has its own `input_fingerprint`, a `status`, `calculations[]` (methods, results, notes), `checks[]` and
`without_limit[]`, the keys that nothing was compared with.

`calculation` is optional and names the calculation file that the result comes from:

| Field | Meaning |
|---|---|
| `id` | the permanent id of the calculation: a UUID in lowercase with dashes. Treat it as opaque text |
| `name` | its name, for the reader |
| `file_name`, `file_sha256` | name of the file, without its folder, and SHA-256 of its bytes as saved. Both are left out where the calculation was not saved, or was changed since |

A check has `value` and `limit` in the limit's unit, `utilisation` (1 is all of the limit; `value/limit` for `max`, `limit/value` for `min`),
`status`, and a `warning` where the limit is kept only by an approximate method.

`status` is `passed`, `not_passed` or `not_checked` (no limits). The summary can also be `partly_checked`: all given limits are kept, but some
elements have none.

| Key | Unit | Limit possible |
|---|---|---|
| `substructure.equivalent_modulus.<layer key>` | MPa | yes |
| `track.rail_deflection`, `track.rail_uplift` | mm | yes |
| `track.rail_moment_sagging`, `track.rail_moment_hogging` | kN.m | yes |
| `track.rail_foot_stress`, `track.rail_head_stress` | MPa | yes |
| `track.sleeper_load` | kN | yes |
| `track.contact_pressure`, `track.pressure_under_ballast` | kPa | yes |
| `track.characteristic_length`, `track.track_modulus` | m, MN/m2 | no |
| `track.dynamic_factor_rail`, `track.dynamic_factor_ballast`, `track.dynamic_factor_formation` | 1 | no |
| `welded_rail.neutral_temperature` | degC | no |
| `welded_rail.tensile_force`, `welded_rail.compressive_force` | kN | yes |
| `welded_rail.tensile_stress`, `welded_rail.compressive_stress` | MPa | yes |
| `welded_rail.breathing_length` | m | yes |
| `welded_rail.end_movement`, `welded_rail.break_gap` | mm | yes |

Keys are permanent. A reader ignores keys it does not know.

## Fingerprint

SHA-256, as 64 lowercase hexadecimal characters, of the UTF-8 bytes of a canonical text. `input_fingerprint` of the result is that of the whole
input document; `input_fingerprint` of an element is that of its object in `elements`. The canonical text:

1. Members named `application`, `name`, `revision` or `sources` are left out, at every depth.
2. An object is `{"key":value,...}` with its keys in ascending order, an array `[value,...]`, both without spaces.
3. A number is `#` and the 16 lowercase hexadecimal digits of its IEEE 754 double, highest byte first; -0 becomes 0. So 60, 60.0 and 6e1 are
   the same.
4. A string is written as JSON with the escapes `\"`, `\\`, `\b`, `\t`, `\n`, `\f`, `\r`, and `\u00xx` in lowercase for the other characters
   below U+0020. Everything else stands as it is.

[tools/fingerprint.py](../../tools/fingerprint.py) does this with Python's standard library.

`kind` and `under_layers` of a substructure are not left out, although they change no number: the labels in the result come from them.

**Out of date:** a result belongs to an element when `id` and `alignment` agree, and it is current when the fingerprints agree too. The project's
`revision` says which state of the project was calculated; it does not decide whether a result is current.

## Calculation file

| Field | Meaning |
|---|---|
| `format`, `version` | `"coypu-designer-calculation"` and `1` |
| `id` | the permanent id: a UUID in lowercase with dashes. It is made when the calculation is started and stays the same with every save. A separate copy gets a new one |
| `name` | the name that the user gave, 1 to 200 characters |
| `application` | `name` and `version` of the program that wrote the file |
| `project`, `sources[]` | optional, as in the input document |
| `items[]` | the parts of the design, up to 10,000 |

An item:

| Field | Meaning |
|---|---|
| `name` | optional |
| `element` | optional: `id` and `alignment` of the element in Builder, as in the input document. Only an item that came from there has it, and the file then has a `project` |
| `substructure`, `track`, `welded_rail`, `limits[]` | optional, written as in the input document, but every field in them may be missing |

It holds no results and no path. Text in the place of a number, unknown fields, repeated fields and `null` are refused.

An input document opens as a calculation: its elements become items. The way back takes the items that have an `element`
and leaves the others out; it is refused while one of them is unfinished. The fingerprint of an unchanged element stays the same on this way.
