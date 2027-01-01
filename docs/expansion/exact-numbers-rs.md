# Exact numbers in Rust

An exact number contains no measurement: integers, fractions of integers in a formula,
defined numbers and mathematical constants are exact. Round to the float type once.
This rule follows the owner decision of 2026-12-24 supplied in the task packet.

The arithmetic rules are:

a. Write a fraction as two integers and one division in the float type, such as
   `1.0 / 3.0`, rather than rounded decimal text.
b. Combine exact factors before rounding. For example, `(2/3) * (9/4)` becomes
   the single fraction `3/2`.
c. Use the fewest roundings: divide by the integer for `1/q`, as in `x / 3.0`;
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, `cbrt` for
   `1/3`, and `pow` with one constant for another fixed `p/q`.
e. Use mathematical constants from `core::f64::consts` or `core::f32::consts`.
   Otherwise use one constant with 17 significant digits and its exact formula
   in a comment. A defined number retains all its digits. This rule adds no
   design-code content to the library.
f. Write a power of ten as `1eN`, with nonnegative `N`. Divide instead of using
   a negative power: `x / 1e7`.
g. A measured, fitted or chosen number is not exact. Keep the digits printed
   by its source and mark it `cited` with the citation from its documentation.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for in-memory lexical
and diagnostic checks. Run `python3 -I tools/check_exact_numbers.py` for the scope.
The gate part `tools/gate.d/15-exact-numbers.sh` runs both in that order.
The tool uses only the Python standard library.

The check reads `tools/exact_scope.txt` relative to the repository root. Blank
lines are ignored; a path that is not a file fails. It checks Rust code before
a standalone `#[cfg(test)]` line. Comments, nested block comments, ordinary and
raw strings, and character literals are excluded. Lifetimes remain code.
Integer tokens, base-prefixed integers, tuple indices, ranges and integer method
calls are distinguished from decimal literals. Decimal points, exponents and
float suffixes identify decimal literals; underscores and suffixes do not affect
their value.

Decimal values are reduced with integer arithmetic. Integers and fractions whose
reduced denominator is a power of two pass. Other decimal literals need a mark:

- `// cited: <source>` permits measured, fitted or chosen numbers on that line.
- `// cited-begin: <source>` through `// cited-end` permits a cited block.
- `// exact-ok: <reason>` permits only a tolerance or an algorithm limit on that
  line, never a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants from rule e. The reason gives the formula or generator.

A mark must start the line-comment text, after optional whitespace. A preceding
`note:` does not qualify. A source or reason must contain text after its colon,
even when no number appears on that line. An end mark closes the corresponding
block; it does not exempt a following line. Marks inside strings or block
comments do not apply. Review must verify that a mark has the permitted meaning;
the lexical check cannot establish the source or purpose of a constant.

A rejected literal produces exit code 1 and
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`. This check enforces decimal spelling
and explicit marks; review also checks factor combination, exponents and rounding.

## Initial scope and deferred files

The initial scope contains **21** tracked, hand-written Rust files from the
25 source files outside generated folders. Paths are sorted. Generated files
stay outside the scope, including files identified by a first comment saying a
tool writes them. A task adding a source file with new functions adds its path
to the scope. Existing library numbers and result bits are unchanged.

These four hand-written files stay outside the scope for later work:

| File | Refused decimal literals |
|---|---:|
| `src/fixed_end.rs` | 1 |
| `src/shape.rs` | 1 |
| `src/uncertain.rs` | 2 |
| `src/varying.rs` | 1 |

There are five refused literals in total. This task does not correct them.
