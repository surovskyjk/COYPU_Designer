# ADR 0001: A pure core, with programs around it

Status: accepted (2026-12-26)

## Context

Designer must be fast, safe, accurate and usable alone. COYPU Launcher is built with Rust, Tauri 2 and TypeScript; COYPU
Builder with Python and Godot, and it owns the 3D model.

## Decision

1. **The stack of Launcher:** Rust for everything that calculates, Tauri 2 and TypeScript for the interface. The interface comes
   in its own pull request, in Launcher's three languages and with the look of COYPU and COYPU Builder ([ADR 0007](0007-app.md)).
2. **Crates with one task each.** `core` calculates, `sheet` sets its formulas ([ADR 0005](0005-formulas.md)), `exchange` reads and writes the
   formats and reviews, `files` reads and writes files with care. `cli` and the app ([ADR 0007](0007-app.md)) stand beside each other on the same
   crates, so both always give the same result.
3. **`core` is `no_std`.** Without the standard library there is no file, network, clock or environment to reach. The compiler
   enforces what a review would have to watch for. Unsafe code is forbidden in the whole workspace.
4. **`f64`, with units in the types.** Every quantity is an `f64` in SI units behind its own type. Only the products and quotients
   that the formulas need exist, so a length in the place of a force does not compile.
5. **The same bits everywhere.** `exp`, `cos` and the rest come from the crate `libm`, not from the operating system. The committed
   results of the examples are compared to the last digit on Windows and Linux.
6. **All or nothing.** A document with one refused field gives no results, and every refused field is named at once.

## Alternatives rejected

- **A package inside Builder.** Designer must work alone, and Builder's Python environment is large.
- **A units library.** It would bring many types and long error messages for the seventeen quantities needed here.
- **Checked rules in place of `no_std`** (lint lists of forbidden functions). They must be kept complete by hand.
