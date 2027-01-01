# Examples

**These are not designs.** The names, ids, stations, rail lengths and the combination of the values are invented; the kinds of the layers follow their names. Every engineering value comes
from one of the sources below, which were opened for it. The limits are values from textbooks that show how a limit is given; they
replace no standard and no requirement of an infrastructure manager.

## `track-section`

| Values | Source |
|---|---|
| layers: 70 MPa; 0.15 m with 140 MPa; 0.30 m with 280 MPa; ν = 0.35 | Esveld, fig. 5.26. It takes ν = 0.4 in the two layers; the program has one ratio for all |
| correction factor 0.9 | Esveld, eq. (5.84) |
| plate of 300 mm | SŽ S4 (2025), Železniční spodek |
| rail: modulus, second moment, section moduli, area, expansion | Esveld, tables 5.2 and 5.5 (UIC 54) |
| bedding modulus 0.15 N/mm³, sleeper spacing 0.60 m, half a sleeper of 0.73 m by 0.2885 m on average, wheel 100 kN, 100 km/h, φ = 0.2 | Esveld, exercise 5.9.4 |
| second wheel at 2.5 m | Esveld, section 5.3.3 |
| rail distance 1.5 m | Esveld, section 2.2, nominal track width |
| ballast of 0.30 m | Esveld, fig. 5.26 |
| t = 3, 2 and 1 | Esveld, sections 5.6.2 and 5.8.3 |
| rail temperatures −30 °C and 60 °C | Holzfeind et al., section 2.2.2 |
| neutral temperature 25 °C | Esveld, section 9.8 |
| resistance 10 kN/m for one rail, reached at 2 mm | Vendel et al., p. 55: 20 kN/m for a track, unloaded and well maintained |

The limits name their source themselves. Two of them are not kept: that is meant, so that the report shows it.

`track-section.coypud` is the same design as a file of the app. `track-section.sheet.tex` and `track-section.sheet.md` are its calculation sheet
with every step.

## `two-designs-not-passed`

| Values | Source |
|---|---|
| 10 MPa; layers of 110 MPa, 0.30 m, or 0.40 m and 0.25 m | SŽ S4 (2025), annex 8, examples 2 and 3 |
| ν = 0.35 | Esveld, fig. 5.26, for the subgrade |
| rail, 100 N/cm³, sleeper spacing 0.60 m | Esveld, tables 5.2, 5.5 and 5.6 (UIC 60) |
| loaded area 0.30 m by 0.95 m | Esveld, table 5.6, gives 2850 cm²; its sides are chosen here |
| two wheels of 125 kN at 2.5 m | Esveld, section 5.3.3 |
| ballast of 0.35 m, angle 35° | Zhai, fig. C.1 and table C.1 |
| dynamic factors 1.77, 1.51 and 1.26 | Esveld, eq. (5.59) for 100 km/h, φ = 0.2 and t = 3, 2 and 1 |
| 350 m of rail extended by 88.55 mm at 1 °C | SŽ S3/2 (2024), Bezstyková kolej, annex L |
| rail temperatures, resistance, rail distance | as above |

## Sources

- C. Esveld, Modern Railway Track, digital edition 4.1
- J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure
- J. Vendel et al. (2022), Comprehensive verification of the behavior of the continuous welded rail on the bridge,
  [Acta Polytechnica CTU Proceedings 35](https://ojs.cvut.cz/ojs/index.php/APP/article/view/8151), 54–60
- W. Zhai (2020), Vehicle–Track Coupled Dynamics: Theory and Applications
