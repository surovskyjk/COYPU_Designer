# ADR 0002: Few dependencies, each with a reason

Status: accepted (2026-12-26)

| Crate | Used by | Reason |
|---|---|---|
| `libm` | core | elementary functions and the Bessel function J1 in pure Rust, the same on every system; maintained by the Rust project |
| `serde`, `serde_json` | exchange, cli | the usual way to read and write JSON in Rust. `float_roundtrip` is on, so that a number is read to its nearest `f64` as other programs do |
| `serde_path_to_error` | exchange | names the field that is wrong, for example `elements[0].track.wheels[1].load` |
| `sha2` | exchange | SHA-256 for the fingerprint, as in COYPU Launcher |
| `clap` | cli | arguments and help; without its default features |
| `jsonschema` | tests only | proves that the schemas, the examples and the program agree; without its network features |

`cargo-deny` checks each pull request, and once a week, for known faults, withdrawn or unmaintained crates, licences other than
MIT, Apache-2.0 and Unicode-3.0, and sources other than crates.io. It also refuses HTTP and TLS crates: the program works offline.

`Cargo.lock` is committed and CI uses `--locked`. The Rust version is pinned in `rust-toolchain.toml`, so that a new compiler with
new warnings arrives as a change of its own.
