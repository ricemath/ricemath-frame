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


def value_of(lines: list[str], index: int) -> str:
    """Return the text of the value that starts on the key line at index (folded or plain)."""
    match = KEY.match(lines[index])
    indent = len(match.group(1)) + (len(match.group(2)) if match.group(2) else 0)
    parts = [match.group(3)]
    for line in lines[index + 1 :]:
        if not line.strip():
            continue
        if len(line) - len(line.lstrip()) <= indent:
            break
        parts.append(line.strip())
    return " ".join(part for part in parts if part)


def outside_subshell(command: str) -> str:
    """Return the command with the text inside ( ... ) blanked out."""
    out = []
    depth = 0
    for char in command:
        if char == "(":
            depth += 1
            out.append(" ")
        elif char == ")":
            depth = max(depth - 1, 0)
            out.append(" ")
        else:
            out.append(" " if depth else char)
    return "".join(out)


def check(name: str, text: str) -> list[str]:
    """Return one error for each before-script-linux value that changes the directory unscoped."""
    lines = text.splitlines()
    return [
        f"{name}: line {number}: before-script-linux changes the directory with cd outside a subshell"
        for number, line in enumerate(lines, 1)
        if KEY.match(line)
        and CD.search(outside_subshell(value_of(lines, number - 1)))
    ]


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad values (empty when it works)."""
    bad = (
        "    before-script-linux: cd .. && make\n",
        "    before-script-linux: make && cd ..\n",
    )
    good = (
        "    before-script-linux: ( cd .. && make )\n",
        "    before-script-linux: make\n",
    )
    failures = [f"unscoped cd not rejected: {x!r}" for x in bad if not check("t.yml", x)]
    failures += [f"scoped value rejected: {x!r}" for x in good if check("t.yml", x)]
    return failures


def main() -> int:
    """Run the self-test with --self-test, else check every workflow file."""
    if "--self-test" in sys.argv:
        failures = self_test()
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
