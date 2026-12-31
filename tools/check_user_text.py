"""Check that the text a user reads has no internal work words.

Fails, with file and line, on:
  - `plan row` and `plan rows`;
  - a task name: `FRAME-` and at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a word in capitals that starts with `FRAME-`.

Read: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. Code blocks are skipped. Not read: cobol/, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/, docs/sources/ (COBOL names such as RM-...-OK are real there).

Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each entry: path (repo relative) -> reason.
# Only these files are skipped; every other hit fails the gate.
WORK_NOTES = {}

PLAN_ROW = re.compile(r"plan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bFRAME-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b")
ROW_OR_TASK = re.compile(r"\b(?:Row|task) `?FRAME-[A-Z0-9-]*")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:available\s+)?(?:on|in)\s+(?:the\s+)?"
    r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b"
    r"|\bnot\s+published\b|\bin\s+no\s+package\s+registry\b",
    re.IGNORECASE,
)
CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note)\s*:\s*(.*)$")
RUST_DOC = re.compile(r"^\s*//[!/]\s?(.*)$")


def problems(line: str) -> list[str]:
    """Return the list of problem messages for one line of text."""
    found = []
    if line.lstrip().startswith("|") and (
        "Other platforms" in line or "Free-threaded Python" in line
    ):
        return found
    if PLAN_ROW.search(line):
        found.append("`plan row` is an internal word")
    if TASK_NAME.search(line):
        found.append("task name is an internal word")
    if ROW_OR_TASK.search(line):
        found.append("`Row`/`task` before a task name is an internal word")
    if REGISTRY_ABSENCE.search(line):
        found.append("registry availability must not be stated as absent")
    return found


def scan_lines(rel: str, lines: list[str]) -> Iterator[tuple[str, int, str, str]]:
    """Yield (rel, line number, message, text) for each problem in lines."""
    in_fence = False
    for number, raw in enumerate(lines, 1):
        if raw.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for message in problems(raw):
            yield rel, number, message, raw.strip()


def doc_files() -> list[Path]:
    """Return the files of the user pages, repo relative paths as Path objects."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted(ROOT.glob("docs/*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted(
            p
            for p in (ROOT / folder).rglob("*")
            if p.is_file() and p.suffix in (".md", ".txt", ".html")
        )
    return [f for f in files if f.is_file() and f.relative_to(ROOT).as_posix() not in WORK_NOTES]


def scan_doc_pages() -> list[tuple[str, int, str, str]]:
    """Return problems in the user pages (markdown and text files)."""
    result = []
    for path in doc_files():
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        result.extend(scan_lines(rel, lines))
    return result


def scan_matches(
    paths: list[Path], pattern: re.Pattern[str], value_of: Callable[[re.Match[str]], str]
) -> list[tuple[str, int, str, str]]:
    """Return problems in the text that pattern extracts from each line of paths."""
    result = []
    for path in paths:
        rel = path.relative_to(ROOT).as_posix()
        for number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            match = pattern.match(raw)
            if match:
                text = value_of(match)
                result.extend((rel, number, message, text.strip()) for message in problems(text))
    return result


def scan_repo() -> list[tuple[str, int, str, str]]:
    """Return all problems found in the user-facing text of the repository."""
    return (
        scan_doc_pages()
        + scan_matches(sorted((ROOT / "spec").rglob("*.yaml")), CITATION, lambda m: m.group(2))
        + scan_matches(sorted((ROOT / "src").rglob("*.rs")), RUST_DOC, lambda m: m.group(1))
    )


def self_test() -> int:
    """Check that the rules fail on the bad examples and pass on the good ones."""
    bad = [
        "The task waits for a plan row to finish.",
        "See plan rows in the table.",
        "Read FRAME-SOLVE-MANY-ITEMS-NOW for details.",
        "Row `FRAME-SOLVE` writes this module.",
        "task FRAME-SOLVE-MANY is open.",
        "The package is not on NuGet yet.",
        "This crate is not in crates.io.",
        "The package is not published.",
    ]
    good = [
        "Solve RM-AB-CD-OK with the frame routine.",
        "The COBOL name RM-FRAME-OK-NOW is checked by the copy.",
        "The specification is in `spec/frame.yaml` and the tests are in `tests/frame.rs`.",
        "If the registry does not have this version, build it from the source.",
    ]
    for text in bad:
        if not problems(text):
            print("self-test: no failure on bad text: " + text)
            return 1
    named_page = list(scan_lines("csharp/README.md", ["The package is not on NuGet yet."]))
    if not named_page or named_page[0][0] != "csharp/README.md":
        print("self-test: registry failure does not name its page")
        return 1
    for text in good:
        if problems(text):
            print("self-test: failure on good text: " + text)
            return 1
    print("self-test: ok")
    return 0


def main() -> int:
    """Run the self-test or the repository check; exit 1 on any problem."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    found = scan_repo()
    for rel, number, message, text in found:
        print(f"{rel}:{number}: {message}: {text}")
    if found:
        print(f"check_user_text: {len(found)} problem(s)")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
