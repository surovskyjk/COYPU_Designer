# Design review: Example line

> **These results must be checked by a qualified person before they are used. The program does not replace the judgement of an engineer or the standards that apply to the project.**

**NOT PASSED: at least one limit is not kept.** Limits kept: 5 of 7. Elements: 1.

| | |
|---|---|
| Project | `5f0c1d2e3b4a49788796a5b4c3d2e1f0`, revision 7 |
| Calculated with | COYPU Designer 0.1.0 |
| Fingerprint of the input | `80a990781d54dbdf6b964e395203b271b0b5eb8b1e285715d2ffdb0c6465d752` |

## Track 1, open line

Element `9b2f6c1e8d7a4b3c9e0f1a2b3c4d5e6f` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 1200 m to 1450 m. **NOT PASSED: at least one limit is not kept.**

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---:|---:|---:|---|---|
| Equivalent deformation modulus on top of Treated soil | 34.80 MPa | ≥ 30 MPa | 86.3 % | passed | Example value, not from a standard |
| Equivalent deformation modulus on top of Sub-ballast | 54.65 MPa | ≥ 45 MPa | 82.4 % | passed | Example value, not from a standard |
| Greatest deflection of the rail | 2.431 mm | ≤ 2.5 mm | 97.3 % | passed | Example value, not from a standard |
| Bending stress in the rail foot | 103.6 MPa | ≤ 160 MPa | 64.8 % | passed | Example value, not from a standard |
| Pressure between the sleeper and the ballast | 265.8 kPa | ≤ 300 kPa | 88.7 % | passed | Example value, not from a standard |
| Vertical pressure under the ballast | 128.6 kPa | ≤ 120 kPa | 107.2 % | **NOT PASSED** | Example value, not from a standard |
| Gap after a rail break at the lowest temperature | 73.34 mm | ≤ 50 mm | 146.7 % | **NOT PASSED** | Example value, not from a standard |

Note on Bending stress in the rail foot: Bending alone, without thermal stress

### Substructure layers

Methods: Method of equivalent thickness (Odemark, with Boussinesq's settlements).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Equivalent deformation modulus on top of Treated soil | 34.80 MPa |  | see above |
| Equivalent deformation modulus on top of Sub-ballast | 54.65 MPa |  | see above |

For comparison, the exact elastic solution (layered\_elastic, Poisson's ratio 0.35) gives treated\_soil: 35.6 MPa (+2 %); sub\_ballast: 52.1 MPa (-5 %).

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

### Rail, sleeper and ballast

Methods: Infinite beam on an elastic foundation (Winkler, Zimmermann); Dynamic factor from speed and track condition (Eisenmann); Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated by Newmark).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Greatest deflection of the rail | 2.431 mm | 1.70 m | see above |
| Greatest uplift of the rail beside the wheels | 0.1049 mm | -2.47 m | none given |
| Greatest bending moment with tension in the rail foot | 38.35 kN·m | 0.00 m | none given |
| Greatest bending moment with tension in the rail head | 13.45 kN·m | 0.90 m | none given |
| Bending stress in the rail foot | 103.6 MPa | 0.00 m | see above |
| Bending stress in the rail head | 116.2 MPa |  | none given |
| Greatest load of a sleeper from one rail | 85.09 kN | 1.70 m | none given |
| Pressure between the sleeper and the ballast | 265.8 kPa |  | see above |
| Vertical pressure under the ballast | 128.6 kPa |  | see above |
| Characteristic length of the rail on its support | 0.8107 m |  | none given |
| Track modulus for one rail | 58.33 MN/m² |  | none given |
| Dynamic factor for rail and sleeper | 2.029 |  | none given |
| Dynamic factor for the ballast | 1.686 |  | none given |

The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at a spacing of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; here the spacing is 0.74.

The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and the contact of wheel and rail are not added.

### Continuous welded rail

Methods: Thermal force of a fully restrained rail; Neutral temperature given by the user; Elastic-plastic longitudinal resistance (bilinear).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Neutral temperature | 22.00 °C |  | none given |
| Greatest tensile thermal force in one rail | 954.4 kN |  | none given |
| Greatest compressive thermal force in one rail | 697.5 kN |  | none given |
| Greatest tensile thermal stress | 125.6 MPa |  | none given |
| Greatest compressive thermal stress | 91.77 MPa |  | none given |
| Breathing length at a free end | 155.6 m |  | none given |
| Greatest movement of a free end | 36.67 mm |  | none given |
| Gap after a rail break at the lowest temperature | 73.34 mm |  | see above |

The compressive force says nothing about buckling: the lateral stability of the track is not calculated.

## Methods

**Method of equivalent thickness (Odemark, with Boussinesq's settlements)**

- Formula: h\_e = f·h·(E1/E0)^(1/3); E\_e = 2(1−ν²)·p·a / (w1 + w0), where w1 is the settlement of a half-space of modulus E1 between the depths 0 and h, and w0 that of a half-space of modulus E0 below the depth h\_e. Settlement below the depth z under the centre of a uniform load p on a circle of radius a: w(z) = (1+ν)·p·a/E·\[1/√(1+(z/a)²) + (1−2ν)·(√(1+(z/a)²) − z/a)\]. Units: E, p in Pa; h, a, z, w in m; f, ν without unit.
- Source: N. Odemark (1949), Undersökning av elastiska egenskaperna hos olika jordarter samt teori för beräkning av beläggningar enligt elasticitetsteorin, Statens Väginstitut, Meddelande 77; the factor f as in D. F. E. Stolle and F. W. Jung (1992), Transportation Research Record 1355
- Valid for: Linear elasticity, one Poisson's ratio for all layers, bonded layers. Refused where a layer is softer than the equivalent modulus below it. An approximation that takes everything below a layer as one homogeneous half-space: with several layers it overstates the modulus against layered\_elastic.

**Infinite beam on an elastic foundation (Winkler, Zimmermann)**

- Formula: Λ = (4EI/k)^(1/4); with ξ = \|x\|/Λ, η = e^(−ξ)(cos ξ + sin ξ) and μ = e^(−ξ)(cos ξ − sin ξ), summed over the wheels Q: deflection w = Σ Q·η/(2kΛ), bending moment M = Σ Q·Λ·μ/4, sleeper load per rail S = k·a·w, rail stress σ = M/W, contact pressure S/(b·l). The track modulus is k as given, or c/a from the stiffness c of one support, or C·b·l/a from the bedding modulus C. Units: E in Pa; I in m⁴; W in m³; k in N/m²; c in N/m; C in N/m³; Q, S in N; M in N·m; Λ, a, b, l, x, w in m.
- Source: E. Winkler (1867), Die Lehre von der Elasticität und Festigkeit; H. Zimmermann (1888), Die Berechnung des Eisenbahn-Oberbaues; M. Hetényi (1946), Beams on elastic foundation
- Valid for: Linear and evenly spread support, sleeper spacing up to 1.0·Λ. Shear deformation, the track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the sum; the report gives the greatest uplift.

**Dynamic factor from speed and track condition (Eisenmann)**

- Formula: 1 + t·φ for V \< 60 km/h; 1 + t·φ·\[1 + (V − 60)/140\] for 60 ≤ V ≤ 200 km/h, with V in km/h, φ for the condition of the track and t for the statistical certainty, both without unit.
- Source: J. Eisenmann (1972), Germans gain a better understanding of track structure, Railway Gazette International 128(8); restated in the Railway Engineering Compendium, chapter 1, railwayengineering.no
- Valid for: Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (poor track), t from 0 to 3.

**Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated by Newmark)**

- Formula: Under the corner of a rectangle B × L with uniform pressure p, at the depth z, with m = B/z and n = L/z: σ = p/(2π)·\[ m·n/√(1+m²+n²)·(1/(1+m²) + 1/(1+n²)) + arctan(m·n/√(1+m²+n²)) \]. The rectangles of both rails and of the neighbouring sleepers are added. Units: p, σ in Pa; B, L, z in m.
- Source: J. Boussinesq (1885), Application des potentiels à l'étude de l'équilibre et du mouvement des solides élastiques; N. M. Newmark (1935), Simplified computation of vertical pressures in elastic foundations, University of Illinois, Engineering Experiment Station, Circular 24
- Valid for: Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, pressure at the point below the middle of the most loaded area. Ballast from 0.1 m to 1 m.

**Thermal force of a fully restrained rail**

- Formula: N = E·A·α·\|T\_n − T\|, σ = N/A: tension below the neutral temperature T\_n, compression above it. Units: E, σ in Pa; A in m²; α in 1/K; T in °C; N in N.
- Source: Hooke's law with thermal strain; for rails for example A. D. Kerr (1978), Analysis of thermal track buckling in the lateral plane, Acta Mechanica 30; Railway Engineering Compendium, chapter 11, railwayengineering.no
- Valid for: Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.

**Neutral temperature given by the user**

- Formula: T\_n is used as given, in °C.
- Source: The user's input
- Valid for: Neutral temperatures from −20 °C to 60 °C.

**Elastic-plastic longitudinal resistance (bilinear)**

- Formula: The resistance grows as r·u/u0 up to the displacement u0 and stays r beyond it. β = √(r/(u0·E·A)). Where N ≤ E·A·β·u0: u = N/(E·A·β). Otherwise the sliding length is L\_s = (N − E·A·β·u0)/r and u = u0 + β·u0·L\_s + r·L\_s²/(2·E·A). Gap after a break g = 2u. The breathing length reaches to where 99 % of N acts: L\_s plus the elastic part. Units as in constant; u0 in m; β in 1/m.
- Source: Bar on an elastic-plastic foundation; the bilinear law as in track-bridge interaction analyses, for example J. Vendel et al. (2022), Comprehensive verification of the behavior of the continuous welded rail on the bridge, Acta Polytechnica CTU Proceedings
- Valid for: Loading in one direction only: the path back after a change of temperature is not followed. Otherwise as in constant.

## Not covered

Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are the right ones.
