# ADR 0004: The exchange with Builder is a pair of JSON documents

Status: accepted (2026-12-26). The format is in [exchange.md](../data-contracts/exchange.md).

## Decision

1. **Two documents:** an input and a result, each with `format` and `version` like Builder's `references.json`. They work as files today and as
   messages over a live link later.
2. **Builder owns the ids.** An element is named by its permanent id, 32 lowercase hexadecimal characters, with the id of its alignment
   and a station range in metres. One element may appear several times with different ranges.
3. **Each value has its unit beside it.** Units outside the listed ones are refused.
4. **A fingerprint for each element and one for the document.** It covers everything that can change a result: values, methods,
   place and limits. Names, the writing program, the source files and the project's revision are left out, because Builder counts a revision
   for every change and writes another file with every save, which would mark every result as out of date.
5. **The fingerprint does not depend on how JSON is printed.** Numbers enter by their bits. A second implementation in Python, the
   language of Builder's backend, is in `tools/fingerprint.py`, and CI compares the two.
6. **Strict reading.** Unknown, repeated and `null` fields are refused, so that a misspelt field cannot be overlooked.
7. **Results hold no time of day.** The same input gives the same file.
8. **Another subject gets its own pair of documents**, with its own name, version, ids and way to tell a result out of date. This pair
   is not stretched to hold it. `coypu-designer --version --json` lists the documents that the installed program reads and writes.

9. **Source files are named, not located.** `sources` gives the name and the SHA-256 of each file a document was made from, for
   programs that follow which file came from which. A folder is refused, because it can hold the name of a person. It is
   optional: without it nothing is missing for the calculation.

10. **Layers may say what they are** (2026-12-31): the optional `kind` of a layer and `under_layers`. The surfaces between the layers get their
    names from them, and so do the labels of the results. The names are the program's, not a member of the file, so that they cannot
    contradict the layers. Both members enter the fingerprint: the labels depend on them, and the rule for making the fingerprint stays as it is.

## Drainage comes as such a pair

Builder proposes `coypu/drainage_request/1` and `coypu/drainage_result/1` (its ADR 0033, not accepted yet). They can stand beside this pair:

| | This pair | Drainage as proposed |
|---|---|---|
| Name and version | `format` and `version` | `schema` |
| Out of date | both programs compute the fingerprint of an element | Builder writes a token for each drainage system; Designer copies it and never computes one |
| Ids | 32 hexadecimal characters; an element in pieces repeats its id with another station range | opaque text, copied unchanged; a ditch in pieces has ids such as `<id>#1`, and `<id>@1` for the joint between two |
| Unknown fields | refused | ignored |
| Units | beside each value | metres, seconds and cubic metres throughout |

So the id type of this pair must not be used to read drainage documents. Builder writes a project's id with dashes there and without
them here: compare the two without dashes.

Kept free for it: the commands `drainage` and `open`. Exit codes 0 (done) and 2 (refused) mean the same in every command; 1 and 3
belong to the command.

A drainage result names the calculation file of Designer by an id that stays the same for the life of the file, and by the SHA-256
of the file as saved. The input document here has no id of its own and is not that file. The app's own file, with a permanent id, is
in [ADR 0006](0006-calculation-file.md).

## Open

Builder does not read or write the format yet. Some of its ids are stored with dashes (its ADR 0024); it has to write them as
`uuid.UUID(text).hex`.
