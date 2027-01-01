"""Check the plain-language pages of the repository. Use --self-test to test the checker."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-frame/blob/main/"
ITEMS = (
    "Rust|README.md,Go|go/README.md,Python|python/README.md,"
    "JavaScript and TypeScript|wasm/js/README.md,C|docs/c-api.md,COBOL|cobol/README.md,"
    "R|r/README.md,Perl|docs/perl.md,"
    "Java|java/README.md,Ada|docs/ada.md,Kotlin|kotlin/README.md,Fortran|fortran/README.md,"
    "MATLAB and Octave|docs/matlab.md,"
    "C# and .NET|csharp/README.md,Excel|docs/excel.md,PHP|php/README.md,Swift|swift/README.md,"
    "Visual Basic|vb/README.md"
)
LINKS = []
for item in ITEMS.split(","):
    name, to = item.split("|")
    LINKS.append(f"[{name}]({B}{to})")
LANGUAGES = "**Languages:** " + " | ".join(LINKS)
MARKER = "<!-- user-page -->"
LIC = f"[MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE)"
FOOTER = [
    "---",
    (
        "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
        "who makes this library."
    ),
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the " + LIC + ", at your option.",
    MARKER,
]
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PREP = "<!-- package: in preparation -->"
PLAIN = "**In plain words:**"
TECH = "## Technical notes"
FN = "docs/pages/functions.md"
GUIDE = "numbers-with-an-uncertainty.md"
CHECKED = ["docs/ada.md"]


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(root: Path) -> list[str]:
    """Return the public function names that the crate root re-exports."""
    text = (root / "src/lib.rs").read_text()
    # Generated forms inherit the pages and language coverage of their plain function.
    generated = {
        name
        for path in (root / "src/generated").rglob("*.rs")
        for name in re.findall(r"^pub (?:const )?fn (\w+)", path.read_text(), re.MULTILINE)
    }
    names = []
    for body in re.findall(r"^pub use [\w:]+::\{?([^;]*?)\}?;", text, re.MULTILINE):
        names += [n.strip() for n in body.split(",") if re.fullmatch(r"[a-z][a-z0-9_]*", n.strip())]
    return [name for name in names if name not in generated]


def header_name(line: str) -> str:
    """Return the normalized first word of a header line."""
    words = line.lstrip("# ").replace("`", "").split("(")[0].split()
    return norm(words[0]) if words else ""


def read_sections(text: str) -> dict[str, str]:
    """Map each ### header to its In plain words line ("" if there is none)."""
    out: dict[str, str] = {}
    cur = None
    for line in text.splitlines():
        if line.startswith("### "):
            cur = header_name(line)
            out[cur] = ""
        elif line.startswith("#"):
            cur = None
        elif cur and line.startswith(PLAIN) and len(line) > len(PLAIN) + 1:
            out[cur] = line
    return out


def check_page(rel: str, text: str, funcs: list[str], plain: dict[str, str]) -> list[str]:
    """Check one page that has the user-page line."""
    lines = text.splitlines()
    if MARKER not in lines:
        return []
    faults = []
    if LANGUAGES not in lines:
        faults.append(f"{rel}: Languages line missing or changed")
    faults += [f"{rel}: footer text missing: {x[:40]}" for x in FOOTER if x not in lines]
    special = Path(rel).name in ("functions.md", "under-construction.md", GUIDE)
    if not special and "## Release notes" not in lines:
        faults.append(f"{rel}: ## Release notes missing")
    head = text.split(TECH, maxsplit=1)[0]
    faults += [f"{rel}: banned text: {b}" for b in BANNED if b in head]
    if special or PREP in lines:
        return faults
    out: set[str] = set()
    for line in lines:
        if line.startswith("Not in this language:"):
            out |= {norm(n.strip(" `.")) for n in line.split(":", 1)[1].split(",")}
    heads = {header_name(x) for x in lines if x.startswith("#")}
    for f in funcs:
        n = norm(f)
        has = n in heads or "new" + n in heads
        if not has and n not in out:
            faults.append(f"{rel}: function {f} is not documented and not in Not in this language")
        elif has and plain.get(n) and plain[n] not in lines:
            faults.append(f"{rel}: In plain words paragraph of {f} differs from functions.md")
    return faults


def check(root: Path) -> list[str]:
    """Return the list of faults of the tree at root."""
    funcs = root_functions(root)
    fpath = root / FN
    if not fpath.exists():
        return [FN + ": missing"]
    plain = read_sections(fpath.read_text())
    faults = []
    for f in funcs:
        if norm(f) not in plain:
            faults.append(f"{FN}: no ### header for {f}")
        elif not plain[norm(f)]:
            faults.append(f"{FN}: no In plain words paragraph for {f}")
    found = list((root / "docs").glob("*.md")) + list((root / "docs/pages").glob("*.md"))
    pages = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    pages += ["r/README.md", "cobol/README.md"]
    pages += ["fortran/README.md", "java/README.md", "csharp/README.md"]
    pages += ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
    pages += ["docs/guide/" + GUIDE]
    pages += sorted(str(p.relative_to(root)) for p in found)
    for rel in dict.fromkeys(pages):
        if (root / rel).exists():
            faults += check_page(rel, (root / rel).read_text(), funcs, plain)
    for rel in CHECKED:
        if (root / rel).exists() and MARKER not in (root / rel).read_text().splitlines():
            faults.append(f"{rel}: the user-page line is missing, so the page is not checked")
    return faults


def self_test() -> int:
    """Run the checker on small trees: one good tree and one tree for each fault."""
    fn = "# t\n\n### rafter_length\n\n" + PLAIN + " Tells you a length.\n\n"
    fn2 = fn + "### other_fn\n\n" + PLAIN + " Other.\n"
    page = f"# P\n{LANGUAGES}\n### RafterLength\n{PLAIN} Tells you a length.\n## Release notes\n"
    page += "\n".join(FOOTER) + "\n"
    go = page.replace("RafterLength", "NewRafterLength") + "Not in this language: other_fn\n"
    prep = f"# K\n{LANGUAGES}\n{PREP}\nThe Kotlin package is in preparation.\n## Release notes\n"
    prep += "No release yet.\n" + "\n".join(FOOTER) + "\n"
    cases = {
        "good": (fn, page, True),
        "go prefix and not-in-language": (fn2, go, True),
        "banned text after technical notes": (fn, page + TECH + "\nmutants\n", True),
        "missing section": (fn.replace("### rafter_length", "### x"), page, False),
        "changed words": (fn, page.replace("a length", "a size"), False),
        "missing footer": (fn, page.replace(FOOTER[1], ""), False),
        "banned text": (fn, page.replace("# P", "# P mutants"), False),
        "missing languages line": (fn, page.replace(LANGUAGES, ""), False),
        "missing release notes": (fn, page.replace("## Release notes", ""), False),
        "ada page with the line": (fn, page, True),
        "ada page without the line": (fn, page.replace(MARKER, ""), False),
        "function left out of the second page": (fn2, page, False),
        "language page in preparation": (fn, page, True, prep),
        "in preparation, no languages line": (fn, page, False, prep.replace(LANGUAGES, "")),
        "language page without the line and no function": (fn, page, False, prep.replace(PREP, "")),
    }
    bad = 0
    for name, (functions, readme, ok, *extra) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            exports = "rafter_length, other_fn" if "other_fn" in functions else "rafter_length"
            (root / "src/lib.rs").write_text("pub use a::{" + exports + "};\n")
            (root / FN).write_text(functions)
            (root / "README.md").write_text(readme)
            if extra:
                for lang in ("kotlin", "php", "swift", "vb"):
                    (root / lang).mkdir()
                    (root / lang / "README.md").write_text(extra[0])
            if name.startswith("ada page"):
                (root / "docs/ada.md").write_text(readme)
            faults = check(root)
            if (not faults) != ok:
                print(f"self-test FAILED: {name}: {faults}")
                bad += 1
    print("self-test failed" if bad else "self-test ok")
    return 1 if bad else 0


def main() -> int:
    """Check the repository, or run the self-test."""
    if "--self-test" in sys.argv:
        return self_test()
    faults = check(Path(__file__).resolve().parent.parent)
    print("\n".join("check_pages: " + f for f in faults))
    print("check_pages: " + ("FAILED" if faults else "ok"))
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
