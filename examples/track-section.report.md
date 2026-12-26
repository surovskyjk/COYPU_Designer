# Design review: Example line

> **These results must be checked by a qualified person before they are used. The program does not replace the judgement of an engineer or the standards that apply to the project.**

**NOT PASSED: at least one limit is not kept.** Limits kept: 3 of 5. Elements: 1.

| | |
|---|---|
| Project | `5f0c1d2e3b4a49788796a5b4c3d2e1f0`, revision 7 |
| Calculated with | COYPU Designer 0.1.0 |
| Fingerprint of the input | `2427619442e3d51057476252b9ed413e1be5e838a186424a32feab9fe3b2bd93` |

## Track 1, open line

Element `9b2f6c1e8d7a4b3c9e0f1a2b3c4d5e6f` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 1200 m to 1450 m. **NOT PASSED: at least one limit is not kept.**

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---:|---:|---:|---|---|
| Equivalent deformation modulus on top of Sub-ballast | 90.18 MPa | ≥ 80 MPa | 88.8 % | passed | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.7, ground called good |
| Bending stress in the rail foot | 106.4 MPa | ≤ 220 MPa | 48.4 % | passed | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.3, repeated loading, steel of 900 N/mm² |
| Pressure between the sleeper and the ballast | 263.9 kPa | ≤ 300 kPa | 88.0 % | passed | C. Esveld, Modern Railway Track, digital edition 4.1, exercise 5.9.4 |
| Vertical pressure under the ballast | 113.7 kPa | ≤ 89 kPa | 127.8 % | **NOT PASSED** | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.7, for a modulus of 80 N/mm² and 2 million cycles |
| Gap after a rail break at the lowest temperature | 60.22 mm | ≤ 19 mm | 317.0 % | **NOT PASSED** | J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, section 2.2.2, joint gap |

Note on Bending stress in the rail foot: Bending alone; the source has already taken off thermal and residual stress

### Substructure layers

Methods: Method of equivalent thickness (Odemark, with Boussinesq's settlements).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Equivalent deformation modulus on top of Sub-ballast | 90.18 MPa |  | see above |
| Equivalent deformation modulus on top of Ballast | 176.8 MPa |  | none given |

For comparison, the exact elastic solution (layered\_elastic, Poisson's ratio 0.35) gives sub\_ballast: 93.1 MPa (+3 %); ballast: 172.7 MPa (-2 %).

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

### Rail, sleeper and ballast

Methods: Infinite beam on an elastic foundation (Winkler, Zimmermann); Dynamic factor from speed and track condition (Eisenmann); Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated over rectangles).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Greatest deflection of the rail | 2.058 mm | 0.00 m | none given |
| Greatest uplift of the rail beside the wheels | 0.08894 mm | -2.46 m | none given |
| Greatest bending moment with tension in the rail foot | 33.30 kN·m | 0.00 m | none given |
| Greatest bending moment with tension in the rail head | 14.39 kN·m | 1.25 m | none given |
| Bending stress in the rail foot | 106.4 MPa | 0.00 m | see above |
| Bending stress in the rail head | 119.4 MPa |  | none given |
| Greatest load of a sleeper from one rail | 65.02 kN | 0.00 m | none given |
| Pressure between the sleeper and the ballast | 263.9 kPa |  | see above |
| Vertical pressure under the ballast | 113.7 kPa |  | see above |
| Characteristic length of the rail on its support | 0.7822 m |  | none given |
| Track modulus for one rail | 52.65 MN/m² |  | none given |
| Dynamic factor for rail and sleeper | 1.771 |  | none given |
| Dynamic factor for the pressure on the ballast | 1.514 |  | none given |
| Dynamic factor for the pressure under the ballast | 1.257 |  | none given |

The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at a spacing of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; here the spacing is 0.77.

The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and the contact of wheel and rail are not added.

### Continuous welded rail

Methods: Thermal force of a fully restrained rail; Neutral temperature given by the user; Elastic-plastic longitudinal resistance (bilinear).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Neutral temperature | 25.00 °C |  | none given |
| Greatest tensile thermal force in one rail | 920.5 kN |  | none given |
| Greatest compressive thermal force in one rail | 585.8 kN |  | none given |
| Greatest tensile thermal stress | 132.8 MPa |  | none given |
| Greatest compressive thermal stress | 84.53 MPa |  | none given |
| Breathing length at a free end | 124.8 m |  | none given |
| Greatest movement of a free end | 30.11 mm |  | none given |
| Gap after a rail break at the lowest temperature | 60.22 mm |  | see above |

The compressive force says nothing about buckling: the lateral stability of the track is not calculated.

## Methods

**Method of equivalent thickness (Odemark, with Boussinesq's settlements)**

- Formula: h\_e = f·h·(E1/E0)^(1/3); E\_e = 2(1−ν²)·p·a / (w1 + w0), where w1 is the settlement of a half-space of modulus E1 between the depths 0 and h, and w0 that of a half-space of modulus E0 below the depth h\_e. Settlement below the depth z under the centre of a uniform load p on a circle of radius a: w(z) = (1+ν)·p·a/E·\[1/√(1+(z/a)²) + (1−2ν)·(√(1+(z/a)²) − z/a)\]. Units: E, p in Pa; h, a, z, w in m; f, ν without unit.
- Source: Equivalent thickness: C. Esveld, Modern Railway Track, digital edition 4.1, eq. (5.84), with f = 0.9; B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted Track, eq. (2.31), without a factor. The step from the thickness to the modulus is derived here from the settlement of a half-space (docs/verification.md)
- Valid for: Linear elasticity, one Poisson's ratio for all layers, bonded layers. Refused where a layer is softer than the equivalent modulus below it. An approximation that takes everything below a layer as one homogeneous half-space: several layers can overstate the modulus against layered\_elastic.

**Infinite beam on an elastic foundation (Winkler, Zimmermann)**

- Formula: Λ = (4EI/k)^(1/4); with ξ = \|x\|/Λ, η = e^(−ξ)(cos ξ + sin ξ) and μ = e^(−ξ)(cos ξ − sin ξ), summed over the wheels Q: deflection w = Σ Q·η/(2kΛ), bending moment M = Σ Q·Λ·μ/4, sleeper load per rail S = k·a·w, rail stress σ = M/W, contact pressure S/(b·l). The track modulus is k as given, or c/a from the stiffness c of one support, or C·b·l/a from the bedding modulus C. Units: E in Pa; I in m⁴; W in m³; k in N/m²; c in N/m; C in N/m³; Q, S in N; M in N·m; Λ, a, b, l, x, w in m.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, sections 5.2, 5.3 and 5.8.2 (eq. 5.10, 5.17 to 5.28, 5.43, 5.76, 5.80), which names Winkler and Zimmermann; the same beam in D. Li et al. (2016), Railway Geotechnics, eq. (4.1) to (4.10)
- Valid for: Linear and evenly spread support, sleeper spacing up to 1.0·Λ (the program's own bound). Shear deformation, the track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the sum; the report gives the greatest uplift.

**Dynamic factor from speed and track condition (Eisenmann)**

- Formula: 1 + t·φ for V \< 60 km/h; 1 + t·φ·\[1 + (V − 60)/140\] for 60 ≤ V ≤ 200 km/h, with V in km/h, φ for the condition of the track and t for the statistical certainty, both without unit.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 5.6.2, eq. (5.59), and 5.8.3 for the formation; A. Lau, Railway Engineering Compendium, chapter 1, railwayengineering.no
- Valid for: Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (bad track), t from 0 to 3. For t, Esveld takes 3 for the rail and its supports, 2 for the ballast and 1 for the formation; the Compendium takes 2 for the ground as well.

**Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated over rectangles)**

- Formula: Under the corner of a rectangle B × L with uniform pressure p, at the depth z, with m = B/z and n = L/z: σ = p/(2π)·\[ m·n/√(1+m²+n²)·(1/(1+m²) + 1/(1+n²)) + arctan(m·n/√(1+m²+n²)) \]. The rectangles of both rails and of the neighbouring sleepers are added. Units: p, σ in Pa; B, L, z in m.
- Source: Boussinesq's point load as in D. Li, J. Hyslip, T. Sussmann and S. Chrismer (2016), Railway Geotechnics, eq. (4.14). Its integral over a rectangle is derived here and proven in the tests. The sum over the sleepers as in C. Esveld, Modern Railway Track, digital edition 4.1, section 5.8.3
- Valid for: Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, pressure at the point below the middle of the most loaded area.

**Thermal force of a fully restrained rail**

- Formula: N = E·A·α·\|T\_n − T\|, σ = N/A: tension below the neutral temperature T\_n, compression above it. Units: E, σ in Pa; A in m²; α in 1/K; T in °C; N in N.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.55); A. Lau, Railway Engineering Compendium, chapter 11, eq. (11.3), railwayengineering.no
- Valid for: Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.

**Neutral temperature given by the user**

- Formula: T\_n is used as given, in °C.
- Source: The user's input
- Valid for: Neutral temperatures from −20 °C to 60 °C.

**Elastic-plastic longitudinal resistance (bilinear)**

- Formula: The resistance grows as r·u/u0 up to the displacement u0 and stays r beyond it. β = √(r/(u0·E·A)). Where N ≤ E·A·β·u0: u = N/(E·A·β). Otherwise the sliding length is L\_s = (N − E·A·β·u0)/r and u = u0 + β·u0·L\_s + r·L\_s²/(2·E·A). Gap after a break g = 2u. The breathing length reaches to where 99 % of N acts: L\_s plus the elastic part. Units as in constant; u0 in m; β in 1/m.
- Source: The bilinear law: EN 1991-2, 6.5.4.4; J. Vendel et al. (2022), Comprehensive verification of the behavior of the continuous welded rail on the bridge, Acta Polytechnica CTU Proceedings 35. The elastic and the plastic part each: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.56) to (7.64). The two are joined here where sliding begins, which the tests prove
- Valid for: Loading in one direction only: the path back after a change of temperature is not followed. Otherwise as in constant.

## Not covered

Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are the right ones.
