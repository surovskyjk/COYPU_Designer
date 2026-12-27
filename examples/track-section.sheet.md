# Calculation sheet: Example line

**These results must be checked by a qualified person before they are used. The program does not replace the judgement of an engineer or the standards that apply to the project.**

Calculation 6f1d8c52-0b7e-4c1a-9a53-2f4e8d7c6b5a

Saved as track-section.coypud, SHA-256 4f1e02f187e672599b3a42913f1081aac04833b52a358f208f0f4d401976ec1a

Project 5f0c1d2e3b4a49788796a5b4c3d2e1f0, revision 7

Made from track-section.input.json, SHA-256 6688e973fc18749c43c53f6da2f6a4aad056a7a88dc1fd9f2477ac540f1a234b

Calculated with COYPU Designer 0.1.0

Every formula stands here as the program calculates it: the function and what is shown are made of the same text. Shown values are rounded; the calculation uses all their digits.

## Track 1, open line

Element 9b2f6c1e8d7a4b3c9e0f1a2b3c4d5e6f on alignment 0a1b2c3d4e5f40718293a4b5c6d7e8f9, station 1200 m to 1450 m

| Result | Value | Limit | Used | Outcome | Source of the limit |
|---|---|---|---|---|---|
| Equivalent deformation modulus on top of Sub-ballast | 90.18 MPa | ≥ 80 MPa | 88.8 % | kept | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.7, ground called good |
| Bending stress in the rail foot | 106.4 MPa | ≤ 220 MPa | 48.4 % | kept | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.3, repeated loading, steel of 900 N/mm² |
| Pressure between the sleeper and the ballast | 263.9 kPa | ≤ 300 kPa | 88.0 % | kept | C. Esveld, Modern Railway Track, digital edition 4.1, exercise 5.9.4 |
| Vertical pressure under the ballast | 113.7 kPa | ≤ 89 kPa | 127.8 % | NOT KEPT | C. Esveld, Modern Railway Track, digital edition 4.1, table 5.7, for a modulus of 80 N/mm² and 2 million cycles |
| Gap after a rail break at the lowest temperature | 60.22 mm | ≤ 19 mm | 317.0 % | NOT KEPT | J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, section 2.2.2, joint gap |

Bending stress in the rail foot: Bending alone; the source has already taken off thermal and residual stress

### Substructure layers

#### Results

| Result | Symbol | Value |
|---|---|---|
| Equivalent deformation modulus on top of Sub-ballast | $E_{\mathrm{e}, 1}$ | $90.18\,\mathrm{MPa}$ |
| Equivalent deformation modulus on top of Ballast | $E_{\mathrm{e}, 2}$ | $176.8\,\mathrm{MPa}$ |

#### Given values

| Symbol | Meaning | Value |
|---|---|---|
| $D$ | Diameter of the load plate | $0.3\,\mathrm{m}$ |
| $f$ | Correction factor | $0.9$ |
| $\nu $ | Poisson's ratio of all layers | $0.35$ |
| $z$ | Depth of the surface | $0\,\mathrm{m}$ |
| $E_{\mathrm{s}}$ | Modulus of the subgrade | $70\,\mathrm{MPa}$ |
| $h_{1}$ | Thickness of the layer – Layer 1 from below: Sub-ballast | $0.15\,\mathrm{m}$ |
| $E_{1}$ | Modulus of the layer – Layer 1 from below: Sub-ballast | $140\,\mathrm{MPa}$ |
| $h_{2}$ | Thickness of the layer – Layer 2 from below: Ballast | $0.3\,\mathrm{m}$ |
| $E_{2}$ | Modulus of the layer – Layer 2 from below: Ballast | $280\,\mathrm{MPa}$ |

#### Steps

1\. Radius of the load plate

$$
\begin{aligned}
r &= \frac{D}{2} \\
 &= \frac{0.3\,\mathrm{m}}{2} \\
 &= 0.15\,\mathrm{m}
\end{aligned}
$$

2\. Settlement of the whole half-space

$$
\begin{aligned}
s_{0} &= \left(1 + \nu \right)\,\left(\frac{1}{\sqrt{1 + \frac{{z}^{2}}{{r}^{2}}}} + \frac{1 - 2\,\nu }{\sqrt{1 + \frac{{z}^{2}}{{r}^{2}}} + \frac{z}{r}}\right) \\
 &= \left(1 + 0.35\right)\,\left(\frac{1}{\sqrt{1 + \frac{{\left(0\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}}} + \frac{1 - 2 \cdot 0.35}{\sqrt{1 + \frac{{\left(0\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}} + \frac{0\,\mathrm{m}}{0.15\,\mathrm{m}}}\right) \\
 &= 1.755
\end{aligned}
$$

3\. Equivalent thickness of the layer, in the material below it – Layer 1 from below: Sub-ballast

$$
\begin{aligned}
h_{\mathrm{e}, 1} &= h_{1}\,f\,\sqrt[3]{\frac{E_{1}}{E_{\mathrm{s}}}} \\
 &= 0.15\,\mathrm{m} \cdot 0.9\,\sqrt[3]{\frac{140\,\mathrm{MPa}}{70\,\mathrm{MPa}}} \\
 &= 0.1701\,\mathrm{m}
\end{aligned}
$$

4\. Settlement below the thickness of the layer – Layer 1 from below: Sub-ballast

$$
\begin{aligned}
s_{\mathrm{h}, 1} &= \left(1 + \nu \right)\,\left(\frac{1}{\sqrt{1 + \frac{{h_{1}}^{2}}{{r}^{2}}}} + \frac{1 - 2\,\nu }{\sqrt{1 + \frac{{h_{1}}^{2}}{{r}^{2}}} + \frac{h_{1}}{r}}\right) \\
 &= \left(1 + 0.35\right)\,\left(\frac{1}{\sqrt{1 + \frac{{\left(0.15\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}}} + \frac{1 - 2 \cdot 0.35}{\sqrt{1 + \frac{{\left(0.15\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}} + \frac{0.15\,\mathrm{m}}{0.15\,\mathrm{m}}}\right) \\
 &= 1.122
\end{aligned}
$$

5\. Settlement below the equivalent thickness – Layer 1 from below: Sub-ballast

$$
\begin{aligned}
s_{\mathrm{e}, 1} &= \left(1 + \nu \right)\,\left(\frac{1}{\sqrt{1 + \frac{{h_{\mathrm{e}, 1}}^{2}}{{r}^{2}}}} + \frac{1 - 2\,\nu }{\sqrt{1 + \frac{{h_{\mathrm{e}, 1}}^{2}}{{r}^{2}}} + \frac{h_{\mathrm{e}, 1}}{r}}\right) \\
 &= \left(1 + 0.35\right)\,\left(\frac{1}{\sqrt{1 + \frac{{\left(0.1701\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}}} + \frac{1 - 2 \cdot 0.35}{\sqrt{1 + \frac{{\left(0.1701\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}} + \frac{0.1701\,\mathrm{m}}{0.15\,\mathrm{m}}}\right) \\
 &= 1.046
\end{aligned}
$$

6\. Equivalent modulus on top of the layer – Layer 1 from below: Sub-ballast

$$
\begin{aligned}
E_{\mathrm{e}, 1} &= \frac{E_{\mathrm{s}}\,s_{0}}{\frac{\left(s_{0} - s_{\mathrm{h}, 1}\right)\,E_{\mathrm{s}}}{E_{1}} + s_{\mathrm{e}, 1}} \\
 &= \frac{70\,\mathrm{MPa} \cdot 1.755}{\frac{\left(1.755 - 1.122\right) \cdot 70\,\mathrm{MPa}}{140\,\mathrm{MPa}} + 1.046} \\
 &= 90.18\,\mathrm{MPa}
\end{aligned}
$$

7\. Equivalent thickness of the layer, in the material below it – Layer 2 from below: Ballast

$$
\begin{aligned}
h_{\mathrm{e}, 2} &= h_{2}\,f\,\sqrt[3]{\frac{E_{2}}{E_{\mathrm{e}, 1}}} \\
 &= 0.3\,\mathrm{m} \cdot 0.9\,\sqrt[3]{\frac{280\,\mathrm{MPa}}{90.18\,\mathrm{MPa}}} \\
 &= 0.3939\,\mathrm{m}
\end{aligned}
$$

8\. Settlement below the thickness of the layer – Layer 2 from below: Ballast

$$
\begin{aligned}
s_{\mathrm{h}, 2} &= \left(1 + \nu \right)\,\left(\frac{1}{\sqrt{1 + \frac{{h_{2}}^{2}}{{r}^{2}}}} + \frac{1 - 2\,\nu }{\sqrt{1 + \frac{{h_{2}}^{2}}{{r}^{2}}} + \frac{h_{2}}{r}}\right) \\
 &= \left(1 + 0.35\right)\,\left(\frac{1}{\sqrt{1 + \frac{{\left(0.3\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}}} + \frac{1 - 2 \cdot 0.35}{\sqrt{1 + \frac{{\left(0.3\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}} + \frac{0.3\,\mathrm{m}}{0.15\,\mathrm{m}}}\right) \\
 &= 0.6993
\end{aligned}
$$

9\. Settlement below the equivalent thickness – Layer 2 from below: Ballast

$$
\begin{aligned}
s_{\mathrm{e}, 2} &= \left(1 + \nu \right)\,\left(\frac{1}{\sqrt{1 + \frac{{h_{\mathrm{e}, 2}}^{2}}{{r}^{2}}}} + \frac{1 - 2\,\nu }{\sqrt{1 + \frac{{h_{\mathrm{e}, 2}}^{2}}{{r}^{2}}} + \frac{h_{\mathrm{e}, 2}}{r}}\right) \\
 &= \left(1 + 0.35\right)\,\left(\frac{1}{\sqrt{1 + \frac{{\left(0.3939\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}}} + \frac{1 - 2 \cdot 0.35}{\sqrt{1 + \frac{{\left(0.3939\,\mathrm{m}\right)}^{2}}{{\left(0.15\,\mathrm{m}\right)}^{2}}} + \frac{0.3939\,\mathrm{m}}{0.15\,\mathrm{m}}}\right) \\
 &= 0.5549
\end{aligned}
$$

10\. Equivalent modulus on top of the layer – Layer 2 from below: Ballast

$$
\begin{aligned}
E_{\mathrm{e}, 2} &= \frac{E_{\mathrm{e}, 1}\,s_{0}}{\frac{\left(s_{0} - s_{\mathrm{h}, 2}\right)\,E_{\mathrm{e}, 1}}{E_{2}} + s_{\mathrm{e}, 2}} \\
 &= \frac{90.18\,\mathrm{MPa} \cdot 1.755}{\frac{\left(1.755 - 0.6993\right) \cdot 90.18\,\mathrm{MPa}}{280\,\mathrm{MPa}} + 0.5549} \\
 &= 176.8\,\mathrm{MPa}
\end{aligned}
$$

Each formula was worked out once more from the text that is shown here. All numbers came out the same to the last bit.

For comparison, the exact elastic solution (layered\_elastic, Poisson's ratio 0.35) gives sub\_ballast: 93.1 MPa (+3 %); ballast: 172.7 MPa (-2 %).

The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on site. Frost, water and settlement over time are not covered.

#### Methods

**Method of equivalent thickness (Odemark, with Boussinesq's settlements)**

s\_0, s\_h and s\_e are the settlement s below the depths 0, h and h\_e.

Source: Equivalent thickness: C. Esveld, Modern Railway Track, digital edition 4.1, eq. (5.84), with f = 0.9; B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted Track, eq. (2.31), without a factor. The step from the thickness to the modulus is derived here from the settlement of a half-space (docs/verification.md)

Valid for: Linear elasticity, one Poisson's ratio for all layers, bonded layers. Refused where a layer is softer than the equivalent modulus below it. An approximation that takes everything below a layer as one homogeneous half-space: several layers can overstate the modulus against layered\_elastic.

### Rail, sleeper and ballast

#### Results

| Result | Symbol | Value |
|---|---|---|
| Greatest deflection of the rail | $w$ | $2.058\,\mathrm{mm}$ |
| Greatest uplift of the rail beside the wheels | $u$ | $0.08894\,\mathrm{mm}$ |
| Greatest bending moment with tension in the rail foot | $M_{\mathrm{f}}$ | $33.30\,\mathrm{kN\cdot m}$ |
| Greatest bending moment with tension in the rail head | $M_{\mathrm{h}}$ | $14.39\,\mathrm{kN\cdot m}$ |
| Bending stress in the rail foot | $\sigma _{\mathrm{f}}$ | $106.4\,\mathrm{MPa}$ |
| Bending stress in the rail head | $\sigma _{\mathrm{h}}$ | $119.4\,\mathrm{MPa}$ |
| Greatest load of a sleeper from one rail | $S$ | $65.02\,\mathrm{kN}$ |
| Pressure between the sleeper and the ballast | $q$ | $263.9\,\mathrm{kPa}$ |
| Vertical pressure under the ballast | $p$ | $113.7\,\mathrm{kPa}$ |
| Characteristic length of the rail on its support | $\Lambda $ | $0.7822\,\mathrm{m}$ |
| Track modulus for one rail | $k$ | $52.65\,\mathrm{MN/m^{2}}$ |
| Dynamic factor for rail and sleeper | $D_{\mathrm{r}}$ | $1.771$ |
| Dynamic factor for the pressure on the ballast | $D_{\mathrm{b}}$ | $1.514$ |
| Dynamic factor for the pressure under the ballast | $D_{\mathrm{f}}$ | $1.257$ |

#### Given values

| Symbol | Meaning | Value |
|---|---|---|
| $V$ | Speed | $100\,\mathrm{km/h}$ |
| $\varphi $ | Condition of the track | $0.2$ |
| $t_{\mathrm{r}}$ | Statistical certainty | $3$ |
| $t_{\mathrm{b}}$ | Statistical certainty | $2$ |
| $t_{\mathrm{f}}$ | Statistical certainty | $1$ |
| $a$ | Sleeper spacing | $0.6\,\mathrm{m}$ |
| $b$ | Width of the loaded area, along the track | $0.2885\,\mathrm{m}$ |
| $l$ | Length of the loaded area, across the track | $0.73\,\mathrm{m}$ |
| $C$ | Bedding modulus under the sleeper | $150\,\mathrm{MN/m^{3}}$ |
| $E$ | Modulus of elasticity of the rail | $210\,\mathrm{GPa}$ |
| $I$ | Second moment of area of the rail | $2346\,\mathrm{cm^{4}}$ |
| $W_{\mathrm{f}}$ | Section modulus of the rail foot | $313\,\mathrm{cm^{3}}$ |
| $W_{\mathrm{h}}$ | Section modulus of the rail head | $279\,\mathrm{cm^{3}}$ |
| $s$ | Distance between the middles of the two rails | $1.5\,\mathrm{m}$ |
| $h$ | Thickness of the ballast under the sleeper | $0.3\,\mathrm{m}$ |
| $z$ | Distance of the area's middle, across the track | $0\,\mathrm{m}$ |

#### Steps

1\. Dynamic factor for the rail and the sleeper

$$
\begin{aligned}
D_{\mathrm{r}} &= 1 + t_{\mathrm{r}}\,\varphi \,\left(1 + \frac{\max \left(V - 60, 0\right)}{140}\right) \\
 &= 1 + 3 \cdot 0.2\,\left(1 + \frac{\max \left(100 - 60, 0\right)}{140}\right) \\
 &= 1.771
\end{aligned}
$$

2\. Dynamic factor for the pressure on the ballast

$$
\begin{aligned}
D_{\mathrm{b}} &= 1 + t_{\mathrm{b}}\,\varphi \,\left(1 + \frac{\max \left(V - 60, 0\right)}{140}\right) \\
 &= 1 + 2 \cdot 0.2\,\left(1 + \frac{\max \left(100 - 60, 0\right)}{140}\right) \\
 &= 1.514
\end{aligned}
$$

3\. Dynamic factor for the pressure under the ballast

$$
\begin{aligned}
D_{\mathrm{f}} &= 1 + t_{\mathrm{f}}\,\varphi \,\left(1 + \frac{\max \left(V - 60, 0\right)}{140}\right) \\
 &= 1 + 1 \cdot 0.2\,\left(1 + \frac{\max \left(100 - 60, 0\right)}{140}\right) \\
 &= 1.257
\end{aligned}
$$

4\. Track modulus for one rail, from the bedding modulus

$$
\begin{aligned}
k &= \frac{C\,b\,l}{a} \\
 &= \frac{150\,\mathrm{MN/m^{3}} \cdot 0.2885\,\mathrm{m} \cdot 0.73\,\mathrm{m}}{0.6\,\mathrm{m}} \\
 &= 52.65\,\mathrm{MN/m^{2}}
\end{aligned}
$$

5\. Characteristic length of the rail on its support

$$
\begin{aligned}
\Lambda  &= \sqrt[4]{\frac{4\,E\,I}{k}} \\
 &= \sqrt[4]{\frac{4 \cdot 210\,\mathrm{GPa} \cdot 2346\,\mathrm{cm^{4}}}{52.65\,\mathrm{MN/m^{2}}}} \\
 &= 0.7822\,\mathrm{m}
\end{aligned}
$$

6\. Place of the greatest deflection

$$
\begin{aligned}
x_{\mathrm{w}} &= -1.823\,\mathrm{mm}
\end{aligned}
$$

The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels.

7\. Loads of the wheels, weighted by their shares

$$
\begin{aligned}
F &= \sum_{i} F_{i} \\
 &= 169.5\,\mathrm{kN}
\end{aligned}
$$

- Load of the wheel: $Q_{i}$
- Position of the wheel: $X_{i}$
- Distance from a wheel, in characteristic lengths: $\xi _{i} = \left|\frac{x_{\mathrm{w}} - X_{i}}{\Lambda }\right|$
- Share of a wheel in the deflection, by its distance: $\eta _{i} = {\mathrm{e}}^{-\xi _{i}}\,\left(\cos \xi _{i} + \sin \xi _{i}\right)$
- Load of a wheel, weighted by its share in the deflection: $F_{i} = Q_{i}\,D_{\mathrm{r}}\,\eta _{i}$

| $i$ | $Q_{i}$ | $X_{i}$ | $\xi _{i}$ | $\eta _{i}$ | $F_{i}$ |
|---|---|---|---|---|---|
| $1$ | $100\,\mathrm{kN}$ | $0\,\mathrm{m}$ | $0.002330$ | $1.000$ | $177.1\,\mathrm{kN}$ |
| $2$ | $100\,\mathrm{kN}$ | $2.5\,\mathrm{m}$ | $3.199$ | $-0.04308$ | $-7.631\,\mathrm{kN}$ |

8\. Deflection of the rail

$$
\begin{aligned}
w &= \frac{F}{2\,k\,\Lambda } \\
 &= \frac{169.5\,\mathrm{kN}}{2 \cdot 52.65\,\mathrm{MN/m^{2}} \cdot 0.7822\,\mathrm{m}} \\
 &= 2.058\,\mathrm{mm}
\end{aligned}
$$

9\. Place of the greatest uplift

$$
\begin{aligned}
x_{\mathrm{u}} &= -2.459\,\mathrm{m}
\end{aligned}
$$

The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels.

10\. Loads of the wheels, weighted by their shares

$$
\begin{aligned}
F &= \sum_{i} F_{i} \\
 &= -7.325\,\mathrm{kN}
\end{aligned}
$$

- Load of the wheel: $Q_{i}$
- Position of the wheel: $X_{i}$
- Distance from a wheel, in characteristic lengths: $\xi _{i} = \left|\frac{x_{\mathrm{u}} - X_{i}}{\Lambda }\right|$
- Share of a wheel in the deflection, by its distance: $\eta _{i} = {\mathrm{e}}^{-\xi _{i}}\,\left(\cos \xi _{i} + \sin \xi _{i}\right)$
- Load of a wheel, weighted by its share in the deflection: $F_{i} = Q_{i}\,D_{\mathrm{r}}\,\eta _{i}$

| $i$ | $Q_{i}$ | $X_{i}$ | $\xi _{i}$ | $\eta _{i}$ | $F_{i}$ |
|---|---|---|---|---|---|
| $1$ | $100\,\mathrm{kN}$ | $0\,\mathrm{m}$ | $3.144$ | $-0.04321$ | $-7.655\,\mathrm{kN}$ |
| $2$ | $100\,\mathrm{kN}$ | $2.5\,\mathrm{m}$ | $6.340$ | $0.001862$ | $0.3298\,\mathrm{kN}$ |

11\. Deflection at that place, negative where the rail rises

$$
\begin{aligned}
w_{\mathrm{u}} &= \frac{F}{2\,k\,\Lambda } \\
 &= \frac{-7.325\,\mathrm{kN}}{2 \cdot 52.65\,\mathrm{MN/m^{2}} \cdot 0.7822\,\mathrm{m}} \\
 &= -0.08894\,\mathrm{mm}
\end{aligned}
$$

12\. Uplift of the rail

$$
\begin{aligned}
u &= \max \left(-w_{\mathrm{u}}, 0\right) \\
 &= \max \left(-\left(-0.08894\,\mathrm{mm}\right), 0\right) \\
 &= 0.08894\,\mathrm{mm}
\end{aligned}
$$

13\. Place of the greatest moment with tension in the foot

$$
\begin{aligned}
x_{\mathrm{f}} &= 0\,\mathrm{m}
\end{aligned}
$$

The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels.

14\. Greatest bending moment with tension in the foot

$$
\begin{aligned}
M_{\mathrm{f}} &= \sum_{i} M_{i} \\
 &= 33.30\,\mathrm{kN\cdot m}
\end{aligned}
$$

- Load of the wheel: $Q_{i}$
- Position of the wheel: $X_{i}$
- Distance from a wheel, in characteristic lengths: $\xi _{i} = \left|\frac{x_{\mathrm{f}} - X_{i}}{\Lambda }\right|$
- Share of a wheel in the bending moment, by its distance: $\mu _{i} = {\mathrm{e}}^{-\xi _{i}}\,\left(\cos \xi _{i} - \sin \xi _{i}\right)$
- Part of a wheel in the bending moment: $M_{i} = \frac{Q_{i}\,D_{\mathrm{r}}\,\Lambda \,\mu _{i}}{4}$

| $i$ | $Q_{i}$ | $X_{i}$ | $\xi _{i}$ | $\mu _{i}$ | $M_{i}$ |
|---|---|---|---|---|---|
| $1$ | $100\,\mathrm{kN}$ | $0\,\mathrm{m}$ | $0$ | $1$ | $34.64\,\mathrm{kN\cdot m}$ |
| $2$ | $100\,\mathrm{kN}$ | $2.5\,\mathrm{m}$ | $3.196$ | $-0.03862$ | $-1.338\,\mathrm{kN\cdot m}$ |

15\. Place of the greatest moment with tension in the head

$$
\begin{aligned}
x_{\mathrm{h}} &= 1.25\,\mathrm{m}
\end{aligned}
$$

The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels.

16\. Bending moment at that place, negative with tension in the head

$$
\begin{aligned}
M_{\mathrm{x}} &= \sum_{i} M_{i} \\
 &= -14.39\,\mathrm{kN\cdot m}
\end{aligned}
$$

- Load of the wheel: $Q_{i}$
- Position of the wheel: $X_{i}$
- Distance from a wheel, in characteristic lengths: $\xi _{i} = \left|\frac{x_{\mathrm{h}} - X_{i}}{\Lambda }\right|$
- Share of a wheel in the bending moment, by its distance: $\mu _{i} = {\mathrm{e}}^{-\xi _{i}}\,\left(\cos \xi _{i} - \sin \xi _{i}\right)$
- Part of a wheel in the bending moment: $M_{i} = \frac{Q_{i}\,D_{\mathrm{r}}\,\Lambda \,\mu _{i}}{4}$

| $i$ | $Q_{i}$ | $X_{i}$ | $\xi _{i}$ | $\mu _{i}$ | $M_{i}$ |
|---|---|---|---|---|---|
| $1$ | $100\,\mathrm{kN}$ | $0\,\mathrm{m}$ | $1.598$ | $-0.2077$ | $-7.195\,\mathrm{kN\cdot m}$ |
| $2$ | $100\,\mathrm{kN}$ | $2.5\,\mathrm{m}$ | $1.598$ | $-0.2077$ | $-7.195\,\mathrm{kN\cdot m}$ |

17\. Bending moment with tension in the rail head

$$
\begin{aligned}
M_{\mathrm{h}} &= \max \left(-M_{\mathrm{x}}, 0\right) \\
 &= \max \left(-\left(-14.39\,\mathrm{kN\cdot m}\right), 0\right) \\
 &= 14.39\,\mathrm{kN\cdot m}
\end{aligned}
$$

18\. Bending stress in the rail foot

$$
\begin{aligned}
\sigma _{\mathrm{f}} &= \frac{M_{\mathrm{f}}}{W_{\mathrm{f}}} \\
 &= \frac{33.30\,\mathrm{kN\cdot m}}{313\,\mathrm{cm^{3}}} \\
 &= 106.4\,\mathrm{MPa}
\end{aligned}
$$

19\. Greater of the two moments

$$
\begin{aligned}
M_{\max } &= \max \left(M_{\mathrm{f}}, M_{\mathrm{h}}\right) \\
 &= \max \left(33.30\,\mathrm{kN\cdot m}, 14.39\,\mathrm{kN\cdot m}\right) \\
 &= 33.30\,\mathrm{kN\cdot m}
\end{aligned}
$$

20\. Bending stress in the rail head

$$
\begin{aligned}
\sigma _{\mathrm{h}} &= \frac{M_{\max }}{W_{\mathrm{h}}} \\
 &= \frac{33.30\,\mathrm{kN\cdot m}}{279\,\mathrm{cm^{3}}} \\
 &= 119.4\,\mathrm{MPa}
\end{aligned}
$$

21\. Load of a sleeper from one rail

$$
\begin{aligned}
S &= k\,a\,w \\
 &= 52.65\,\mathrm{MN/m^{2}} \cdot 0.6\,\mathrm{m} \cdot 2.058\,\mathrm{mm} \\
 &= 65.02\,\mathrm{kN}
\end{aligned}
$$

22\. Pressure between the sleeper and the ballast

$$
\begin{aligned}
q &= \frac{S\,D_{\mathrm{b}}}{D_{\mathrm{r}}\,b\,l} \\
 &= \frac{65.02\,\mathrm{kN} \cdot 1.514}{1.771 \cdot 0.2885\,\mathrm{m} \cdot 0.73\,\mathrm{m}} \\
 &= 263.9\,\mathrm{kPa}
\end{aligned}
$$

23\. Vertical pressure under the ballast

$$
\begin{aligned}
p &= \sum_{j} p_{j} \\
 &= 113.7\,\mathrm{kPa}
\end{aligned}
$$

- Number of the sleeper, counted from the most loaded one: $j$
- Place of a sleeper in the row: $x_{j} = x_{\mathrm{w}} + a\,j$
- Load of the wheel: $Q_{i}$
- Position of the wheel: $X_{i}$
- Distance from a wheel, in characteristic lengths: $\xi _{j, i} = \left|\frac{x_{j} - X_{i}}{\Lambda }\right|$
- Share of a wheel in the deflection, by its distance: $\eta _{j, i} = {\mathrm{e}}^{-\xi _{j, i}}\,\left(\cos \xi _{j, i} + \sin \xi _{j, i}\right)$
- Load of a wheel, weighted by its share in the deflection: $F_{j, i} = Q_{i}\,D_{\mathrm{r}}\,\eta _{j, i}$
- Loads of the wheels, weighted by their shares: $F_{j} = \sum_{i} F_{j, i}$
- Deflection of the rail: $w_{j} = \frac{F_{j}}{2\,k\,\Lambda }$
- Load of a sleeper in the row, zero where the rail rises: $S_{\mathrm{f}, j} = \max \left(\frac{k\,a\,w_{j}\,D_{\mathrm{f}}}{D_{\mathrm{r}}}, 0\right)$
- Pressure of a sleeper on the ballast: $q_{j} = \frac{S_{\mathrm{f}, j}}{b\,l}$
- Distance of a sleeper from the most loaded one: $y_{j} = a\,j$
- Distance of the area's middle, across the track: $z$
- Share of the pressure of a loaded area that arrives at the point: $J_{j} = K\left(\frac{y_{j}}{h} + \frac{b}{2\,h}, \frac{z}{h} + \frac{l}{2\,h}\right) - K\left(\frac{y_{j}}{h} - \frac{b}{2\,h}, \frac{z}{h} + \frac{l}{2\,h}\right) - K\left(\frac{y_{j}}{h} + \frac{b}{2\,h}, \frac{z}{h} - \frac{l}{2\,h}\right) + K\left(\frac{y_{j}}{h} - \frac{b}{2\,h}, \frac{z}{h} - \frac{l}{2\,h}\right)$
- Part of a loaded area in the pressure under the ballast: $p_{j} = q_{j}\,J_{j}$

- Share of the pressure that arrives under the corner of a rectangle: $K\left(m, n\right) = \frac{\frac{m\,n}{\sqrt{1 + {m}^{2} + {n}^{2}}}\,\left(\frac{1}{1 + {m}^{2}} + \frac{1}{1 + {n}^{2}}\right) + \arctan \left(\frac{m\,n}{\sqrt{1 + {m}^{2} + {n}^{2}}}\right)}{2\,\pi }$

| $j$ | $x_{j}$ | $F_{j}$ | $w_{j}$ | $S_{\mathrm{f}, j}$ | $q_{j}$ | $y_{j}$ | $z$ | $J_{j}$ | $p_{j}$ |
|---|---|---|---|---|---|---|---|---|---|
| $-2$ | $-1.202\,\mathrm{m}$ | $37.86\,\mathrm{kN}$ | $0.4597\,\mathrm{mm}$ | $10.31\,\mathrm{kN}$ | $48.94\,\mathrm{kPa}$ | $-1.2\,\mathrm{m}$ | $0\,\mathrm{m}$ | $9.294 \cdot {10}^{-4}$ | $0.04548\,\mathrm{kPa}$ |
| $-2$ | $-1.202\,\mathrm{m}$ | $37.86\,\mathrm{kN}$ | $0.4597\,\mathrm{mm}$ | $10.31\,\mathrm{kN}$ | $48.94\,\mathrm{kPa}$ | $-1.2\,\mathrm{m}$ | $1.5\,\mathrm{m}$ | $1.081 \cdot {10}^{-4}$ | $0.005289\,\mathrm{kPa}$ |
| $-1$ | $-0.6018\,\mathrm{m}$ | $111.3\,\mathrm{kN}$ | $1.351\,\mathrm{mm}$ | $30.30\,\mathrm{kN}$ | $143.8\,\mathrm{kPa}$ | $-0.6\,\mathrm{m}$ | $0\,\mathrm{m}$ | $0.01884$ | $2.710\,\mathrm{kPa}$ |
| $-1$ | $-0.6018\,\mathrm{m}$ | $111.3\,\mathrm{kN}$ | $1.351\,\mathrm{mm}$ | $30.30\,\mathrm{kN}$ | $143.8\,\mathrm{kPa}$ | $-0.6\,\mathrm{m}$ | $1.5\,\mathrm{m}$ | $2.766 \cdot {10}^{-4}$ | $0.03978\,\mathrm{kPa}$ |
| $0$ | $-1.823\,\mathrm{mm}$ | $169.5\,\mathrm{kN}$ | $2.058\,\mathrm{mm}$ | $46.14\,\mathrm{kN}$ | $219.1\,\mathrm{kPa}$ | $0\,\mathrm{m}$ | $0\,\mathrm{m}$ | $0.4922$ | $107.8\,\mathrm{kPa}$ |
| $0$ | $-1.823\,\mathrm{mm}$ | $169.5\,\mathrm{kN}$ | $2.058\,\mathrm{mm}$ | $46.14\,\mathrm{kN}$ | $219.1\,\mathrm{kPa}$ | $0\,\mathrm{m}$ | $1.5\,\mathrm{m}$ | $4.230 \cdot {10}^{-4}$ | $0.09267\,\mathrm{kPa}$ |
| $1$ | $0.5982\,\mathrm{m}$ | $114.9\,\mathrm{kN}$ | $1.395\,\mathrm{mm}$ | $31.28\,\mathrm{kN}$ | $148.5\,\mathrm{kPa}$ | $0.6\,\mathrm{m}$ | $0\,\mathrm{m}$ | $0.01884$ | $2.798\,\mathrm{kPa}$ |
| $1$ | $0.5982\,\mathrm{m}$ | $114.9\,\mathrm{kN}$ | $1.395\,\mathrm{mm}$ | $31.28\,\mathrm{kN}$ | $148.5\,\mathrm{kPa}$ | $0.6\,\mathrm{m}$ | $1.5\,\mathrm{m}$ | $2.766 \cdot {10}^{-4}$ | $0.04108\,\mathrm{kPa}$ |
| $2$ | $1.198\,\mathrm{m}$ | $70.00\,\mathrm{kN}$ | $0.8499\,\mathrm{mm}$ | $19.05\,\mathrm{kN}$ | $90.47\,\mathrm{kPa}$ | $1.2\,\mathrm{m}$ | $0\,\mathrm{m}$ | $9.294 \cdot {10}^{-4}$ | $0.08408\,\mathrm{kPa}$ |
| $2$ | $1.198\,\mathrm{m}$ | $70.00\,\mathrm{kN}$ | $0.8499\,\mathrm{mm}$ | $19.05\,\mathrm{kN}$ | $90.47\,\mathrm{kPa}$ | $1.2\,\mathrm{m}$ | $1.5\,\mathrm{m}$ | $1.081 \cdot {10}^{-4}$ | $0.009777\,\mathrm{kPa}$ |
| $3$ | $1.798\,\mathrm{m}$ | $102.9\,\mathrm{kN}$ | $1.250\,\mathrm{mm}$ | $28.02\,\mathrm{kN}$ | $133.0\,\mathrm{kPa}$ | $1.8\,\mathrm{m}$ | $0\,\mathrm{m}$ | $1.338 \cdot {10}^{-4}$ | $0.01779\,\mathrm{kPa}$ |
| $4$ | $2.398\,\mathrm{m}$ | $166.8\,\mathrm{kN}$ | $2.025\,\mathrm{mm}$ | $45.40\,\mathrm{kN}$ | $215.6\,\mathrm{kPa}$ | $2.4\,\mathrm{m}$ | $0\,\mathrm{m}$ | $3.275 \cdot {10}^{-5}$ | $0.007060\,\mathrm{kPa}$ |

70 smaller terms are not shown; their sum is 0.01192 kPa.

Each formula was worked out once more from the text that is shown here. All numbers came out the same to the last bit.

The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at a spacing of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; here the spacing is 0.77.

The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and the contact of wheel and rail are not added.

#### Methods

**Infinite beam on an elastic foundation (Winkler, Zimmermann)**

The track modulus is k as given, or it follows from the stiffness c of one support or from the bedding modulus C.

Source: C. Esveld, Modern Railway Track, digital edition 4.1, sections 5.2, 5.3 and 5.8.2 (eq. 5.10, 5.17 to 5.28, 5.43, 5.76, 5.80), which names Winkler and Zimmermann; the same beam in D. Li et al. (2016), Railway Geotechnics, eq. (4.1) to (4.10)

Valid for: Linear and evenly spread support, sleeper spacing up to 1.0·Λ (the program's own bound). Shear deformation, the track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the sum; the report gives the greatest uplift.

**Dynamic factor from speed and track condition (Eisenmann)**

Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 5.6.2, eq. (5.59), and 5.8.3 for the formation; A. Lau, Railway Engineering Compendium, chapter 1, railwayengineering.no

Valid for: Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (bad track), t from 0 to 3. For t, Esveld takes 3 for the rail and its supports, 2 for the ballast and 1 for the formation; the Compendium takes 2 for the ground as well.

**Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated over rectangles)**

The areas under both rails and under the neighbouring sleepers are added: z = 0 for this rail and z = s for the other one.

Source: Boussinesq's point load as in D. Li, J. Hyslip, T. Sussmann and S. Chrismer (2016), Railway Geotechnics, eq. (4.14). Its integral over a rectangle is derived here and proven in the tests. The sum over the sleepers as in C. Esveld, Modern Railway Track, digital edition 4.1, section 5.8.3

Valid for: Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, pressure at the point below the middle of the most loaded area.

### Continuous welded rail

#### Results

| Result | Symbol | Value |
|---|---|---|
| Neutral temperature | $T_{\mathrm{n}}$ | $25\,\mathrm{{}^{\circ}C}$ |
| Greatest tensile thermal force in one rail | $N_{\mathrm{c}}$ | $920.5\,\mathrm{kN}$ |
| Greatest compressive thermal force in one rail | $N_{\mathrm{h}}$ | $585.8\,\mathrm{kN}$ |
| Greatest tensile thermal stress | $\sigma _{\mathrm{c}}$ | $132.8\,\mathrm{MPa}$ |
| Greatest compressive thermal stress | $\sigma _{\mathrm{h}}$ | $84.53\,\mathrm{MPa}$ |
| Breathing length at a free end | $L_{\max }$ | $124.8\,\mathrm{m}$ |
| Greatest movement of a free end | $u_{\max }$ | $30.11\,\mathrm{mm}$ |
| Gap after a rail break at the lowest temperature | $g_{\mathrm{c}}$ | $60.22\,\mathrm{mm}$ |

#### Given values

| Symbol | Meaning | Value |
|---|---|---|
| $E$ | Modulus of elasticity of the rail | $210\,\mathrm{GPa}$ |
| $A$ | Cross-section of the rail | $69.3\,\mathrm{cm^{2}}$ |
| $\alpha $ | Thermal expansion of the rail | $1.15 \cdot {10}^{-5}\,\mathrm{1/K}$ |
| $T_{\mathrm{n}}$ | Neutral temperature | $25\,\mathrm{{}^{\circ}C}$ |
| $r$ | Longitudinal resistance in sliding | $10\,\mathrm{kN/m}$ |
| $u_{0}$ | Displacement where sliding begins | $2\,\mathrm{mm}$ |
| $T_{\min }$ | Lowest rail temperature | $-30\,\mathrm{{}^{\circ}C}$ |
| $T_{\max }$ | Highest rail temperature | $60\,\mathrm{{}^{\circ}C}$ |

#### Steps

1\. Characteristic length of the elastic part, 1/β

$$
\begin{aligned}
\lambda  &= \sqrt{\frac{E\,A\,u_{0}}{r}} \\
 &= \sqrt{\frac{210\,\mathrm{GPa} \cdot 69.3\,\mathrm{cm^{2}} \cdot 2\,\mathrm{mm}}{10\,\mathrm{kN/m}}} \\
 &= 17.06\,\mathrm{m}
\end{aligned}
$$

2\. Force at which sliding begins

$$
\begin{aligned}
N_{0} &= \frac{E\,A\,u_{0}}{\lambda } \\
 &= \frac{210\,\mathrm{GPa} \cdot 69.3\,\mathrm{cm^{2}} \cdot 2\,\mathrm{mm}}{17.06\,\mathrm{m}} \\
 &= 170.6\,\mathrm{kN}
\end{aligned}
$$

3\. Tensile thermal force at the lowest rail temperature – At the lowest rail temperature (index c)

$$
\begin{aligned}
N_{\mathrm{c}} &= E\,A\,\max \left(\alpha \,\left(T_{\mathrm{n}} - T_{\min }\right), 0\right) \\
 &= 210\,\mathrm{GPa} \cdot 69.3\,\mathrm{cm^{2}} \cdot \max \left(1.15 \cdot {10}^{-5}\,\mathrm{1/K} \cdot \left(25\,\mathrm{{}^{\circ}C} - \left(-30\,\mathrm{{}^{\circ}C}\right)\right), 0\right) \\
 &= 920.5\,\mathrm{kN}
\end{aligned}
$$

4\. Thermal stress – At the lowest rail temperature (index c)

$$
\begin{aligned}
\sigma _{\mathrm{c}} &= \frac{N_{\mathrm{c}}}{A} \\
 &= \frac{920.5\,\mathrm{kN}}{69.3\,\mathrm{cm^{2}}} \\
 &= 132.8\,\mathrm{MPa}
\end{aligned}
$$

5\. Length on which the rail slides – At the lowest rail temperature (index c)

$$
\begin{aligned}
L_{\mathrm{s}, \mathrm{c}} &= \frac{N_{\mathrm{c}} - N_{0}}{r} \\
 &= \frac{920.5\,\mathrm{kN} - 170.6\,\mathrm{kN}}{10\,\mathrm{kN/m}} \\
 &= 74.99\,\mathrm{m}
\end{aligned}
$$

6\. Movement of a free end with sliding – At the lowest rail temperature (index c)

$$
\begin{aligned}
u_{\mathrm{c}} &= u_{0} + \frac{L_{\mathrm{s}, \mathrm{c}}\,u_{0}}{\lambda } + \frac{L_{\mathrm{s}, \mathrm{c}}\,\left(N_{\mathrm{c}} - N_{0}\right)}{2\,E\,A} \\
 &= 2\,\mathrm{mm} + \frac{74.99\,\mathrm{m} \cdot 2\,\mathrm{mm}}{17.06\,\mathrm{m}} + \frac{74.99\,\mathrm{m} \cdot \left(920.5\,\mathrm{kN} - 170.6\,\mathrm{kN}\right)}{2 \cdot 210\,\mathrm{GPa} \cdot 69.3\,\mathrm{cm^{2}}} \\
 &= 30.11\,\mathrm{mm}
\end{aligned}
$$

7\. Breathing length with sliding, to where 99 % of the force acts – At the lowest rail temperature (index c)

$$
\begin{aligned}
L_{\mathrm{c}} &= L_{\mathrm{s}, \mathrm{c}} - \lambda \,\ln \left(\frac{\left(1 - 0.99\right)\,N_{\mathrm{c}}}{N_{0}}\right) \\
 &= 74.99\,\mathrm{m} - 17.06\,\mathrm{m} \cdot \ln \left(\frac{\left(1 - 0.99\right) \cdot 920.5\,\mathrm{kN}}{170.6\,\mathrm{kN}}\right) \\
 &= 124.8\,\mathrm{m}
\end{aligned}
$$

8\. Gap after a rail break – At the lowest rail temperature (index c)

$$
\begin{aligned}
g_{\mathrm{c}} &= 2\,u_{\mathrm{c}} \\
 &= 2 \cdot 30.11\,\mathrm{mm} \\
 &= 60.22\,\mathrm{mm}
\end{aligned}
$$

9\. Compressive thermal force at the highest rail temperature – At the highest rail temperature (index h)

$$
\begin{aligned}
N_{\mathrm{h}} &= E\,A\,\max \left(\alpha \,\left(T_{\max } - T_{\mathrm{n}}\right), 0\right) \\
 &= 210\,\mathrm{GPa} \cdot 69.3\,\mathrm{cm^{2}} \cdot \max \left(1.15 \cdot {10}^{-5}\,\mathrm{1/K} \cdot \left(60\,\mathrm{{}^{\circ}C} - 25\,\mathrm{{}^{\circ}C}\right), 0\right) \\
 &= 585.8\,\mathrm{kN}
\end{aligned}
$$

10\. Thermal stress – At the highest rail temperature (index h)

$$
\begin{aligned}
\sigma _{\mathrm{h}} &= \frac{N_{\mathrm{h}}}{A} \\
 &= \frac{585.8\,\mathrm{kN}}{69.3\,\mathrm{cm^{2}}} \\
 &= 84.53\,\mathrm{MPa}
\end{aligned}
$$

11\. Length on which the rail slides – At the highest rail temperature (index h)

$$
\begin{aligned}
L_{\mathrm{s}, \mathrm{h}} &= \frac{N_{\mathrm{h}} - N_{0}}{r} \\
 &= \frac{585.8\,\mathrm{kN} - 170.6\,\mathrm{kN}}{10\,\mathrm{kN/m}} \\
 &= 41.52\,\mathrm{m}
\end{aligned}
$$

12\. Movement of a free end with sliding – At the highest rail temperature (index h)

$$
\begin{aligned}
u_{\mathrm{h}} &= u_{0} + \frac{L_{\mathrm{s}, \mathrm{h}}\,u_{0}}{\lambda } + \frac{L_{\mathrm{s}, \mathrm{h}}\,\left(N_{\mathrm{h}} - N_{0}\right)}{2\,E\,A} \\
 &= 2\,\mathrm{mm} + \frac{41.52\,\mathrm{m} \cdot 2\,\mathrm{mm}}{17.06\,\mathrm{m}} + \frac{41.52\,\mathrm{m} \cdot \left(585.8\,\mathrm{kN} - 170.6\,\mathrm{kN}\right)}{2 \cdot 210\,\mathrm{GPa} \cdot 69.3\,\mathrm{cm^{2}}} \\
 &= 12.79\,\mathrm{mm}
\end{aligned}
$$

13\. Breathing length with sliding, to where 99 % of the force acts – At the highest rail temperature (index h)

$$
\begin{aligned}
L_{\mathrm{h}} &= L_{\mathrm{s}, \mathrm{h}} - \lambda \,\ln \left(\frac{\left(1 - 0.99\right)\,N_{\mathrm{h}}}{N_{0}}\right) \\
 &= 41.52\,\mathrm{m} - 17.06\,\mathrm{m} \cdot \ln \left(\frac{\left(1 - 0.99\right) \cdot 585.8\,\mathrm{kN}}{170.6\,\mathrm{kN}}\right) \\
 &= 99.04\,\mathrm{m}
\end{aligned}
$$

14\. Greater breathing length of the two temperatures

$$
\begin{aligned}
L_{\max } &= \max \left(L_{\mathrm{c}}, L_{\mathrm{h}}\right) \\
 &= \max \left(124.8\,\mathrm{m}, 99.04\,\mathrm{m}\right) \\
 &= 124.8\,\mathrm{m}
\end{aligned}
$$

15\. Greater movement of a free end of the two temperatures

$$
\begin{aligned}
u_{\max } &= \max \left(u_{\mathrm{c}}, u_{\mathrm{h}}\right) \\
 &= \max \left(30.11\,\mathrm{mm}, 12.79\,\mathrm{mm}\right) \\
 &= 30.11\,\mathrm{mm}
\end{aligned}
$$

Each formula was worked out once more from the text that is shown here. All numbers came out the same to the last bit.

The compressive force says nothing about buckling: the lateral stability of the track is not calculated.

#### Methods

**Thermal force of a fully restrained rail**

Source: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.55); A. Lau, Railway Engineering Compendium, chapter 11, eq. (11.3), railwayengineering.no

Valid for: Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.

**Neutral temperature given by the user**

The neutral temperature is used as given.

Source: The user's input

Valid for: Neutral temperatures from −20 °C to 60 °C.

**Elastic-plastic longitudinal resistance (bilinear)**

The resistance grows evenly up to the displacement u\_0 and stays the same beyond it. The rail slides where N is above N\_0. The breathing length reaches to where 99 % of the thermal force acts.

Source: The bilinear law: EN 1991-2, 6.5.4.4; J. Vendel et al. (2022), Comprehensive verification of the behavior of the continuous welded rail on the bridge, Acta Polytechnica CTU Proceedings 35. The elastic and the plastic part each: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.56) to (7.64). The two are joined here where sliding begins, which the tests prove

Valid for: Loading in one direction only: the path back after a change of temperature is not followed. Otherwise as in constant.

## Not covered

Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are the right ones.
