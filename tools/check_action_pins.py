"""Gate check: workflow action pins are real commit shas, and the known-bad publish pin is gone.

pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b does not exist in the
upstream repository, so the publish job fails with "manifest unknown". Every
`uses: owner/repo@<sha>` line must name a sha of exactly 40 lowercase hex characters.
This check never calls the network.
Run with --self-test to check that the rule rejects a bad pin, a short sha and a good file.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(
    r"^\s*(?:-\s*)?uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[^\s@]*)?)@(\S+)"
)
SHA = re.compile(r"^[0-9a-f]{40}$")


def check(name: str, text: str) -> list[str]:
    """Return one error per line that pins the known-bad sha or uses a non-sha ref."""
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PIN in line:
            errors.append(f"{name}: line {number}: pins the nonexistent {BAD_PIN}")
            continue
        match = USES.match(line)
        if match and not SHA.match(match.group(2)):
            errors.append(
                f"{name}: line {number}: action ref must be a 40 lowercase hex commit sha"
            )
    return errors


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad files (empty when it works)."""
    good_sha = "7245906fb61fa33a13554f9d5fb856fe61758086"
    bad = (
        f"      - uses: {BAD_PIN} # v1.14.3\n",
        (
            "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5\n"
            "      - uses: pypa/gh-action-pypi-publish@34e1148\n"
        ),
    )
    good = (
        (
            f"      - uses: pypa/gh-action-pypi-publish@{good_sha} # v1.14.3\n"
            "      - uses: ./local-action\n"
            "      - run: echo uses: nothing@short\n"
        ),
    )
    failures = [
        f"rule accepted a bad pin: {text.strip()}" for text in bad if not check("bad", text)
    ]
    failures.extend(
        f"rule rejected a good file: {text.strip()}" for text in good if check("good", text)
    )
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check every workflow file."""
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(f"check_action_pins: self-test: {failure}", file=sys.stderr)
        return 1 if failures else 0
    errors: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        errors.extend(check(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(f"check_action_pins: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
