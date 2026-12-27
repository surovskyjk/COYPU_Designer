# ADR 0006: The app's own file, `.coypud`

Status: accepted (2026-12-27). The format is in [exchange.md](../data-contracts/exchange.md#calculation-file).

## Context

The input document of [ADR 0004](0004-exchange-format.md) is a message from Builder: complete, checked and without an id of its own. A user
needs a file that can be unfinished, and Builder needs something lasting that a result can point to.

## Decision

1. **JSON in UTF-8 with the ending `.coypud`,** `format` `coypu-designer-calculation`, `version` 1. Its calculations and limits are written as in the
   input document, so there is one description of them. Everything inside them may be missing.
2. **A permanent `id`:** a random UUID in lowercase with dashes. It is made when the calculation is started and stays the same with every
   save, also when the file is renamed or moved. "Save as" into another file makes a separate calculation, which gets an id of its own.
   Two calculations with one id could not be told apart by the program that links to them.
3. **No results inside.** They are worked out again on opening. A stored result could be older than the input or than the program.
4. **No path, no user name, no name of the computer.**
5. **Builder's ids stay Builder's.** An item that came from an input document keeps the element's id and alignment. An item made here has none and
   does not enter a document for Builder; the export says how many were left out.
6. **Strict reading,** as in ADR 0004: unknown, repeated and `null` fields and newer versions are refused, so that saving never drops what
   the program did not understand.
7. **Saving is careful.** The text is written beside the file and takes its name at the end. The app remembers the SHA-256 of what it read or
   wrote; if the file on disk is another one, it asks before it replaces it.
8. **A result can name its calculation:** the optional member `calculation` of the result document has the `id` and `name`, and for a saved
   file its `file_name` without a folder and its `file_sha256`. A program that shows a result can so open the calculation, and tell that the file
   has changed since.

`calculation` is a new member of version 1 of the result. That is allowed until the first release.

## Consequence

A file that is copied outside the app keeps its id. The app cannot see that; the manual tells the user to choose "Save as".

## Alternatives rejected

- **The input document as the file.** Its ids are Builder's, and a calculation that starts in Designer has none.
- **A database or a folder for each calculation.** One small file can be sent, compared and kept with the project.
- **An id from the content.** It would change with every edit.
