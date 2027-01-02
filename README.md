# COYPU Designer

*[Česky](#cesky)*

> **In development.** COYPU Designer is still in development. Functions, files and results may change. A qualified person must check the results before they are used.

Dimensioning and design review of railway track and substructure: fast, offline, and usable alone. No 3D model is
needed. It is part of the COYPU tools and exchanges its input and results with COYPU Builder.

The program does not replace the judgement of an engineer or the standards that apply to the project. Limits come from
the user; none are built in. What is proven, and what is not, is in [docs/verification.md](docs/verification.md).

This version has the desktop app and a command-line program. There is no installer to download yet, see
[ROADMAP.md](ROADMAP.md).

![The app: the calculations of an item, its section and input, and the results with the steps behind them](docs/images/app.png)

## Every number can be checked

- **Each result shows how it comes about:** every formula, the same formula with the numbers in it, and where each number comes from.
- **What is shown is what was calculated.** A formula is written once in the program; the screen, the file and the calculation use the same text. The tick beside
  a step says that the same number came out when the shown formula was worked out again.
- **Calculation sheet** as LaTeX, as Markdown, or printed. One formula can be copied as LaTeX or for a word processor.
- **28 examples with known results** run in the app: seven to follow in the head, the others published. Each can be opened and changed.

The app speaks English, Czech and German. How to use it: [docs/manual.md](docs/manual.md), [česky](docs/manual.cs.md).

## What it calculates

| Calculation | Results | Methods, by the user's choice |
|---|---|---|
| Substructure layers | equivalent deformation modulus on top of each layer | Odemark, Ivanov, exact layered elastic half-space |
| Rail, sleeper and ballast, for several wheels | deflection, bending moment and stress, sleeper load, pressure under the sleeper and under the ballast | Zimmermann; dynamic factor of Eisenmann or given; load spread or Boussinesq under the ballast |
| Continuous welded rail | thermal force, neutral temperature, breathing length, gap after a break | constant or elastic-plastic resistance; neutral temperature given or from tensioning |

Every result can be compared with a limit of the user. The review says how much of the limit is used and whether it is
kept, as JSON and as Markdown. Input outside a method's validity range is refused with the name of the field.

## Command line

```text
coypu-designer review input.json --json result.json --markdown report.md
coypu-designer sheet input.json --latex sheet.tex   # every formula with its values
coypu-designer examples                             # examples with known results
coypu-designer validate input.json
coypu-designer compare input.json result.json       # which results are out of date?
coypu-designer methods                              # formulas, sources, validity ranges
coypu-designer schema input
coypu-designer --version --json                     # documents this version reads and writes
```

Exit codes: 0 done, 1 a limit is not kept, 2 the input is refused, 3 a result is out of date.

Start from [an example](examples/track-section.input.json) and see
[its report](examples/track-section.report.md). The examples are not designs; where their values
come from is in [examples/README.md](examples/README.md). The formats are described in [docs/data-contracts/exchange.md](docs/data-contracts/exchange.md).

## Build

Rust through [rustup](https://rustup.rs); the version is in `rust-toolchain.toml`.

```text
cargo build --release      # target/release/coypu-designer
cargo test
```

The app also needs [Node](https://nodejs.org) 22 or newer. On Linux it needs the development files of WebKitGTK 4.1.

```text
cd app
npm ci
npm run tauri dev          # the app, with changes of the page at once
npm run tauri build        # the installer, on Windows
```

| Path | Contents |
|---|---|
| `crates/core` | the calculations: pure functions, no file or network access |
| `crates/sheet` | sets the formulas for the screen, as LaTeX and as text, in three languages |
| `crates/exchange` | the formats, the design review, the reports, the examples with known results |
| `crates/files` | reading and writing files with care |
| `crates/cli` | the command-line program |
| `app` | the desktop app: the page in `src`, its Rust side in `src-tauri` |
| `schemas`, `examples` | JSON Schemas and example documents with their results |
| `docs` | manual, decisions, formats, proofs |

## Licence

MIT, see [LICENSE](LICENSE). What the app contains besides this repository is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

---

<a id="cesky"></a>

## Česky

> **Ve vývoji.** COYPU Designer je stále ve vývoji. Funkce, soubory i výsledky se mohou změnit. Výsledky musí před použitím zkontrolovat kvalifikovaná osoba.

COYPU Designer dimenzuje a posuzuje železniční svršek a spodek: ekvivalentní modul přetvárnosti vrstev, průhyb a napětí
kolejnice, zatížení pražce, tlak pod kolejovým ložem a bezstykovou kolej. Pracuje bez připojení k internetu a bez 3D modelu,
v okenní aplikaci nebo z příkazové řádky. U každého výsledku ukáže všechny kroky: vzorec, vzorec s dosazenými hodnotami
a původ každé hodnoty. Výpočetní list lze uložit jako LaTeX nebo Markdown, nebo vytisknout. Aplikace umí česky, anglicky a německy.
Návod je v [docs/manual.cs.md](docs/manual.cs.md). Instalátor ke stažení ještě není.

Mezní hodnoty z norem zadává uživatel.
