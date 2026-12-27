# What is proven, and what is not

**The results must be checked by a qualified person.** This page says what the tests show, so that the check can go where it is
needed. The tests of the calculations are in `crates/core/tests`. A tolerance is relative unless a unit stands beside it.

## Substructure layers

| Method | Compared with | Tolerance |
|---|---|---|
| `odemark` | the strains from Boussinesq's stresses, added up over the depth by Simpson's rule | 1e-6 |
| `ivanov` | the strains of its own stress model, added up the same way | 1e-9 |
| `ivanov` | worked examples 1, 2 and 3 of SŽ S4 (2025), annex 8, which rounds the ratios on the way | 0.01 |
| `layered_elastic` | the closed kernel for two layers, ν = 0.5, from general knowledge | 1e-9 |
| `layered_elastic` | an axisymmetric stress function for three and four layers, all constants from one system of equations; ν = 0, 0.35, 0.5 | 1e-9 |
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
| characteristic length, foot stress, sleeper load, contact pressure of one wheel | worked example, A. Lau, Railway Engineering Compendium, chapter 1 (railwayengineering.no) | 0.001 |
| moment and stress of two wheels | the same source | 0.002 |
| dynamic factor of Eisenmann, and its results | the same source | 0.002 |
| moments of two and three neighbouring wheels against one | C. Esveld, Modern Railway Track, digital edition 4.1, section 5.3.2 | 0.005 |
| deflection and moments of a bogie | the same book, section 5.3.3 | 0.01 |
| characteristic length, foot stress and contact pressure for three rails | the same book, table 5.6 | 0.001; 0.01; 0.005 N/mm² |
| dynamic factor, foot stress, sleeper load, contact pressure | the same book, section 5.7 and exercises 5.9.1, 5.9.3 and 5.9.4 | 0.003 |
| deflection and sagging moment, groups of 1 to 4 wheels, three track moduli; also wheels at a distance that puts the greatest deflection beside them | finite elements on an evenly spread support | 1e-5 |
| uplift and hogging moment | the same | 1e-4 |
| pressure under the ballast, `boussinesq` | Boussinesq's point load, added up by Simpson's rule over the loaded areas of 200 sleepers on each side | 1e-6 |
| pressure under the ballast, `load_spread` | equilibrium on the spread area, in the three cases of overlap; the published formula for tan θ = 1/2, Indraratna et al. (2011), eq. (2.41) | 1e-12 |

The support is evenly spread. Finite elements with a separate spring under each sleeper show what that leaves out, for one wheel:

| Spacing / characteristic length | Moment, wheel midway between sleepers | Moment, wheel above a sleeper | Deflection |
|---|---|---|---|
| 0.6 | up to 3.3 % too small | up to 7 % too great | within 2 % |
| 0.8 | up to 6 % too small | up to 13 % too great | within 2 % |
| 1.0 | up to 9.5 % too small | up to 22.5 % too great | within 2 % |

## Continuous welded rail

| Result | Compared with | Tolerance |
|---|---|---|
| thermal force, breathing length | worked examples, A. Lau, Railway Engineering Compendium, chapter 11, which rounds E·α | 0.01 |
| thermal force | C. Esveld, Modern Railway Track, digital edition 4.1, fig. 7.26 | 0.001 |
| neutral temperature after tensioning | the Compendium, chapter 11, and SŽ S3/2 (2024), annex L | 1e-12 |
| gap and moving length after a cut | U.S. Federal Railroad Administration, DOT/FRA/ORD-97/01. The report gives no cross-section or modulus: the first is from DOT/FRA/ORD-13/16, fig. 2-10, the second is the 210 GPa of Esveld | 0.01 |
| end movement and gap, elastic-plastic | finite elements of a bar on yielding springs, Newton's method | 1e-5 |
| breathing length, elastic-plastic | the same | 0.04 m |
| end movement, constant resistance | the same with a yield displacement of 0.1 µm | 1e-3 |
| breathing length, constant resistance | the same | 0.2 m |

## The formulas that are shown

A formula is written once, and what the reader sees is made of the words that the compiler reads ([ADR 0005](adr/0005-formulas.md)).

| What | Compared with | Tolerance |
|---|---|---|
| every formula, read from its text | the compiled function, for many values in the symbols' ranges | the same to the last bit |
| the same formula as it is arranged for the reader | the compiled function | 1e-12 |
| every step of a calculation, for every method and option, in three languages | the number that the calculation used | the same to the last bit |
| each result | the step that it comes from | the same to the last bit |

The program repeats the third comparison for the user's own numbers and shows the outcome beside each step.

## The examples in the program

The page **Examples** and the command `coypu-designer examples` calculate 28 examples and compare them with known results.

- Seven have round numbers chosen here, so that each result can be followed in the head: 1e-9.
- Twenty-one are published: A. Lau, Railway Engineering Compendium, chapters 1 and 11; C. Esveld, Modern Railway Track, digital edition 4.1; SŽ S4
  (2025), annex 8; SŽ S3/2 (2024), annex L. Their tolerances are 1e-9 to 0.01, by the digits that the source prints.
- Where an example needs a value that its source does not give, the value is chosen here and the example says so. A test shows that it does not change the
  compared results.

They show that the installed program calculates as intended. They do not replace the check of the user's own results.

## The program

- The committed results of the examples come out identical to the last digit on Windows and Linux (CI).
- A result or report is never left cut off under its name; a program that is killed can leave an empty file. An output never replaces the input or the other output.
- The program and the JSON Schema refuse the same malformed documents, and every example and result matches its schema.
- The fingerprints agree with a second implementation in another language.
- The app and the command line use the same crates. The page of the app formats no result; a test compares its numbers with those of the reports.
- The real app is started on Linux and Windows in CI: a calculation is opened, changed, saved, copied, exported and opened again.
- The LaTeX sheets of the examples compile in three languages (CI).

## Not proven

- **The evaluator of the shown formulas uses the same `libm`** as the calculation. A fault in an elementary function would not be seen there. The second
  methods above use it too, but in other formulas.
- **What is found by numbers has no formula to work out again:** the place of a greatest value, and the integral of `layered_elastic`. The steps say so. Their proof
  is the comparison with the second methods above.
- **How a formula looks** on the screen was checked by eye on Windows and Linux, not by a test. So were the printed pages, on Linux only.
- **The file dialogs of the system and the question before closing** are answered by the tests, not opened.
- **No comparison with measurements on a real track, and none with another program.** The proofs show that the formulas are calculated correctly, not that
  a formula fits a given track.
- **The original works were not opened:** Odemark, Ivanov, Burmister, Winkler, Zimmermann, Eisenmann and Boussinesq are named as the sources below name them.
- **Derived here, in no opened source:** the step from Odemark's thickness to a modulus, the solution of `layered_elastic`, the integral of Boussinesq's
  point load over a rectangle, the overlap of the areas in `load_spread`, and the joint of the elastic and the plastic part in `elastic_plastic`.
  The second methods above prove them.
- **Eisenmann's factor is empirical.** Only its published numbers are reproduced. The same holds for the angle of `load_spread` and the factor f of `odemark`.
- **The second method for `odemark` and `ivanov` starts from the same assumptions,** for `ivanov` from the stress model that Plášek, Frantík and
  Svobodová (2020) describe. It proves the calculation, not the assumptions. The distance from
  `layered_elastic` above shows what they cost.
- **`layered_elastic` is exact for elastic material only.** Soils are not elastic; a modulus from a plate test is an approximation in every method.
- **The accepted ranges** without a method behind them are the program's own bounds against mistakes. They come from no source, and the message
  of a refusal says so.
- **The input values.** Whether a resistance, a stiffness or a modulus is right for the track is for the user to show.
- **Not calculated at all:** lateral stability of the welded rail, rail on bridges, the sum of bending, thermal and residual stress, lateral forces,
  fatigue, sleeper bending, settlement over time, bearing failure of the ground, frost and drainage, and the way back of a
  rail after a change of temperature.
- **Builder** does not read or write the exchange format yet.

## Sources that were opened

Every citation, and every number that names a source, was read in one of these. The copies are not in the repository. The other numbers in the
tests are chosen here, to compare two methods.

- C. Esveld, Modern Railway Track, digital edition 4.1, ISBN 978-1-326-05172-3
- D. Li, J. Hyslip, T. Sussmann and S. Chrismer (2016), Railway Geotechnics
- B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted Track
- J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure
- R. Menius and V. Matthews (2017), Bahnbau und Bahninfrastruktur
- W. Zhai (2020), Vehicle–Track Coupled Dynamics: Theory and Applications
- SŽ S4 (2025), Železniční spodek; SŽ S3/2 (2024), Bezstyková kolej
- EN 1991-2, 6.5.4.4, for the bilinear resistance; EN 16432-2, for the factor f of Odemark's method
- A. Lau, Railway Engineering Compendium, chapters 1 and 11, railwayengineering.no
- O. Plášek, P. Frantík and N. Svobodová (2020), Track bed design and evaluation methods, CETRA 2020
- J. Mandula (2010), Contribution to modelling of sleeper bed, CETRA 2010
- J. Vendel et al. (2022), Comprehensive verification of the behavior of the continuous welded rail on the bridge, Acta Polytechnica CTU Proceedings 35
- G. Samavedam et al. (1997), DOT/FRA/ORD-97/01; A. Kish and G. Samavedam (2013), DOT/FRA/ORD-13/16
