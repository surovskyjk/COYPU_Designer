# ADR 0002: Few dependencies, each with a reason

Status: accepted (2026-12-26), the app added (2026-12-27), font of the design manual (2026-12-31)

## Calculation and command line

| Crate | Used by | Reason |
|---|---|---|
| `libm` | core | elementary functions and the Bessel function J1 in pure Rust, the same on every system; maintained by the Rust project |
| `serde`, `serde_json` | sheet, exchange, cli, app | the usual way to read and write JSON in Rust. `float_roundtrip` is on, so that a number is read to its nearest `f64` as other programs do |
| `serde_path_to_error` | exchange | names the field that is wrong, for example `elements[0].track.wheels[1].load` |
| `sha2` | exchange | SHA-256 for the fingerprint, as in COYPU Launcher |
| `clap` | cli | arguments and help; without its default features |
| `jsonschema` | tests only | proves that the schemas, the examples and the program agree; without its network features |

`crates/sheet`, which reads and sets the formulas, and `crates/files` need nothing beyond these.

## App

| Package | Reason |
|---|---|
| `tauri`, `tauri-build` | the window and the bridge between page and Rust, as in COYPU Launcher. No plugin of Tauri is used |
| `rfd` | the file dialogs of the system, opened from the Rust side, so that the page needs no access to files ([ADR 0007](0007-app.md)) |
| `uuid` | the random id of a calculation; the system gives the random numbers |
| `@tauri-apps/api` | calls the commands from the page |
| `@fontsource/stix-two-math` | the font of the formulas, with the signs and the high brackets that a text font lacks |
| `vite`, `typescript`, `vitest`, `@tauri-apps/cli` | build and test; nothing of them is in the app |

The colours, the font IBM Plex Sans, the icons and the logo are no package but unchanged copies from the COYPU design manual
([ADR 0007](0007-app.md), item 9). The font is under the SIL Open Font License, whose text lies beside it.

`THIRD_PARTY_NOTICES.md` lists everything that the Windows build contains, with the texts of the licences. `npm run notices` in `app/` writes it.

## Checks

`cargo-deny` checks each pull request, and once a week, for known faults, withdrawn or unmaintained crates, licences
that are not on the list in `deny.toml`, and sources other than crates.io. MPL-2.0 is allowed only for the named crates that Tauri brings. It also refuses HTTP and TLS crates: the program works offline.
`npm audit` does the same for known faults in the packages of the page.

`Cargo.lock` and `package-lock.json` are committed, and CI installs exactly what they name. The Rust version is pinned in `rust-toolchain.toml`, so that a new compiler with
new warnings arrives as a change of its own.
