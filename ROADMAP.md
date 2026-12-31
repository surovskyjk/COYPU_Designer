# Roadmap

| Step | Contents | State |
|---|---|---|
| 1. Foundation | calculation core, exchange format, design review, command-line program, CI | done |
| 2. Interface | desktop app in the look that all COYPU programs share, in Czech, English and German; every step of a calculation as a formula, on the screen, as LaTeX and on paper; examples with known results; the app's own file with a permanent id | this version |
| 3. First release | Windows installer with checksums, entry in the catalogue of COYPU Launcher | next |
| 4. Builder reads and writes the exchange format | export of elements with their layers from Builder; results shown on its elements and marked when out of date | planned, work in Builder |

## Later

- take a newer input document of Builder into an open calculation, and show what changed
- lateral stability of continuous welded rail (buckling)
- rail on bridges (interaction of track and structure)
- frost protection of the substructure
- hydraulic calculation of drainage, in a pull request of its own:
  - flow, capacity, velocity, depth and fill of ditches, drains, pipes and culverts; water level and spill at manholes; storage
    and emptying time of soakaways
  - first the rational method with Manning's formula; rainfall, runoff coefficients, roughness and limits are the user's input
  - it lives in Designer alone: Builder writes `coypu/drainage_request/1` and reads `coypu/drainage_result/1` (proposed in its ADR
    0033). The schemas and worked examples are in its folder `shared/exchange/drainage`, still a
    [draft](https://github.com/surovskyjk/COYPU_Builder/pull/8). Once that and the design it builds on are merged, the tests here
    copy them and pin each by SHA-256
- a live link to a running Builder, over its local connection
- more methods where users need them, each with its source and proof: other dynamic factors, sleeper bending, separate
  supports instead of an evenly spread one, the sum of bending and thermal stress

A step is finished when its proofs are in [docs/verification.md](docs/verification.md).
