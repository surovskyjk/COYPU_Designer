# ADR 0003: The method is the user's choice, and every method is proven twice

Status: accepted (2026-12-26)

## Decision

1. **The input names the method.** There is no hidden default. The result repeats the method with its formula, units, source and
   validity range.
2. **Three methods for the layers.** `odemark` and `ivanov` are the usual ways by hand. `layered_elastic` is the exact elastic
   solution. It costs a millisecond, so every result of the other two shows it for comparison, and a limit that is
   kept only by the approximation carries a warning.
3. **Validity ranges are of two kinds.** Some come from the method, such as the speed in Eisenmann's factor. The others only catch
   mistakes, such as a value in the wrong unit; they are the program's own bounds, not limits of a standard.
4. **Two proofs for each calculation:** published worked examples or closed forms, and a second method in the tests that shares no formula with
   the crate. The tolerances are in [verification.md](../verification.md).
5. **Limits are the user's.** The program knows no national value. A limit may carry a short reference to its source.
6. **Exactly at the limit is kept.** The comparison uses the full number. The report rounds the used share up, so a limit that is just
   exceeded never reads as 100.0 %.

## Consequence

Several layers taken step by step, as `odemark` and `ivanov` do, look stronger than the exact solution shows: by up to about 60 % in the
documented cases. The methods stay, because national practice uses them with limits that were set for them, but the
difference is always visible.
