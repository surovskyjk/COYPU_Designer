# Design review: Example line

> **These results must be checked by a qualified person before they are used. The program does not replace the judgement of an engineer or the standards that apply to the project.**

**NOT PASSED: at least one limit is not kept.** Limits kept: 2 of 3. Elements: 3.

| | |
|---|---|
| Project | `5f0c1d2e3b4a49788796a5b4c3d2e1f0`, revision 7 |
| Calculated with | COYPU Designer 0.1.0 |
| Fingerprint of the input | `4c2abbfde54f78b90e3878c402c121f8e93d15bb5455dd49bb976cabb5610ba7` |

## Weak subgrade, exact method

Element `1c2d3e4f5a6b47889900aabbccddeeff` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 2000 m to 2100 m. **NOT PASSED: at least one limit is not kept.**

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---:|---:|---:|---|---|
| Equivalent deformation modulus on top of Sub-ballast | 24.89 MPa | ≥ 40 MPa | 160.7 % | **NOT PASSED** | Example value, not from a standard |

### Substructure layers

Methods: Exact linear-elastic solution of the layered half-space (Burmister's problem).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Equivalent deformation modulus on top of Sub-ballast | 24.89 MPa |  | see above |

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

## The same element further on, without limits

Element `1c2d3e4f5a6b47889900aabbccddeeff` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 2100 m to 2250 m. **Not checked: no limits are given.**

No limits are given for this element.

### Substructure layers

Methods: Arctangent formula for two layers, applied from the bottom up (Ivanov).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Equivalent deformation modulus on top of Treated soil | 37.31 MPa |  | none given |
| Equivalent deformation modulus on top of Sub-ballast | 57.73 MPa |  | none given |

For comparison, the exact elastic solution (layered\_elastic, Poisson's ratio 0.35) gives treated\_soil: 35.6 MPa (-5 %); sub\_ballast: 52.1 MPa (-10 %).

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

## Siding, rail tensioned at 10 °C

Element `77e6d5c4b3a2491887f6e5d4c3b2a190` on alignment `0a1b2c3d4e5f40718293a4b5c6d7e8f9`, station 0 m to 480 m. **All given limits are kept.**

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---:|---:|---:|---|---|
| Bending stress in the rail foot | 80.27 MPa | ≤ 150 MPa | 53.6 % | passed | Example value, not from a standard |
| Greatest compressive thermal force in one rail | 718.2 kN | ≤ 900 kN | 79.8 % | passed | Example value, not from a standard |

### Rail, sleeper and ballast

Methods: Infinite beam on an elastic foundation (Winkler, Zimmermann); Dynamic factor given by the user; Spread of the load through the ballast at a constant angle.

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Greatest deflection of the rail | 2.286 mm | 0.14 m | none given |
| Greatest uplift of the rail beside the wheels | 0.09846 mm | 4.43 m | none given |
| Greatest bending moment with tension in the rail foot | 29.70 kN·m | 0.00 m | none given |
| Greatest bending moment with tension in the rail head | 8.929 kN·m | 0.90 m | none given |
| Bending stress in the rail foot | 80.27 MPa | 0.00 m | see above |
| Bending stress in the rail head | 90.00 MPa |  | none given |
| Greatest load of a sleeper from one rail | 60.80 kN | 0.14 m | none given |
| Pressure between the sleeper and the ballast | 198.1 kPa |  | none given |
| Vertical pressure under the ballast | 60.98 kPa |  | none given |
| Characteristic length of the rail on its support | 0.8683 m |  | none given |
| Track modulus for one rail | 44.33 MN/m² |  | none given |
| Dynamic factor for rail and sleeper | 1.500 |  | none given |
| Dynamic factor for the ballast | 1.300 |  | none given |

The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at a spacing of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; here the spacing is 0.69.

The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and the contact of wheel and rail are not added.

### Continuous welded rail

Methods: Thermal force of a fully restrained rail; Neutral temperature from the extension of a freed rail; Constant longitudinal resistance (rigid-plastic).

| Result | Value | Place along the rail | Limit |
|---|---:|---:|---|
| Neutral temperature | 20.87 °C |  | none given |
| Greatest tensile thermal force in one rail | 933.7 kN |  | none given |
| Greatest compressive thermal force in one rail | 718.2 kN |  | see above |
| Greatest tensile thermal stress | 122.8 MPa |  | none given |
| Greatest compressive thermal stress | 94.50 MPa |  | none given |
| Breathing length at a free end | 133.4 m |  | none given |
| Greatest movement of a free end | 39.01 mm |  | none given |
| Gap after a rail break at the lowest temperature | 78.03 mm |  | none given |

The compressive force says nothing about buckling: the lateral stability of the track is not calculated.

The rail is shorter than four breathing lengths, so the gap after a break is at most the one given.

## Methods

**Exact linear-elastic solution of the layered half-space (Burmister's problem)**

- Formula: E\_e = 2(1−ν²)·p·a / w, where w is the settlement under the centre of a uniform load p on a circle of radius a, from the Hankel transform of the equations of elasticity with full bond between the layers. Units: E, p in Pa; a, w in m; ν without unit.
- Source: D. M. Burmister (1943), The theory of stresses and displacements in layered systems and applications to the design of airport runways, Proceedings of the Highway Research Board 23
- Valid for: Linear elasticity, one Poisson's ratio for all layers, bonded layers of unlimited width. Layers may be softer or stiffer than those below.

**Arctangent formula for two layers, applied from the bottom up (Ivanov)**

- Formula: n = (E1/E0)^(1/2.5); E\_e = E0 / \[1 − (2/π)·(1 − n^(−3.5))·arctan(n·h/D)\]. Units: E in Pa; h and the plate diameter D in m; n without unit.
- Source: N. N. Ivanov (1943), as used by the DORNII method; described in J. Mandula (2010), Contribution to modelling of sleeper bed, CETRA 2010, and O. Plášek, P. Frantík and N. Svobodová (2020), Track bed design and evaluation methods, CETRA 2020
- Valid for: Two-layer steps with h/D ≤ 2 and each layer at least as stiff as the equivalent modulus below it. For thick layers the formula rises above the modulus of the layer itself; such a result is refused. As with odemark, several layers overstate the modulus against layered\_elastic.

**Infinite beam on an elastic foundation (Winkler, Zimmermann)**

- Formula: Λ = (4EI/k)^(1/4); with ξ = \|x\|/Λ, η = e^(−ξ)(cos ξ + sin ξ) and μ = e^(−ξ)(cos ξ − sin ξ), summed over the wheels Q: deflection w = Σ Q·η/(2kΛ), bending moment M = Σ Q·Λ·μ/4, sleeper load per rail S = k·a·w, rail stress σ = M/W, contact pressure S/(b·l). The track modulus is k as given, or c/a from the stiffness c of one support, or C·b·l/a from the bedding modulus C. Units: E in Pa; I in m⁴; W in m³; k in N/m²; c in N/m; C in N/m³; Q, S in N; M in N·m; Λ, a, b, l, x, w in m.
- Source: E. Winkler (1867), Die Lehre von der Elasticität und Festigkeit; H. Zimmermann (1888), Die Berechnung des Eisenbahn-Oberbaues; M. Hetényi (1946), Beams on elastic foundation
- Valid for: Linear and evenly spread support, sleeper spacing up to 1.0·Λ. Shear deformation, the track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the sum; the report gives the greatest uplift.

**Dynamic factor given by the user**

- Formula: The factors are used as given, without unit.
- Source: The user's input
- Valid for: Factors from 1 to 5.

**Spread of the load through the ballast at a constant angle**

- Formula: p = S / (B·L) with B = min(b + 2h·tan θ, a) and L = l + 2h·tan θ; where L exceeds the distance s of the rails, the two areas overlap and p = 2S / (B·(s + L)). Units: S in N; b, l, h, a, s in m; θ measured from the vertical; p in Pa.
- Source: N. F. Doyle (1980), Railway track design: a review of current practice, Bureau of Transport Economics, Occasional Paper 35, chapter 5 (load spread 1:1 and 2:1)
- Valid for: Average pressure on the spread area, not its peak. θ from 20° to 45°, ballast from 0.1 m to 1 m. Where the areas of neighbouring sleepers would overlap, the neighbours are taken as fully loaded.

**Thermal force of a fully restrained rail**

- Formula: N = E·A·α·\|T\_n − T\|, σ = N/A: tension below the neutral temperature T\_n, compression above it. Units: E, σ in Pa; A in m²; α in 1/K; T in °C; N in N.
- Source: Hooke's law with thermal strain; for rails for example A. D. Kerr (1978), Analysis of thermal track buckling in the lateral plane, Acta Mechanica 30; Railway Engineering Compendium, chapter 11, railwayengineering.no
- Valid for: Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.

**Neutral temperature from the extension of a freed rail**

- Formula: T\_n = T\_r + ΔL/(α·L), for a freed length L at the rail temperature T\_r that is extended by ΔL. Units: T in °C; L, ΔL in m; α in 1/K.
- Source: Free thermal expansion; Railway Engineering Compendium, chapter 11, railwayengineering.no
- Valid for: The rail lies free of friction over the whole length L and is fixed at both ends of it. The result must lie between −20 °C and 60 °C.

**Constant longitudinal resistance (rigid-plastic)**

- Formula: Breathing length L = N/r; movement of a free end u = N²/(2·E·A·r); gap after a break g = N²/(E·A·r), which is twice u. Units: N in N; r in N/m; E in Pa; A in m²; L, u, g in m.
- Source: Equilibrium of the rail with a constant resistance r; for the gap: U.S. Federal Railroad Administration (1997), Investigation on CWR longitudinal restraint behavior in winter rail break and summer destressing operations, DOT/FRA/ORD-97/01
- Valid for: Quasi-static, one temperature along the rail, the same resistance on both sides, no resistance of a joint. The rail must be at least twice as long as the breathing length.

## Not covered

Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are the right ones.
