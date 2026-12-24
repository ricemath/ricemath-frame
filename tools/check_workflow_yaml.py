"""Gate check: every workflow file is valid YAML and has a `jobs` mapping.

Usage: check_workflow_yaml.py FOLDER   (reads each .yml and .yaml file of the folder)
       check_workflow_yaml.py --self-test
A program line at column 1 inside a `run: |` block ends the block, so GitHub cannot read the file.
PyYAML reads the key `on` as True; that is not an error.
"""

import pathlib
import sys

import yaml

HEAD = "jobs:\n  a:\n    steps:\n      - run: |\n          python3 -c 'import sys\n"
BAD_TEXT = HEAD + "print(sys.argv)'\n"
GOOD_TEXT = HEAD + "          print(sys.argv)'\n"


def check(name: str, text: str) -> list[str]:
    """Return one message (file, line, reason) when the text is not a workflow, else nothing."""
    try:
        data = yaml.safe_load(text)
    except yaml.YAMLError as error:
        mark = getattr(error, "problem_mark", None)
        line = mark.line + 1 if mark else 0
        reason = getattr(error, "problem", None) or str(error)
        return [f"{name}: line {line}: {reason}"]
    if not isinstance(data, dict) or not isinstance(data.get("jobs"), dict):
        return [f"{name}: line 1: no jobs mapping"]
    return []


def self_test() -> list[str]:
    """Return the failures of the rule on a bad and a good text (empty when it works)."""
    failures = []
    bad = check("bad.yml", BAD_TEXT)
    if not bad or "line 6" not in bad[0]:
        failures.append(f"column 1 program line not refused with its line: {bad}")
    if check("good.yml", GOOD_TEXT):
        failures.append("indented form refused")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or check the folder; return the exit status."""
    if argv == ["--self-test"]:
        failures = self_test()
        for failure in failures:
            print(failure)
        return 1 if failures else 0
    if len(argv) != 1:
        print("usage: check_workflow_yaml.py FOLDER | --self-test")
        return 2
    errors = []
    folder = pathlib.Path(argv[0])
    for path in sorted([*folder.glob("*.yml"), *folder.glob("*.yaml")]):
        errors += check(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
