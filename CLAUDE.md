# CLAUDE.md

Working rules for this repository.

## Commands

```text
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings      # without the app; with it: --workspace
cargo test --locked
cargo deny check                                   # licences and known faults; cargo install cargo-deny --locked
cargo run -- review examples/track-section.input.json
cargo run -- examples                              # examples with known results
python tools/fingerprint.py examples/track-section.input.json examples/track-section.result.json
```

The app, in `app/`; its Rust side needs `npm run build` first:

```text
npm ci
npm run build && npm test
cargo clippy -p coypu-designer-app --all-targets --locked -- -D warnings
cargo test -p coypu-designer-app --locked
npx tauri build --debug --no-bundle --features scripted-dialogs && xvfb-run -a npm run smoke -- <folder for pictures>
npm run notices                                    # after a change of a lock file or a font
npm run look -- <folder with a clone of COYPU_UI>  # a new version of the design manual, or one more file of it
```

CI runs all of these on Windows and Linux. `COYPU_UPDATE_EXAMPLES=1 cargo test -p coypu-designer-exchange` rewrites the
committed example results after an intended change; read the diff before you commit it.

## Architecture (docs/adr)

- `crates/core` is pure: `no_std`, no file, network, clock or environment access, no unsafe code. It depends on `libm` alone.
- `crates/sheet` sets the formulas of `core` as MathML, LaTeX and text, in English, Czech and German.
- `crates/exchange` turns text into results and results into text. It opens no files either.
- `crates/files` reads and writes files for both programs: whole or not at all.
- `crates/cli` and `app/src-tauri` do the input and output. They hold no formula and no comparison with a limit.
- The page in `app/src` gets every number as text. It never sees a path, and it has no HTML from strings and no style in the markup.
- `app/src/coypu` holds unchanged copies from the design manual COYPU_UI. Never edit them, and write no colour and no size of letters elsewhere.
  An orange triangle is a limit that is not kept, a red octagon is what cannot be used or has failed, a green tick is what has worked.
- Elementary functions come from `libm`, never from `std`: the results must be the same bits on every system.

## Calculations

- A quantity has its own type from `core::units`. A bare `f64` is a number without a unit.
- Where several methods exist, the user chooses. Never pick or change a method silently.
- Each method is a `Method` constant with its steps, public source and validity range. The report prints it.
- Write a formula once, in `formulas!`. Never type it again, also not as LaTeX or in a text of the app. A value that is found by numbers says so.
- A calculation records its steps. A new result needs a step, and the tests in `crates/exchange/tests/sheet.rs` must reach it.
- Refuse input outside the validity range with the field, the value, the range and the reason. Never clamp.
- A new calculation needs a worked example or closed form from a public source, **and** a second, independent method in
  the tests that shares no formula with the crate. State the tolerance in `docs/verification.md`.
- Do not widen a tolerance to make a test pass. Find the reason first.
- Cite only a primary source that you opened, with its edition and the place in it. Never cite from memory, from an abstract or
  through another work without saying so. Never invent a source or an input value, also not in examples and tests.
- What no opened source confirms: leave it out, or say that it is derived here, general knowledge, or `error::OWN_BOUND`.
- State plainly what is not proven, in `docs/verification.md` and, where it matters to the user, in the result's notes.

## Formats

- `docs/data-contracts/exchange.md`, the schemas, the examples, the fields in `app/src/form/fields.ts` and the code change together. So does `examples/README.md`, the sources of
  the examples' values.
- A change that an existing reader would not understand raises `version`. Result keys are permanent.
- Element ids belong to Builder. Never make, change or drop one.
- The id of a calculation file stays for its life. Only a separate copy gets a new one.

## Public repository

- No personal data, no local paths, no names of makers.
- Local copies of sources stay in `/local/`, which Git ignores. Neither they nor the paths and file names they come from enter a commit, a
  pull request or a comment.
- No text, table or figure from a standard. National limits are the user's input, also in examples and tests.
- Every document and report that shows results says that a qualified person must check them.

## Dependencies

Few and well known. Each one has its reason in `docs/adr/0002-dependencies.md`; add the reason with the dependency.

## Languages

- Texts of the Rust side: `crates/sheet/src/language/texts.rs`, by the English text. Texts of the page: `app/src/i18n`. All three languages change together;
  the tests find a missing one, and a word that differs between the two. Titles of sources stay as they are.
- Words of the trade: `docs/terms.md`. One thing has one word. Say there where a German word was seen, or that nobody has checked it.

## Style

- `cargo fmt`, 110 columns, LF line endings.
- Comments say why, not what. Messages to the user are short, plain sentences.
- Work on a branch and open a draft pull request. The owner merges.
