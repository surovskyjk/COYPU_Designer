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

- Formula: r = D/2; h\_e = h·f·³√(E\_1/E\_0); s = (1 + ν)·(1/√(1 + z²/r²) + (1 − 2·ν)/(√(1 + z²/r²) + z/r)); E\_e = E\_0·s\_0/((s\_0 − s\_h)·E\_0/E\_1 + s\_e). s\_0, s\_h and s\_e are the settlement s below the depths 0, h and h\_e. Symbols: D in m: diameter of the load plate; r in m: radius of the load plate; h in m: thickness of the layer; f: correction factor; E\_1 in Pa: modulus of the layer; E\_0 in Pa: equivalent modulus below the layer; h\_e in m: equivalent thickness of the layer, in the material below it; z in m: depth; ν: Poisson's ratio; s: settlement below a depth, as a multiple of p·r/E; s\_0: settlement of the whole half-space; s\_h: settlement below the thickness of the layer; s\_e: settlement below the equivalent thickness; E\_e in Pa: equivalent modulus on top of the layer.
- Source: Equivalent thickness: C. Esveld, Modern Railway Track, digital edition 4.1, eq. (5.84), with f = 0.9; B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted Track, eq. (2.31), without a factor. The step from the thickness to the modulus is derived here from the settlement of a half-space (docs/verification.md)
- Valid for: Linear elasticity, one Poisson's ratio for all layers, bonded layers. Refused where a layer is softer than the equivalent modulus below it. An approximation that takes everything below a layer as one homogeneous half-space: several layers can overstate the modulus against layered\_elastic.

**Infinite beam on an elastic foundation (Winkler, Zimmermann)**

- Formula: k = c/a; k = C·b·l/a; Λ = ⁴√(4·E·I/k); ξ = \|(x − X)/Λ\|; η = e^(−ξ)·(cos ξ + sin ξ); μ = e^(−ξ)·(cos ξ − sin ξ); F = Σ\_i Q·D\_r·η; w = F/(2·k·Λ); u = max(−w, 0); M = Σ\_i Q·D\_r·Λ·μ/4; M\_h = max(−M, 0); σ = M/W; S = k·a·w; q = S·D\_b/(D\_r·b·l). The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels. The track modulus is k as given, or it follows from the stiffness c of one support or from the bedding modulus C. Symbols: c in N/m: stiffness of one support of one rail; a in m: sleeper spacing; k in N/m²: track modulus for one rail, from the stiffness of a support; C in N/m³: bedding modulus under the sleeper; b in m: width of the loaded area, along the track; l in m: length of the loaded area, across the track; E in Pa: modulus of elasticity of the rail; I in m⁴: second moment of area of the rail; Λ in m: characteristic length of the rail on its support; x in m: place along the rail; X in m: position of the wheel; ξ: distance from a wheel, in characteristic lengths; η: share of a wheel in the deflection, by its distance; μ: share of a wheel in the bending moment, by its distance; Q in N: load of the wheel; D\_r: dynamic factor for the rail and the sleeper; F in N: loads of the wheels, weighted by their shares; w in m: deflection of the rail; u in m: uplift of the rail; M in N·m: bending moment of the rail; M\_h in N·m: bending moment with tension in the rail head; W in m³: section modulus; σ in Pa: bending stress in the rail; S in N: load of a sleeper from one rail; D\_b: dynamic factor for the pressure on the ballast; q in Pa: pressure between the sleeper and the ballast.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, sections 5.2, 5.3 and 5.8.2 (eq. 5.10, 5.17 to 5.28, 5.43, 5.76, 5.80), which names Winkler and Zimmermann; the same beam in D. Li et al. (2016), Railway Geotechnics, eq. (4.1) to (4.10)
- Valid for: Linear and evenly spread support, sleeper spacing up to 1.0·Λ (the program's own bound). Shear deformation, the track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the sum; the report gives the greatest uplift.

**Dynamic factor from speed and track condition (Eisenmann)**

- Formula: D = 1 + t·φ·(1 + max(V − 60, 0)/140). Symbols: t: statistical certainty; φ: condition of the track; V in km/h: speed; D: dynamic factor.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 5.6.2, eq. (5.59), and 5.8.3 for the formation; A. Lau, Railway Engineering Compendium, chapter 1, railwayengineering.no
- Valid for: Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (bad track), t from 0 to 3. For t, Esveld takes 3 for the rail and its supports, 2 for the ballast and 1 for the formation; the Compendium takes 2 for the ground as well.

**Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated over rectangles)**

- Formula: x = x\_w + a·j; S\_f = max(k·a·w·D\_f/D\_r, 0); q = S\_f/(b·l); y = a·j; K = (m·n/√(1 + m² + n²)·(1/(1 + m²) + 1/(1 + n²)) + arctan(m·n/√(1 + m² + n²)))/(2·π); J = K(y/h + b/(2·h), z/h + l/(2·h)) − K(y/h − b/(2·h), z/h + l/(2·h)) − K(y/h + b/(2·h), z/h − l/(2·h)) + K(y/h − b/(2·h), z/h − l/(2·h)); p = Σ\_j q·J. The areas under both rails and under the neighbouring sleepers are added: z = 0 for this rail and z = s for the other one. Symbols: x\_w in m: place of the most loaded sleeper; a in m: sleeper spacing; j: number of the sleeper, counted from the most loaded one; x in m: place of a sleeper in the row; k in N/m²: track modulus for one rail; w in m: deflection of the rail above the sleeper; D\_f: dynamic factor for the pressure under the ballast; D\_r: dynamic factor for the rail and the sleeper; S\_f in N: load of a sleeper in the row, zero where the rail rises; b in m: width of the loaded area, along the track; l in m: length of the loaded area, across the track; q in Pa: pressure of a sleeper on the ballast; y in m: distance of a sleeper from the most loaded one; m: width of the rectangle over the depth; n: length of the rectangle over the depth; K: share of the pressure that arrives under the corner of a rectangle; z in m: distance of the area's middle, across the track; h in m: thickness of the ballast under the sleeper; J: share of the pressure of a loaded area that arrives at the point; p in Pa: vertical pressure under the ballast.
- Source: Boussinesq's point load as in D. Li, J. Hyslip, T. Sussmann and S. Chrismer (2016), Railway Geotechnics, eq. (4.14). Its integral over a rectangle is derived here and proven in the tests. The sum over the sleepers as in C. Esveld, Modern Railway Track, digital edition 4.1, section 5.8.3
- Valid for: Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, pressure at the point below the middle of the most loaded area.

**Thermal force of a fully restrained rail**

- Formula: N = E·A·max(α·(T\_n − T\_min), 0); N = E·A·max(α·(T\_max − T\_n), 0); σ = N/A. Symbols: E in Pa: modulus of elasticity of the rail; A in m²: cross-section of the rail; α in 1/K: thermal expansion of the rail; T\_n in °C: neutral temperature; T\_min in °C: lowest rail temperature; N in N: tensile thermal force at the lowest rail temperature; T\_max in °C: highest rail temperature; σ in Pa: thermal stress.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.55); A. Lau, Railway Engineering Compendium, chapter 11, eq. (11.3), railwayengineering.no
- Valid for: Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.

**Neutral temperature given by the user**

- Formula: The neutral temperature is used as given.
- Source: The user's input
- Valid for: Neutral temperatures from −20 °C to 60 °C.

**Elastic-plastic longitudinal resistance (bilinear)**

- Formula: λ = √(E·A·u\_0/r); N\_0 = E·A·u\_0/λ; L = −λ·ln(1 − 0.99); u = λ·N/(E·A); L\_s = (N − N\_0)/r; u = u\_0 + L\_s·u\_0/λ + L\_s·(N − N\_0)/(2·E·A); L = L\_s − λ·ln((1 − 0.99)·N/N\_0); L = 0.99·N/r; g = 2·u. The resistance grows evenly up to the displacement u\_0 and stays the same beyond it. The rail slides where N is above N\_0. The breathing length reaches to where 99 % of the thermal force acts. Symbols: E in Pa: modulus of elasticity of the rail; A in m²: cross-section of the rail; u\_0 in m: displacement where sliding begins; r in N/m: longitudinal resistance in sliding; λ in m: characteristic length of the elastic part, 1/β; N\_0 in N: force at which sliding begins; L in m: breathing length without sliding, to where 99 % of the force acts; N in N: thermal force; u in m: movement of a free end without sliding; L\_s in m: length on which the rail slides; g in m: gap after a rail break.
- Source: The bilinear law: EN 1991-2, 6.5.4.4; J. Vendel et al. (2022), Comprehensive verification of the behavior of the continuous welded rail on the bridge, Acta Polytechnica CTU Proceedings 35. The elastic and the plastic part each: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.56) to (7.64). The two are joined here where sliding begins, which the tests prove
- Valid for: Loading in one direction only: the path back after a change of temperature is not followed. Otherwise as in constant.

## Not covered

Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are the right ones.
