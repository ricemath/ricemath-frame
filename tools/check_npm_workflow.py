"""Gate check: the npm workflow publishes only on a tag npm-v<version>, from environment npm.

Rules, checked line by line in .github/workflows/npm.yml:
1. A step that runs `npm publish` without `--dry-run` must run only for a tag
   (`github.ref_type == 'tag'`), so it never runs on workflow_dispatch.
2. A job that runs such a publish must have `environment: npm`.
3. Every `tags:` entry of the workflow must be `npm-v*`.
4. The workflow must check that the tag is `npm-v` plus the version of wasm/js/package.json.
5. The workflow must run `npm publish --dry-run --access public` (the manual run).
6. Every `uses:` line must pin the action by a 40-character commit sha.

Usage: check_npm_workflow.py FILE, or check_npm_workflow.py --self-test.
Standard library only.
"""

import re
import sys
from pathlib import Path

PUBLISH = re.compile(r"\bnpm\s+publish\b")
DRY_RUN = re.compile(r"--dry-run\b")
TAG_RUN_ONLY = re.compile(r"github\.ref_type\s*==\s*'tag'")
ENVIRONMENT = re.compile(r"^\s{4}environment:\s*npm\s*$")
TAG_ENTRY = re.compile(r"^\s*tags:\s*\[\s*['\"]?([^'\"\],]*)['\"]?\s*\]")
TAG_CHECK = re.compile(r"(GITHUB_REF_NAME|github\.ref_name)")
PACKAGE_JSON = re.compile(r"wasm/js/package\.json")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
PINNED = re.compile(r"@[0-9a-fA-F]{40}(?![0-9a-fA-F])")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^(\s*)- ")
JOB_IF = re.compile(r"^    if:\s*(.*)$")
STEP_IF = re.compile(r"^        if:\s*(.*)$")
DRY_RUN_LINE = re.compile(r"npm publish --dry-run --access public")
TAG_CHECK = re.compile(r"GITHUB_REF_NAME|github\.ref_name")
TAG_CHECK_LINE = (
    'test "$GITHUB_REF_NAME" = "npm-v$(node -p "'
    "require('./wasm/js/package.json').version"
    '")"'
)


def _is_comment(line: str) -> bool:
    return line.lstrip().startswith("#")


def _job_of(lines: list[str], index: int) -> int:
    """Return the line index of the job header that holds the line at index (0 if none)."""
    for number in range(index, -1, -1):
        if JOB.match(lines[number]):
            return number
    return 0


def _step_start(lines: list[str], index: int) -> int:
    """Return the line index of the step (the `- ` line) that holds the line at index."""
    for number in range(index, -1, -1):
        if STEP.match(lines[number]):
            return number
        if JOB.match(lines[number]):
            break
    return index


def _condition(lines: list[str], start: int, end: int, key: re.Pattern[str]) -> str:
    """Return the if: text, at the indent of key, between start and end (exclusive)."""
    for line in lines[start:end]:
        match = key.match(line)
        if match:
            return match.group(1)
    return ""


def _publish_errors(name: str, lines: list[str]) -> list[str]:
    """Return the errors of the publish steps that can run without a tag, and of their jobs."""
    errors: list[str] = []
    publish_jobs: set[int] = set()
    for number, line in enumerate(lines, 1):
        if _is_comment(line) or not PUBLISH.search(line) or DRY_RUN.search(line):
            continue
        index = number - 1
        job_index = _job_of(lines, index)
        publish_jobs.add(job_index)
        start = _step_start(lines, index)
        condition = _condition(lines, start, index + 1, STEP_IF)
        job_condition = _condition(lines, job_index, start, JOB_IF)
        if not (TAG_RUN_ONLY.search(condition) or TAG_RUN_ONLY.search(job_condition)):
            errors.append(
                f"{name}:{number}: npm publish without --dry-run can run on workflow_dispatch "
                "(its step or job must require github.ref_type == 'tag')"
            )
    for job_index in sorted(publish_jobs):
        end = len(lines)
        for number in range(job_index + 1, len(lines)):
            if JOB.match(lines[number]):
                end = number
                break
        if not any(ENVIRONMENT.match(line) for line in lines[job_index:end]):
            errors.append(
                f"{name}:{job_index + 1}: the job that publishes must have `environment: npm`"
            )
    return errors


def _line_errors(name: str, lines: list[str]) -> list[str]:
    """Return the errors of single lines: the tag pattern and the action pins."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        tag = TAG_ENTRY.match(line)
        if tag and tag.group(1).strip() != "npm-v*":
            errors.append(
                f"{name}:{number}: tag pattern must be npm-v* (found {tag.group(1).strip()!r})"
            )
        match = USES.match(line)
        if match and not PINNED.search(match.group(1)):
            errors.append(f"{name}:{number}: action must be pinned by a 40-character commit sha")
    return errors


def _is_tag_check(line: str) -> bool:
    """Return True when the line compares the tag with the version of wasm/js/package.json."""
    return not _is_comment(line) and bool(
        TAG_CHECK.search(line) and PACKAGE_JSON.search(line) and "npm-v" in line
    )


def _has_line(lines: list[str], pattern: re.Pattern[str]) -> bool:
    """Return True when a line that is not a comment matches the pattern."""
    return any(pattern.search(line) for line in lines if not _is_comment(line))


def check(name: str, text: str) -> list[str]:
    """Return one message, with the file and the line, for each rule the text breaks."""
    lines = text.splitlines()
    errors = _publish_errors(name, lines) + _line_errors(name, lines)
    if not any(TAG_ENTRY.match(line) for line in lines):
        errors.append(f"{name}: no tags trigger: the publish needs `tags: ['npm-v*']`")
    if not _has_line(lines, DRY_RUN_LINE):
        errors.append(
            f"{name}: missing `npm publish --dry-run --access public` for the manual run"
        )
    if not any(_is_tag_check(line) for line in lines):
        errors.append(
            f"{name}: missing tag/version check (the tag must be npm-v plus the version of "
            "wasm/js/package.json)"
        )
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag must be npm-v plus the version of wasm/js/package.json
        if: github.ref_type == 'tag'
        run: |
          {TAG_CHECK}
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
""".replace("{TAG_CHECK}", TAG_CHECK_LINE)


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad files (empty when it works)."""
    failures: list[str] = []
    if check("good.yml", GOOD):
        failures.append(f"good file rejected: {check('good.yml', GOOD)}")

    cases = {
        "publish on dispatch": GOOD.replace(
            "if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
            "if: startsWith(github.ref_name, 'npm-v') || github.event_name == 'workflow_dispatch'",
        ),
        "no environment": GOOD.replace("    environment: npm\n", ""),
        "tag pattern": GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "no tag check": GOOD.replace(TAG_CHECK_LINE, "echo done"),
        "unpinned action": GOOD.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
            "actions/checkout@v4",
        ),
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
