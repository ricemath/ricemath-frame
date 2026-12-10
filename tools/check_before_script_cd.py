"""Gate check: a before-script-linux value must not change the directory outside a subshell.

The maturin action runs the value and then the maturin command in one shell that starts in the
folder given by working-directory. A bare `cd` in the value leaves the shell in another folder, so
maturin cannot find python/pyproject.toml. Put the commands in a subshell ( ... ) instead.
Run with --self-test to check that the rule rejects a bad value and accepts a good one.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
KEY = re.compile(r"^(\s*)(-\s+)?before-script-linux:\s*(.*)$")
CD = re.compile(r"(^|[\s;&|])cd(\s|$)")


def unscoped_cd(lines: list[str], index: int) -> bool:
    """Return True when the value of the key line at index runs cd outside ( ... )."""
    match = KEY.match(lines[index])
    if match is None:
        return False
    indent = len(match.group(1)) + len(match.group(2) or "")
    parts = [match.group(3)]
    for line in lines[index + 1 :]:
        if not line.strip():
            continue
        if len(line) - len(line.lstrip()) <= indent:
            break
        parts.append(line.strip())
    depth = 0
    kept = []
    for char in " ".join(part for part in parts if part):
        if char == "(":
            depth += 1
        elif char == ")":
            depth = max(depth - 1, 0)
        kept.append(" " if depth or char in "()" else char)
    return CD.search("".join(kept)) is not None


def check(name: str, text: str) -> list[str]:
    """Return one error for each before-script-linux value that changes the directory unscoped."""
    lines = text.splitlines()
    return [
        f"{name}: line {number}: before-script-linux runs cd outside a subshell ( ... )"
        for number in range(1, len(lines) + 1)
        if unscoped_cd(lines, number - 1)
    ]


def main() -> int:
    """Run the self-test with --self-test, else check every workflow file."""
    if "--self-test" in sys.argv:
        bad = (
            "    before-script-linux: cd .. && make\n",
            "    before-script-linux: make && cd ..\n",
        )
        good = ("    before-script-linux: ( cd .. && make )\n", "    before-script-linux: make\n")
        failures = [f"unscoped cd not rejected: {x!r}" for x in bad if not check("t.yml", x)]
        failures += [f"scoped value rejected: {x!r}" for x in good if check("t.yml", x)]
        for failure in failures:
            print(f"check_before_script_cd: self-test: {failure}", file=sys.stderr)
        return 1 if failures else 0
    errors: list[str] = []
    for workflow in sorted(WORKFLOWS.glob("*.yml")):
        errors += check(str(workflow), workflow.read_text(encoding="utf-8"))
    for error in errors:
        print(f"check_before_script_cd: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
