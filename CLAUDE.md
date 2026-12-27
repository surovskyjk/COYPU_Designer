# CLAUDE.md

Working rules for this repository.

## Commands

```text
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check                                   # licences and known faults; cargo install cargo-deny --locked
cargo run -- review examples/track-section.input.json
python tools/fingerprint.py examples/track-section.input.json examples/track-section.result.json
```

CI runs all of these on Windows and Linux. `COYPU_UPDATE_EXAMPLES=1 cargo test -p coypu-designer-exchange` rewrites the
committed example results after an intended change; read the diff before you commit it.

## Architecture (docs/adr)

- `crates/core` is pure: `no_std`, no file, network, clock or environment access, no unsafe code. It depends on `libm` alone.
- `crates/exchange` turns text into results and results into text. It opens no files either.
- `crates/cli`, and later the app, do the input and output. They hold no formula and no comparison with a limit.
- Elementary functions come from `libm`, never from `std`: the results must be the same bits on every system.

## Calculations

- A quantity has its own type from `core::units`. A bare `f64` is a number without a unit.
- Where several methods exist, the user chooses. Never pick or change a method silently.
- Each method is a `Method` constant with formula, units, public source and validity range. The report prints it.
- Refuse input outside the validity range with the field, the value, the range and the reason. Never clamp.
- A new calculation needs a worked example or closed form from a public source, **and** a second, independent method in
  the tests that shares no formula with the crate. State the tolerance in `docs/verification.md`.
- Do not widen a tolerance to make a test pass. Find the reason first.
- Cite only a primary source that you opened, with its edition and the place in it. Never cite from memory, from an abstract or
  through another work without saying so. Never invent a source or an input value, also not in examples and tests.
- What no opened source confirms: leave it out, or say that it is derived here, general knowledge, or `error::OWN_BOUND`.
- State plainly what is not proven, in `docs/verification.md` and, where it matters to the user, in the result's notes.

## Exchange format

- `docs/data-contracts/exchange.md`, the schemas, the examples and the code change together. So does `examples/README.md`, the sources of
  the examples' values.
- A change that an existing reader would not understand raises `version`. Result keys are permanent.
- Element ids belong to Builder. Never make, change or drop one.

## Public repository

- No personal data, no local paths, no names of makers.
- Local copies of sources stay in `/local/`, which Git ignores. Neither they nor the paths and file names they come from enter a commit, a
  pull request or a comment.
- No text, table or figure from a standard. National limits are the user's input, also in examples and tests.
- Every document and report that shows results says that a qualified person must check them.

## Dependencies

Few and well known. Each one has its reason in `docs/adr/0002-dependencies.md`; add the reason with the dependency.

## Style

- `cargo fmt`, 110 columns, LF line endings.
- Comments say why, not what. Messages to the user are short, plain sentences.
- Work on a branch and open a draft pull request. The owner merges.
