# Exact numbers use fractions, never rounded decimals; cited: sources; exact-ok: limits or tables.
# Block marks use cited-begin:/cited-end or exact-ok-begin:/exact-ok-end; reasons must be nonempty.
"""Check scoped Rust decimal literals without rounding their decimal values."""

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP = re.compile(
    r'(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<raw>\b(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
)
TOKENS = re.compile(
    r"(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<ident>[^\W\d]\w*)"
    r"|(?P<number>[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<other>[^\s])"
)
MARK = re.compile(r"^(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    cursor = start + 2
    while depth and cursor < len(text):
        if text.startswith("/*", cursor):
            depth += 1
            cursor += 2
        elif text.startswith("*/", cursor):
            depth -= 1
            cursor += 2
        else:
            cursor += 1
    return cursor


def skipped_end(text: str, match: re.Match[str]) -> int:
    """Find the end of a comment or quoted token."""
    if match.lastgroup == "block":
        return block_end(text, match.start())
    if match.group("raw") is not None:
        closing = '"' + match.group("hashes")
        end = text.find(closing, match.end())
        return len(text) if end < 0 else end + len(closing)
    return match.end()


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and quotes, preserving positions and real line comments."""
    masked = list(text)
    comments: dict[int, str] = {}
    cursor = 0
    while match := SKIP.search(text, cursor):
        end = skipped_end(text, match)
        if match.lastgroup == "line":
            line = text.count("\n", 0, match.start()) + 1
            comments[line] = match.group()[2:].strip()
        for index in range(match.start(), end):
            if masked[index] != "\n":
                masked[index] = " "
        cursor = end
    return "".join(masked), comments


def decimals(code: str) -> list[str]:
    """Extract decimal number tokens, excluding bases, identifiers and tuple indices."""
    result = []
    previous = ""
    before_previous = ""
    for match in TOKENS.finditer(code):
        token = match.group()
        if match.lastgroup == "number" and (previous != "." or before_previous == "."):
            value = re.sub(r"(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))$", "", token)
            if any(char in value for char in ".eE") or token.endswith(("f32", "f64")):
                result.append(token)
        before_previous, previous = previous, token
    return result


def is_exact(literal: str) -> bool:
    """Test the reduced decimal denominator using exact integer arithmetic."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def mark_line(comment: str, active: set[str]) -> tuple[bool, str]:
    """Apply comment marks and return a line exemption or an empty-mark error."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
        return bool(active), ""
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), ""
    name, reason = match.groups()
    if not reason.strip():
        return bool(active), f"{name}: requires text after the colon"
    if name.endswith("-begin"):
        active.add(name.removesuffix("-begin"))
    return True, ""


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for nonexact literals and empty marks before test code."""
    code, comments = mask_noncode(text)
    active: set[str] = set()
    errors = []
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        exempt, error = mark_line(comments.get(line, ""), active)
        if error:
            errors.append(f"{path}:{line}: {error}")
        if not exempt:
            errors.extend(
                f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in decimals(content)
                if not is_exact(literal)
            )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List every passing form in the task, plus lexical boundary cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"',
        "// 0.1",
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'a'; '0'; '\\n'; '\\x30'; '\\u{30}'; b'0'; b\"0.1\"",
        'r###"0.1 " # // cited:"###; br##"0.2"##',
        '"escaped \\"; /* a */ 1.0',
        "1..=2; pair.0.1; 1.foo(); 0xff_u64; 0o7u8; 0b1usize",
        "let value1_000 = 2.0; let f64 = 2.;",
        "/*\n#[cfg(test)]\n*/ 2.0",
        '"// cited:"; 0.5',
        "// cited-begin: x\n// exact-ok-begin: generator x\n// cited-end\n0.1",
    )


def failing_cases() -> tuple[str, ...]:
    """List every rejected form in the task, plus false exemption attempts."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: x\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited:",
        "// exact-ok:",
        "// exact-ok-begin: generator x\n0.2\n// exact-ok-end\n0.1",
        "0.1; /* cited: x */",
        '"// cited: x"; 0.1',
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
        "/*\n#[cfg(test)]\n*/ 0.1",
        'r#"#[cfg(test)]"#; 0.1',
        "'0'; 0.1",
        "0.1; // cited:   ",
        "0.0..0.1",
        "0.0..=0.1",
    )


def self_test() -> None:
    """Exercise all required forms and verify the complete location diagnostic."""
    for text in passing_cases():
        assert not check_text(text, "case.rs"), (text, check_text(text, "case.rs"))
    for text in failing_cases():
        assert check_text(text, "case.rs"), text
    actual = check_text("\n0.3333333333333333", "case.rs")
    expected = ["case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]
    assert actual == expected, (actual, expected)
    assert len(check_text("0.1 + 0.2", "case.rs")) == 2
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every nonempty path in the scope, reporting missing files as errors."""
    errors = []
    scope = root / "tools/exact_scope.txt"
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory self-test or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="check Rust snippets in memory")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
