# ADR 0004: The exchange with Builder is a pair of JSON documents

Status: accepted (2026-12-26). The format is in [exchange.md](../data-contracts/exchange.md).

## Decision

1. **Two documents:** an input and a result, each with `format` and `version` like Builder's `references.json`. They work as files today and as
   messages over a live link later.
2. **Builder owns the ids.** An element is named by its permanent id, 32 lowercase hexadecimal characters, with the id of its alignment
   and a station range in metres. One element may appear several times with different ranges.
3. **Each value has its unit beside it.** Units outside the listed ones are refused.
4. **A fingerprint for each element and one for the document.** It covers everything that can change a result: values, methods,
   place and limits. Names, the writing program and the project's revision are left out, because Builder counts a revision for
   every change and would mark every result as out of date.
5. **The fingerprint does not depend on how JSON is printed.** Numbers enter by their bits. A second implementation in Python, the
   language of Builder's backend, is in `tools/fingerprint.py`, and CI compares the two.
6. **Strict reading.** Unknown, repeated and `null` fields are refused, so that a misspelt field cannot be overlooked.
7. **Results hold no time of day.** The same input gives the same file.

## Open

Builder does not read or write the format yet. Some of its ids are stored with dashes (its ADR 0024); it has to write them as
`uuid.UUID(text).hex`.
