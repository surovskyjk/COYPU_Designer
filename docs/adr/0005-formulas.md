# ADR 0005: The text that calculates is the text that is shown

Status: accepted (2026-12-27)

## Context

A qualified person must check the results. For that they need the formulas with the numbers in them, in the notation of a textbook, in the app
itself and as a file. A formula that is written a second time for the reader can differ from the one that calculates, and nobody notices.

## Decision

1. **A formula is written once,** in `crates/core`, as a typed expression in the macro `formulas!`. The macro makes the function that
   calculates and a description of the same words: the expression, its symbols, their meaning and their units.
2. **`crates/sheet` reads the expression and sets it** as MathML for the screen, as LaTeX, and as plain text. It arranges products and
   fractions as a reader expects them. Nobody types a formula in LaTeX.
3. **A calculation keeps its steps.** Each value carries the step that made it, so a step cannot show another number than the one that was
   used. A step says where each of its values comes from: a field of the input, an earlier step, or a value that the method fixes.
4. **Every shown formula is worked out again,** from its text and with the unrounded values, by an evaluator that is not the compiled
   function. The app says beside each step whether the same number came out, to the last bit.
5. **What is found by numbers says so.** The place of the greatest value and the integral of `layered_elastic` have no closed formula; the
   step tells in words how the value was found.
6. **The examples run in the app.** Seven have round numbers that can be followed in the head; the others are published and name their source.
   They go through the same code as the user's calculation, at each opening of the page. An example can be opened as a calculation.
7. **Three languages.** Czech and German use a decimal comma. Titles of sources stay as they are.

## What it proves, and what not

It proves that the reader sees what was calculated. It does not prove that a formula is right: that is the work of the sources and of the
second methods in [verification.md](../verification.md).

The evaluator uses the same `libm` as the calculation. A fault in an elementary function would appear on both sides.

## Alternatives rejected

- **LaTeX beside each function,** compared by tests at sample values. It is a second text to keep, and it would have to be repeated for
  the reports and the languages.
- **A computer algebra crate.** The formulas are short; the reader for them is one file.
- **A formula library in the page** such as KaTeX. The web views of Windows and Linux set MathML themselves; the font STIX Two Math comes with the app.
