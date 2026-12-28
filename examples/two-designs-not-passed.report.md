# Design review: Example line

> **These results must be checked by a qualified person before they are used. The program does not replace the judgement of an engineer or the standards that apply to the project.**

**NOT PASSED: at least one limit is not kept.** Limits kept: 2 of 3. Elements: 3.

| | |
|---|---|
| Project | `5f0c1d2e3b4a49788796a5b4c3d2e1f0`, revision 7 |
| Calculated with | COYPU Designer 0.1.0 |
| Fingerprint of the input | `4db880668e53c4b6c7ca611e60714982923c146b20f36699e690e2e04911ff4b` |

## Weak subgrade, exact method

Element `1c2d3e4f5a6b47889900aabbccddeeff` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 2000 m to 2100 m. **NOT PASSED: at least one limit is not kept.**

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---:|---:|---:|---|---|
| Equivalent deformation modulus on top of Sub-ballast | 36.37 MPa | ≥ 50 MPa | 137.5 % | **NOT PASSED** | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.7, ground called moderate |

### Substructure layers

Methods: Exact linear-elastic solution of the layered half-space (Burmister's problem).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Equivalent deformation modulus on top of Sub-ballast | 36.37 MPa |  | see above |

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

## The same element further on, without limits

Element `1c2d3e4f5a6b47889900aabbccddeeff` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 2100 m to 2250 m. **Not checked: no limits are given.**

No limits are given for this element.

### Substructure layers

Methods: Arctangent formula for two layers, applied from the bottom up (Ivanov, DORNII method).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Equivalent deformation modulus on top of Crushed stone, lower layer | 48.36 MPa |  | none given |
| Equivalent deformation modulus on top of Crushed stone, upper layer | 77.19 MPa |  | none given |

For comparison, the exact elastic solution (layered\_elastic, Poisson's ratio 0.35) gives lower\_layer: 43.4 MPa (-10 %); upper\_layer: 56.3 MPa (-27 %).

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

## Siding, rail tensioned at 1 °C

Element `77e6d5c4b3a2491887f6e5d4c3b2a190` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 0 m to 480 m. **All given limits are kept.**

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---:|---:|---:|---|---|
| Bending stress in the rail foot | 117.6 MPa | ≤ 220 MPa | 53.5 % | passed | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.3, repeated loading, steel of 900 N/mm² |
| Greatest compressive thermal stress | 89.36 MPa | ≤ 100 MPa | 89.4 % | passed | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.3, temperature stress of welded rail |

### Rail, sleeper and ballast

Methods: Infinite beam on an elastic foundation (Winkler, Zimmermann); Dynamic factor given by the user; Spread of the load through the ballast at a constant angle.

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Greatest deflection of the rail | 2.606 mm | 0.01 m | none given |
| Greatest uplift of the rail beside the wheels | 0.1126 mm | -2.68 m | none given |
| Greatest bending moment with tension in the rail foot | 44.34 kN·m | 0.00 m | none given |
| Greatest bending moment with tension in the rail head | 19.45 kN·m | 1.25 m | none given |
| Bending stress in the rail foot | 117.6 MPa | 0.00 m | see above |
| Bending stress in the rail head | 132.0 MPa |  | none given |
| Greatest load of a sleeper from one rail | 74.28 kN | 0.01 m | none given |
| Pressure between the sleeper and the ballast | 222.4 kPa |  | none given |
| Vertical pressure under the ballast | 61.20 kPa |  | none given |
| Characteristic length of the rail on its support | 0.8573 m |  | none given |
| Track modulus for one rail | 47.50 MN/m² |  | none given |
| Dynamic factor for rail and sleeper | 1.770 |  | none given |
| Dynamic factor for the pressure on the ballast | 1.510 |  | none given |
| Dynamic factor for the pressure under the ballast | 1.260 |  | none given |

The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at a spacing of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; here the spacing is 0.70.

The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and the contact of wheel and rail are not added.

### Continuous welded rail

Methods: Thermal force of a fully restrained rail; Neutral temperature from the extension of a freed rail; Constant longitudinal resistance (rigid-plastic).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Neutral temperature | 23.00 °C |  | none given |
| Greatest tensile thermal force in one rail | 984.3 kN |  | none given |
| Greatest compressive thermal force in one rail | 687.1 kN |  | none given |
| Greatest tensile thermal stress | 128.0 MPa |  | none given |
| Greatest compressive thermal stress | 89.36 MPa |  | see above |
| Breathing length at a free end | 98.43 m |  | none given |
| Greatest movement of a free end | 30.00 mm |  | none given |
| Gap after a rail break at the lowest temperature | 59.99 mm |  | none given |

The compressive force says nothing about buckling: the lateral stability of the track is not calculated.

## Methods

**Exact linear-elastic solution of the layered half-space (Burmister's problem)**

- Formula: r = D/2; E\_e = 2·E\_1·(1 − ν²)/(2·(1 − ν²) + Δ). The settlement of the surface is an integral over all wave numbers of the load, from the equations of elasticity for every layer. It is worked out by numbers. This is the part beyond the settlement that the top layer's material alone would show, as a multiple of p·r/E\_1. Symbols: D in m: diameter of the load plate; r in m: radius of the load plate; Δ: further settlement through everything below the layer; E\_1 in Pa: modulus of the layer; ν: Poisson's ratio; E\_e in Pa: equivalent modulus on top of the layer.
- Source: The model of elastic layers with full bond on a half-space: D. Li, J. Hyslip, T. Sussmann and S. Chrismer (2016), Railway Geotechnics, section 4.1.4. The solution is derived here from the equations of elasticity and proven in the tests (docs/verification.md)
- Valid for: Linear elasticity, one Poisson's ratio for all layers, bonded layers of unlimited width. Layers may be softer or stiffer than those below.

**Arctangent formula for two layers, applied from the bottom up (Ivanov, DORNII method)**

- Formula: n = (E\_1/E\_0)^(1/2.5); E\_e = E\_0/(1 − 2·(1 − n^(−3.5))·arctan(n·h/D)/π). Symbols: E\_1 in Pa: modulus of the layer; E\_0 in Pa: equivalent modulus below the layer; n: ratio of the thicknesses in the two materials; h in m: thickness of the layer; D in m: diameter of the load plate; E\_e in Pa: equivalent modulus on top of the layer.
- Source: SŽ S4 (2025), Železniční spodek, annex 6, art. 12, for D = 0.30 m and without the name of an author. The name and any other D: O. Plášek, P. Frantík and N. Svobodová (2020), Track bed design and evaluation methods, CETRA 2020. The bound of h/D: J. Mandula (2010), Contribution to modelling of sleeper bed, CETRA 2010, whose chart ends at a layer of 0.6 m
- Valid for: Two-layer steps with h/D ≤ 2 and each layer at least as stiff as the equivalent modulus below it. For thick layers the formula rises above the modulus of the layer itself; such a result is refused. As with odemark, several layers can overstate the modulus against layered\_elastic.

**Infinite beam on an elastic foundation (Winkler, Zimmermann)**

- Formula: k = c/a; k = C·b·l/a; Λ = ⁴√(4·E·I/k); ξ = \|(x − X)/Λ\|; η = e^(−ξ)·(cos ξ + sin ξ); μ = e^(−ξ)·(cos ξ − sin ξ); F = Σ\_i Q·D\_r·η; w = F/(2·k·Λ); u = max(−w, 0); M = Σ\_i Q·D\_r·Λ·μ/4; M\_h = max(−M, 0); σ = M/W; S = k·a·w; q = S·D\_b/(D\_r·b·l). The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels. The track modulus is k as given, or it follows from the stiffness c of one support or from the bedding modulus C. Symbols: c in N/m: stiffness of one support of one rail; a in m: sleeper spacing; k in N/m²: track modulus for one rail, from the stiffness of a support; C in N/m³: bedding modulus under the sleeper; b in m: width of the loaded area, along the track; l in m: length of the loaded area, across the track; E in Pa: modulus of elasticity of the rail; I in m⁴: second moment of area of the rail; Λ in m: characteristic length of the rail on its support; x in m: place along the rail; X in m: position of the wheel; ξ: distance from a wheel, in characteristic lengths; η: share of a wheel in the deflection, by its distance; μ: share of a wheel in the bending moment, by its distance; Q in N: load of the wheel; D\_r: dynamic factor for the rail and the sleeper; F in N: loads of the wheels, weighted by their shares; w in m: deflection of the rail; u in m: uplift of the rail; M in N·m: bending moment of the rail; M\_h in N·m: bending moment with tension in the rail head; W in m³: section modulus; σ in Pa: bending stress in the rail; S in N: load of a sleeper from one rail; D\_b: dynamic factor for the pressure on the ballast; q in Pa: pressure between the sleeper and the ballast.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, sections 5.2, 5.3 and 5.8.2 (eq. 5.10, 5.17 to 5.28, 5.43, 5.76, 5.80), which names Winkler and Zimmermann; the same beam in D. Li et al. (2016), Railway Geotechnics, eq. (4.1) to (4.10)
- Valid for: Linear and evenly spread support, sleeper spacing up to 1.0·Λ (the program's own bound). Shear deformation, the track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the sum; the report gives the greatest uplift.

**Dynamic factor given by the user**

- Formula: The factors are used as given, without unit.
- Source: The user's input
- Valid for: Factors from 1 to 5.

**Spread of the load through the ballast at a constant angle**

- Formula: S\_f = S·D\_f/D\_r; B = min(b + 2·h·tan θ, a); L = l + 2·h·tan θ; p = S\_f/(B·L); p = 2·S\_f/(B·(s + L)). The last formula holds where L exceeds the distance s of the rails. Symbols: S in N: load of the sleeper from one rail; D\_f: dynamic factor for the pressure under the ballast; D\_r: dynamic factor for the rail and the sleeper; S\_f in N: load of the sleeper for the pressure under the ballast; b in m: width of the loaded area, along the track; h in m: thickness of the ballast under the sleeper; θ in rad: angle of the spread, from the vertical; a in m: sleeper spacing; B in m: width of the spread area along the track, at most the sleeper spacing; l in m: length of the loaded area, across the track; L in m: length of the spread area across the track; p in Pa: pressure under the ballast, the areas of the two rails apart; s in m: distance between the middles of the two rails.
- Source: B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted Track, section 2.5.3, for tan θ = 1/2 and one sleeper. Any other angle and the overlap of the areas follow here from equilibrium
- Valid for: Average pressure on the spread area, not its peak. θ from 14° to 45°: sources differ widely, from 14° to 20° by the kind of ballast (J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, section 2.4.4) over 26.6° (Indraratna et al.) to 45° (R. Menius and V. Matthews (2017), Bahnbau und Bahninfrastruktur, fig. 10.1, in the ground). Where the areas of neighbouring sleepers would overlap, the neighbours are taken as fully loaded.

**Thermal force of a fully restrained rail**

- Formula: N = E·A·max(α·(T\_n − T\_min), 0); N = E·A·max(α·(T\_max − T\_n), 0); σ = N/A. Symbols: E in Pa: modulus of elasticity of the rail; A in m²: cross-section of the rail; α in 1/K: thermal expansion of the rail; T\_n in °C: neutral temperature; T\_min in °C: lowest rail temperature; N in N: tensile thermal force at the lowest rail temperature; T\_max in °C: highest rail temperature; σ in Pa: thermal stress.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.55); A. Lau, Railway Engineering Compendium, chapter 11, eq. (11.3), railwayengineering.no
- Valid for: Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.

**Neutral temperature from the extension of a freed rail**

- Formula: T\_n = T\_r + ΔL/(L\_f·α). Symbols: T\_r in °C: rail temperature during the work; ΔL in m: extension by the tensors; L\_f in m: freed length; α in 1/K: thermal expansion of the rail; T\_n in °C: neutral temperature after tensioning.
- Source: SŽ S3/2 (2024), Bezstyková kolej, annex L; A. Lau, Railway Engineering Compendium, chapter 11, railwayengineering.no
- Valid for: The rail lies free of friction over the whole length L\_f and is fixed at both ends of it. The result must lie between −20 °C and 60 °C.

**Constant longitudinal resistance (rigid-plastic)**

- Formula: L = N/r; u = L·N/(2·E·A); g = 2·u. Symbols: N in N: thermal force; r in N/m: longitudinal resistance for one rail; L in m: breathing length with constant resistance; E in Pa: modulus of elasticity of the rail; A in m²: cross-section of the rail; u in m: movement of a free end with constant resistance; g in m: gap after a rail break.
- Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.56) to (7.59) and fig. 7.23. The gap as twice the movement of an end: J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, section 2.2.2; G. Samavedam et al. (1997), Investigation on CWR longitudinal restraint behavior in winter rail break and summer destressing operations, DOT/FRA/ORD-97/01
- Valid for: Quasi-static, one temperature along the rail, the same resistance on both sides, no resistance of a joint. The rail must be at least twice as long as the breathing length.

## Not covered

Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are the right ones.
