"""Gate check: npm.yml publishes only on tag npm-v<version>, from environment npm.

Checks: a publish without --dry-run needs github.ref_type == 'tag' and environment npm;
tags are npm-v*; the tag/version check and the manual dry run exist; actions are sha-pinned.
Usage: check_npm_workflow.py FILE, or check_npm_workflow.py --self-test. Standard library only.
"""

import re
import sys
from pathlib import Path

PUBLISH = re.compile(r"\bnpm\s+publish\b")
TAG_ONLY = re.compile(r"github\.ref_type\s*==\s*'tag'")
ENVIRONMENT = re.compile(r"^\s+environment:\s*npm\s*$")
TAG_ENTRY = re.compile(r"^\s*tags:\s*\[\s*['\"]?([^'\"\],]*)")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
PINNED = re.compile(r"@[0-9a-fA-F]{40}(?![0-9a-fA-F])")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^\s*- ")
PACKAGE = "wasm/js/package.json"
DRY_RUN_LINE = "npm publish --dry-run --access public"
TAG_CHECK_LINE = (
    'test "$GITHUB_REF_NAME" = "npm-v$(node -p "require(\'./wasm/js/package.json\')'
    '.version")"'
)


def _block(lines: list[str], index: int) -> tuple[int, int]:
    """Return (start, end) line indexes of the job that holds the line at index."""
    start = max((n for n in range(index + 1) if JOB.match(lines[n])), default=0)
    end = next((n for n in range(start + 1, len(lines)) if JOB.match(lines[n])), len(lines))
    return start, end


def _guarded(lines: list[str], start: int, step: int, number: int) -> bool:
    """Return True when the step or its job requires a tag before the publish line."""
    return any(
        TAG_ONLY.search(lines[index])
        for index in range(start, number)
        if index >= step or lines[index].lstrip().startswith("if:")
    )


def _publish_errors(name: str, lines: list[str]) -> tuple[list[str], set[int]]:
    """Return the errors of unguarded publish lines, and the start lines of their jobs."""
    errors: list[str] = []
    jobs: set[int] = set()
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not PUBLISH.search(line):
            continue
        if "--dry-run" in line:
            continue
        start, _ = _block(lines, number - 1)
        step = max((n for n in range(number - 1, start, -1) if STEP.match(lines[n])),
                   default=start)
        jobs.add(start)
        if not _guarded(lines, start, step, number - 1):
            errors.append(
                f"{name}:{number}: npm publish without --dry-run can run on "
                "workflow_dispatch (it must require github.ref_type == 'tag')"
            )
    return errors, jobs


def _line_errors(name: str, lines: list[str]) -> list[str]:
    """Return the errors of single lines: the tag pattern and the action pins."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        tag = TAG_ENTRY.match(line)
        if tag and tag.group(1).strip() != "npm-v*":
            errors.append(f"{name}:{number}: tag pattern must be npm-v*")
        uses = USES.match(line)
        if uses and not PINNED.search(uses.group(1)):
            errors.append(f"{name}:{number}: action must be pinned by a 40-character commit sha")
    return errors


def _file_errors(name: str, lines: list[str]) -> list[str]:
    """Return the errors of the whole file: tag trigger, manual run and tag/version check."""
    errors: list[str] = []
    if not any(TAG_ENTRY.match(line) for line in lines):
        errors.append(f"{name}: no tags trigger: the publish needs `tags: ['npm-v*']`")
    if not any(DRY_RUN_LINE in line for line in lines):
        errors.append(f"{name}: missing `{DRY_RUN_LINE}` for the manual run")
    if not any(PACKAGE in line and "npm-v" in line and "GITHUB_REF_NAME" in line
               for line in lines):
        errors.append(f"{name}: missing tag/version check against {PACKAGE}")
    return errors


def check(name: str, text: str) -> list[str]:
    """Return one message, with the file and the line, for each rule the text breaks."""
    lines = text.splitlines()
    errors, jobs = _publish_errors(name, lines)
    for start in sorted(jobs):
        _, end = _block(lines, start)
        if not any(ENVIRONMENT.match(line) for line in lines[start:end]):
            errors.append(f"{name}:{start + 1}: the job that publishes must have "
                          "`environment: npm`")
    return errors + _line_errors(name, lines) + _file_errors(name, lines)


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag check
        if: github.ref_type == 'tag'
        run: |
          TAG_CHECK
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: test
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
""".replace("TAG_CHECK", TAG_CHECK_LINE)


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad files (empty when it works)."""
    failures: list[str] = []
    if check("good.yml", GOOD):
        failures.append(f"good file rejected: {check('good.yml', GOOD)}")
    cases = {
        "publish on dispatch": GOOD.replace(
            "if: github.ref_type == 'tag' && startsWith",
            "if: github.event_name == 'workflow_dispatch' && startsWith",
        ).replace("npm publish --provenance --access public",
                  "npm publish --access public"),
        "no environment": GOOD.replace("    environment: npm\n", ""),
        "tag pattern": GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "no tag check": GOOD.replace(TAG_CHECK_LINE, "echo done"),
        "unpinned action": GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683", "@v4"),
    }
    for label, text in cases.items():
        if not check("bad.yml", text):
            failures.append(f"bad file not rejected: {label}")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named in argv."""
    if argv == ["--self-test"]:
        failures = self_test()
        for failure in failures:
            print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
        return 1 if failures else 0
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    errors = check(argv[0], Path(argv[0]).read_text(encoding="utf-8"))
    for error in errors:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
