# Source register of the public functions

This folder says, for each public function, where its method comes from and how the function works inside. A gap stays visible until it is closed.

Source policy (owner decision of 2026-12-25): use only public academic papers, government publications and open source works whose licence fits MIT OR Apache-2.0. A paid standard is never a source. A number from memory is not a source. A free paper gives the formula, not the right to copy its text, tables or figures. Write "the formula is published in ...".

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. A name that two modules share is written `["module::name"]`. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of `{work, locator, read, via, role}`, `note`.
  - `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` (this folder): the names at the start; it only gets shorter.
- `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `Sources` line in `docs/pages/functions.md` and one README line are written by `python3 -I tools/bibliography.py --write`. Do not edit them by hand.

## When a function is complete

- `definition` or `derived`: its section has a line that starts with `Definition:` or `Derivation:` (the definition, or the full derivation from stated starting equations); or
- another kind: at least one ref with a locator (not `missing`) and `read` = `direct` or `via`; or
- `same-as` a complete function.

Fitted coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list.

## Check

`python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) fails, with the name and what to write, when a public function has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a spec citation with `work: <key>` says `read` more than the register; or a written file differs from what `--write` gives. The tests are in `tests/bibliography/main.rs`.
