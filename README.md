# COYPU Designer

*[Česky](#cesky)*

Dimensioning and design review of railway track and substructure: fast, offline, and usable alone with a small input
file. No 3D model is needed. It is part of the COYPU tools and exchanges its input and results with COYPU Builder.

> **The results must be checked by a qualified person before they are used.** The program does not replace the
> judgement of an engineer or the standards that apply to the project. Limits come from the user; none are built in.
> What is proven, and what is not, is in [docs/verification.md](docs/verification.md).

**Status: early development.** This version has the calculation core, the exchange format and a command-line program.
The interface comes next, see [ROADMAP.md](ROADMAP.md).

## What it calculates

| Calculation | Results | Methods, by the user's choice |
|---|---|---|
| Substructure layers | equivalent deformation modulus on top of each layer | Odemark, Ivanov, exact layered elastic half-space |
| Rail, sleeper and ballast, for several wheels | deflection, bending moment and stress, sleeper load, pressure under the sleeper and under the ballast | Zimmermann; dynamic factor of Eisenmann or given; load spread or Boussinesq under the ballast |
| Continuous welded rail | thermal force, neutral temperature, breathing length, gap after a break | constant or elastic-plastic resistance; neutral temperature given or from tensioning |

Every result can be compared with a limit of the user. The review says how much of the limit is used and whether it is
kept, as JSON and as Markdown. Input outside a method's validity range is refused with the name of the field.

## Use

```text
coypu-designer review input.json --json result.json --markdown report.md
coypu-designer validate input.json
coypu-designer compare input.json result.json     # which results are out of date?
coypu-designer methods                            # formulas, sources, validity ranges
coypu-designer schema input
coypu-designer --version --json                   # documents this version reads and writes
```

Exit codes: 0 done, 1 a limit is not kept, 2 the input is refused, 3 a result is out of date.

Start from [an example](examples/track-section.input.json) and see
[its report](examples/track-section.report.md). The examples are not designs; where their values
come from is in [examples/README.md](examples/README.md). The format is described in [docs/data-contracts/exchange.md](docs/data-contracts/exchange.md).

## Build

Rust through [rustup](https://rustup.rs); the version is in `rust-toolchain.toml`.

```text
cargo build --release      # target/release/coypu-designer
cargo test --workspace
```

| Path | Contents |
|---|---|
| `crates/core` | the calculations: pure functions, no file or network access |
| `crates/exchange` | the exchange format, the design review, the reports |
| `crates/cli` | the command-line program |
| `schemas`, `examples` | JSON Schemas and example documents with their results |
| `docs` | decisions, the exchange format, the proofs |

## Licence

MIT, see [LICENSE](LICENSE).

---

<a id="cesky"></a>

## Česky

COYPU Designer dimenzuje a posuzuje železniční svršek a spodek: ekvivalentní modul přetvárnosti vrstev, průhyb a napětí
kolejnice, zatížení pražce, tlak pod kolejovým ložem a bezstykovou kolej. Pracuje bez připojení k internetu a bez 3D modelu,
z jednoduchého vstupního souboru. Program je v rané fázi vývoje, zatím se ovládá z příkazové řádky.

**Výsledky musí před použitím zkontrolovat kvalifikovaná osoba.** Mezní hodnoty z norem zadává uživatel.
