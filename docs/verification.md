# What is proven, and what is not

**The results must be checked by a qualified person.** This page says what the tests show, so that the check can go where it is
needed. The tests are in `crates/core/tests`. A tolerance is relative unless a unit stands beside it.

## Substructure layers

| Method | Compared with | Tolerance |
|---|---|---|
| `odemark` | the strains from Boussinesq's stresses, added up over the depth by Simpson's rule | 1e-6 |
| `ivanov` | the strains of its own stress model, added up the same way | 1e-9 |
| `ivanov` | a published reading of 0.71 from a chart (Hřebíček, Ľupták, Stopková 2018, MATEC Web of Conferences 235, 00007) | 0.02 |
| `layered_elastic` | Burmister's closed kernel for two layers, ν = 0.5 | 1e-9 |
| `layered_elastic` | Love's stress function for three and four layers, all constants from one system of equations; ν = 0, 0.35, 0.5 | 1e-9 |
| `layered_elastic` | seven published deflection factors, ν = 0.35, printed to three digits (Highway Research Record 145, 1966) | 0.01 |
| `layered_elastic` | one material in several layers; the corners of the accepted range stay between the softest and the stiffest modulus | 1e-10 |

How far the approximate methods lie from `layered_elastic` (ν = 0.35, plate 0.30 m):

| Cases | `odemark`, f = 1.0 | `odemark`, f = 0.9 | `ivanov` |
|---|---|---|---|
| one layer of 0.10 m to 0.60 m, 1 to 10 times stiffer than the subgrade | −1 % to +10 % | −4 % to +2 % | −3 % to +22 % |
| three layers of 0.15 m to 0.40 m on 8 MPa to 20 MPa, top layer | not stated | +4 % to +52 % | +6 % to +61 % |

A positive number means that the method shows more bearing capacity than the exact solution. The largest values belong to a weak subgrade.
The second row covers twelve cases and is not a bound for others; each result shows its own comparison.

## Rail, sleeper and ballast

| Result | Compared with | Tolerance |
|---|---|---|
| characteristic length, foot stress, sleeper load, contact pressure of one wheel | worked example, Railway Engineering Compendium, chapter 1 (railwayengineering.no) | 0.001 |
| moment and stress of two wheels | the same source | 0.002 |
| dynamic factor of Eisenmann, and its results | the same source | 0.002 |
| deflection and sagging moment, groups of 1 to 4 wheels, three track moduli | finite elements on an evenly spread support | 1e-5 |
| uplift and hogging moment | the same | 1e-4 |
| pressure under the ballast, `boussinesq` | Boussinesq's point load, added up over the loaded areas by Simpson's rule | 1e-6 |
| pressure under the ballast, `load_spread` | equilibrium on the spread area, in the three cases of overlap | 1e-12 |

The support is evenly spread. Finite elements with a separate spring under each sleeper show what that leaves out, for one wheel:

| Spacing / characteristic length | Moment, wheel midway between sleepers | Moment, wheel above a sleeper | Deflection |
|---|---|---|---|
| 0.6 | up to 3.3 % too small | up to 7 % too great | within 2 % |
| 0.8 | up to 6 % too small | up to 13 % too great | within 2 % |
| 1.0 | up to 9.5 % too small | up to 22.5 % too great | within 2 % |

## Continuous welded rail

| Result | Compared with | Tolerance |
|---|---|---|
| thermal force, breathing length | worked examples, Railway Engineering Compendium, chapter 11, which rounds E·α | 0.01 |
| neutral temperature after tensioning | the same source | 1e-12 |
| gap and moving length after a cut | U.S. Federal Railroad Administration, DOT/FRA/ORD-97/01. The report gives no cross-section or modulus; the usual ones for its rail are assumed | 0.01 |
| end movement and gap, elastic-plastic | finite elements of a bar on yielding springs, Newton's method | 1e-5 |
| breathing length, elastic-plastic | the same | 0.04 m |
| end movement, constant resistance | the same with a yield displacement of 0.1 µm | 1e-3 |
| breathing length, constant resistance | the same | 0.2 m |

## The program

- The committed results of the examples come out identical to the last digit on Windows and Linux (CI).
- The program and the JSON Schema refuse the same malformed documents, and every example and result matches its schema.
- The fingerprints agree with a second implementation in another language.

## Not proven

- **No comparison with measurements on a real track, and none with another program.** The proofs show that the formulas are calculated correctly, not that
  a formula fits a given track.
- **Some original works were not at hand:** Odemark, Ivanov, Burmister, Winkler, Zimmermann, Hetényi, Boussinesq, Newmark, Doyle's chapter 5, Kerr, and
  Eisenmann's article of 1972. Their formulas are taken from later public sources or from general knowledge, and proven as above. The titles
  are given so that a reader can check them. Ivanov's formula was also derived again from the stress model that Plášek, Frantík and Svobodová (2020)
  describe; that derivation is the second method in the tests.
- **Eisenmann's factor is empirical.** Only its published numbers are reproduced. The same holds for the angle of `load_spread` and the factor f of `odemark`.
- **The second method for `odemark` and `ivanov` starts from the same assumptions.** It proves the calculation, not the assumptions. The distance from
  `layered_elastic` above shows what they cost.
- **`layered_elastic` is exact for elastic material only.** Soils are not elastic; a modulus from a plate test is an approximation in every method.
- **The accepted ranges** without a method behind them are the program's own bounds against mistakes. They come from no standard.
- **The input values.** Whether a resistance, a stiffness or a modulus is right for the track is for the user to show.
- **Not calculated at all:** lateral stability of the welded rail, rail on bridges, the sum of bending, thermal and residual stress, lateral forces,
  fatigue, sleeper bending, settlement over time, bearing failure of the ground, frost and drainage, and the way back of a
  rail after a change of temperature.
- **Builder** does not read or write the exchange format yet.
