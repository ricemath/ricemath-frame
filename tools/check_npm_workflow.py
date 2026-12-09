"""Gate check: npm.yml publishes only on tag npm-v<version>, from environment npm.

A publish without --dry-run needs a tag guard and `environment: npm` in its job. Tags are
npm-v*. The tag/version check and the manual dry run must exist. Action pins are checked by
check_action_pins.check (reused, not copied).
Usage: check_npm_workflow.py FILE, or check_npm_workflow.py --self-test. Standard library only.
"""

import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import check_action_pins

PUBLISH = re.compile(r"\bnpm\s+publish\b")
ENVIRONMENT = re.compile(r"^\s+environment:\s*npm\s*$")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAG_ENTRY = re.compile(r"^\s*tags:\s*\[\s*['\"]?([^'\"\],]*)")
TAG_GUARD = "github.ref_type == 'tag'"
TAG_CHECK = "npm-v"
DRY_RUN = "npm publish --dry-run --access public"
PACKAGE = "wasm/js/package.json"


def _job_bounds(lines: list[str], index: int) -> tuple[int, int]:
    """Return the first and last line index of the job that holds lines[index]."""
    start = max((n for n in range(index + 1) if JOB.match(lines[n])), default=0)
    end = next((n for n in range(start + 1, len(lines)) if JOB.match(lines[n])), len(lines))
    return start, end


def check(name: str, text: str) -> list[str]:
    """Return one message, with the file and the line, for each rule the text breaks."""
    lines = text.splitlines()
    errors: list[str] = []
    checked: set[int] = set()
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not PUBLISH.search(line) or "--dry-run" in line:
            continue
        start, end = _job_bounds(lines, number - 1)
        block = lines[start:end]
        if TAG_GUARD not in "\n".join(block):
            errors.append(f"{name}:{number}: npm publish without --dry-run can run on "
                          "workflow_dispatch (it needs github.ref_type == 'tag')")
        if start not in checked and not any(ENVIRONMENT.match(b) for b in block):
            errors.append(f"{name}:{start + 1}: the job that publishes needs `environment: npm`")
        checked.add(start)
    for number, line in enumerate(lines, 1):
        tag = TAG_ENTRY.match(line)
        if tag and tag.group(1).strip() != "npm-v*":
            errors.append(f"{name}:{number}: tag pattern must be npm-v*")
    if not any(TAG_ENTRY.match(line) for line in lines):
        errors.append(f"{name}: no tags trigger: the publish needs `tags: ['npm-v*']`")
    if not any(DRY_RUN in line for line in lines):
        errors.append(f"{name}: missing `{DRY_RUN}` for the manual run")
    if not any(PACKAGE in line and TAG_CHECK in line and "GITHUB_REF_NAME" in line
               for line in lines):
        errors.append(f"{name}: missing tag/version check against {PACKAGE}")
    return errors + check_action_pins.check(name, text)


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
          test "$GITHUB_REF_NAME" = "npm-v$(node -p "require('./wasm/js/package.json').version")"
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
"""


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad files (empty when it works)."""
    failures = [f"good file rejected: {check('good.yml', GOOD)}"] if check("good.yml", GOOD) else []
    cases = {
        "publish on dispatch": GOOD.replace(
            "if: github.ref_type == 'tag' && startsWith",
            "if: github.event_name == 'workflow_dispatch' && startsWith"),
        "no environment": GOOD.replace("    environment: npm\n", ""),
        "tag pattern": GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "no tag check": GOOD.replace("require('./wasm/js/package.json')", "x"),
        "unpinned action": GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683", "@v4"),
    }
    failures += [f"bad file not rejected: {label}"
                 for label, text in cases.items() if not check("bad.yml", text)]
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
    errors = check(argv[0], pathlib.Path(argv[0]).read_text(encoding="utf-8"))
    for error in errors:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
