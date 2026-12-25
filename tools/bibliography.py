"""Source register of the public functions: check, write, list.

Usage: python3 -I tools/bibliography.py (--check | --write | --list) [--root DIR]

The register is docs/bibliography/works.toml (one table per work) and
docs/bibliography/functions.toml (one table per public function). Standard library only.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

Ctx = dict[str, Any]
Entry = dict[str, Any]

READ_RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "none": "not read; the entry is a name only",
    "via": "not read itself; taken from another work that was read",
    "direct": "read by the author of the entry",
}
BIB_TYPES = {"paper": "article", "book": "book", "report": "techreport"}
BIB_FIELDS = (
    "title",
    "container",
    "volume",
    "issue",
    "pages",
    "publisher",
    "edition",
    "year",
    "doi",
    "url",
)
BIB_NAMES = {"container": "journal"}
PUB_RE = re.compile(r"^(\s*)pub (?:const )?(?:unsafe )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
GAP_HELP = "add `{key}<TAB>reason` to docs/missing-citations.txt"
NO_ENTRY_HELP = "no entry; add it to docs/bibliography/functions.toml or to the gap list"


def read_text(path: Path) -> str:
    """Text of a file, or an empty text when the file does not exist."""
    return Path(path).read_text(encoding="utf-8") if Path(path).is_file() else ""


def load_toml(path: Path) -> dict[str, Any]:
    """Read a TOML file as a dict; give an empty dict when the file does not exist."""
    text = read_text(path)
    return tomllib.loads(text) if text else {}


def read_pairs(path: Path) -> dict[str, str]:
    """Read a file of `name<TAB>reason` lines as a dict."""
    out = {}
    for line in read_text(path).splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            out[name.strip()] = reason.strip()
    return out


def scan_file(path: Path) -> list[tuple[str | None, str, int]]:
    """Public functions of one source file: (type or None, name, line index)."""
    found = []
    current = None
    for number, line in enumerate(read_text(path).splitlines()):
        if line.startswith("#[cfg(test)]"):
            break
        impl = IMPL_RE.match(line)
        if impl and " for " not in line.split("{")[0]:
            current = impl.group(1)
        elif line.startswith("impl"):
            current = None
        match = PUB_RE.match(line)
        if match:
            indent = len(match.group(1))
            found.append((current if indent else None, match.group(2), number))
    return found


def scan_src(root: Path) -> list[dict[str, Any]]:
    """Public functions of src/: dicts with key, file, line, name, typ and stem."""
    pubs = []
    for path in sorted((Path(root) / "src").rglob("*.rs")):
        for typ, name, number in scan_file(path):
            full = f"{typ}::{name}" if typ else name
            pubs.append(
                {
                    "key": full,
                    "file": path,
                    "line": number,
                    "name": full,
                    "typ": typ,
                    "stem": path.stem,
                },
            )
    counts: dict[str, int] = {}
    for pub in pubs:
        counts[pub["name"]] = counts.get(pub["name"], 0) + 1
    for pub in pubs:
        if counts[pub["name"]] > 1:
            pub["key"] = f"{pub['stem']}::{pub['name']}"
    return pubs


def lookup(funcs: dict[str, Entry], key: str) -> Entry | None:
    """Find the entry of a function; a `Type::*` entry covers the plain accessors."""
    if key in funcs:
        return funcs[key]
    typ, sep, _ = key.partition("::")
    return funcs.get(f"{typ}::*") if sep else None


def slug(heading: str) -> str:
    """Give the anchor of a heading (GitHub form)."""
    text = heading.strip().lower()
    text = re.sub(r"[^a-z0-9 _-]", "", text)
    return text.replace(" ", "-")


def method_sections(root: Path, method: str) -> str | None:
    """Body text of the section named by a method link, or None."""
    file_part, _, anchor = method.partition("#")
    lines = read_text(Path(root) / file_part).splitlines()
    for number, line in enumerate(lines):
        if line.startswith("#") and slug(line.lstrip("#")) == anchor:
            body = []
            for later in lines[number + 1 :]:
                if later.startswith("#"):
                    break
                body.append(later)
            return "\n".join(body)
    return None


def is_complete(ctx: Ctx, key: str, seen: tuple[str, ...] = ()) -> bool:
    """Tell if the function is definition or derived with its text, or has a read ref."""
    entry = lookup(ctx["funcs"], key)
    if entry is None or key in seen:
        return False
    kind = entry.get("kind", "")
    if kind == "same-as":
        return is_complete(ctx, entry.get("of", ""), (*seen, key))
    if kind in ("definition", "derived"):
        body = method_sections(ctx["root"], entry.get("method", "")) or ""
        marker = "Definition" if kind == "definition" else "Derivation"
        return re.search(rf"^{marker}:", body, re.MULTILINE) is not None
    return any(
        ref.get("read") in ("direct", "via")
        and ref.get("locator", "missing") not in ("", "missing")
        for ref in entry.get("refs", [])
    )


def load_ctx(root: str | Path) -> Ctx:
    """Read the register, the gap lists and the public functions of src/."""
    base = Path(root)
    bib = base / "docs" / "bibliography"
    return {
        "root": base,
        "works": load_toml(bib / "works.toml"),
        "funcs": load_toml(bib / "functions.toml"),
        "gaps": read_pairs(base / "docs" / "missing-citations.txt"),
        "first": read_pairs(bib / "first-gaps.txt"),
        "pubs": scan_src(base),
    }


def check_one_function(ctx: Ctx, key: str) -> list[str]:
    """Faults of one public function against the gap list."""
    entry = lookup(ctx["funcs"], key)
    done = entry is not None and is_complete(ctx, key)
    gap = GAP_HELP.format(key=key)
    if entry is None and key not in ctx["gaps"]:
        return [f"{key}: {NO_ENTRY_HELP}"]
    if done and key in ctx["gaps"]:
        return [f"{key}: complete; remove it from docs/missing-citations.txt"]
    if entry is not None and not done and key not in ctx["gaps"]:
        return [f"{key}: not complete; {gap}"]
    return []


def check_listing(ctx: Ctx) -> list[str]:
    """Faults of the function list, the gap list and first-gaps.txt."""
    faults = []
    keys = {pub["key"] for pub in ctx["pubs"]}
    for pub in ctx["pubs"]:
        faults.extend(check_one_function(ctx, pub["key"]))
    for name in ctx["gaps"]:
        if name not in ctx["first"]:
            faults.append(f"{name}: in the gap list but not in docs/bibliography/first-gaps.txt")
        if name not in keys:
            faults.append(f"{name}: in the gap list but not a public function of src/")
    typs = {pub["typ"] for pub in ctx["pubs"] if pub["typ"]}
    for name in ctx["funcs"]:
        wild = name.endswith("::*") and name[:-3] in typs
        if name not in keys and not wild:
            faults.append(f"{name}: in functions.toml but not a public function of src/")
    return faults


def check_ref(ctx: Ctx, name: str, ref: Entry) -> list[str]:
    """Faults of one ref of a function."""
    faults = []
    work = ref.get("work", "")
    if work not in ctx["works"]:
        faults.append(f"{name}: ref names the work `{work}`; add [{work}] to works.toml")
    read = ref.get("read", "")
    if read not in READ_RANK:
        faults.append(f"{name}: ref of `{work}` needs read = direct, via or none")
    if read == "via" and ref.get("via", "") not in ctx["works"]:
        faults.append(f"{name}: ref of `{work}` has read = via; write `via` = the work read")
    if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
        faults.append(f"{name}: ref of `{work}` is {read} and needs a locator")
    return faults


def check_entry(ctx: Ctx, name: str, entry: Entry) -> list[str]:
    """Faults of one entry of functions.toml."""
    faults = []
    if entry.get("kind", "") == "same-as":
        known = {pub["key"] for pub in ctx["pubs"]}
        if entry.get("of", "") not in known:
            faults.append(f"{name}: same-as needs `of` = a public function")
        if entry.get("refs"):
            faults.append(f"{name}: a same-as entry has no refs")
        return faults
    method = entry.get("method", "")
    if not method or method_sections(ctx["root"], method) is None:
        faults.append(f"{name}: method heading `{method}` is missing; write it in docs/methods/")
    for ref in entry.get("refs", []):
        faults.extend(check_ref(ctx, name, ref))
    return faults


def check_entries(ctx: Ctx) -> list[str]:
    """Faults of all entries."""
    faults = []
    for name, entry in ctx["funcs"].items():
        faults.extend(check_entry(ctx, name, entry))
    return faults


def best_read(ctx: Ctx, work: str) -> str:
    """Give the highest read state that the register has for a work."""
    best = "none"
    for entry in ctx["funcs"].values():
        for ref in entry.get("refs", []):
            if ref.get("work") == work and READ_RANK.get(ref.get("read"), 0) > READ_RANK[best]:
                best = ref["read"]
    return best


def check_spec_cite(ctx: Ctx, file: str, work: str, read: str | None) -> list[str]:
    """Faults of one spec citation that names a work."""
    if work not in ctx["works"]:
        return [f"spec/{file}: citation names the work `{work}`; add it to works.toml"]
    if READ_RANK.get(read or "none", 0) > READ_RANK[best_read(ctx, work)]:
        return [f"spec/{file}: read = {read} for `{work}` says more than the register; lower it"]
    return []


def check_specs(ctx: Ctx) -> list[str]:
    """Faults of the `work:` keys of the spec citations."""
    faults = []
    for path in sorted((ctx["root"] / "spec").glob("*.yaml")):
        work = read = None
        for line in [*read_text(path).splitlines(), "- end:"]:
            text = line.strip()
            if text.startswith("- ") and work is not None:
                faults.extend(check_spec_cite(ctx, path.name, work, read))
                work = read = None
            if text.startswith("work:"):
                work = text[5:].strip().strip('"')
            if text.startswith("read:"):
                read = text[5:].strip().strip('"')
    return faults


def author_line(work: Entry) -> str:
    """Give the authors of a work as one text."""
    names = work.get("authors", [])
    return ", ".join(names) if names else "no author"


def describe_work(key: str, work: Entry) -> str:
    """One line that describes a work."""
    parts = [author_line(work), f"{work.get('title', '')}", str(work.get("year", ""))]
    parts.extend(
        f"{field} {work[field]}"
        for field in ("container", "volume", "issue", "pages", "publisher", "edition")
        if work.get(field)
    )
    if work.get("doi"):
        parts.append(f"doi {work['doi']}")
    return f"{key} ({work.get('kind', '')}): " + "; ".join(parts)


def make_bib(ctx: Ctx) -> str:
    """Make the BibTeX file of the works."""
    out = []
    for key, work in ctx["works"].items():
        out.append(f"@{BIB_TYPES.get(work.get('kind', ''), 'misc')}{{{key},")
        out.append("  author = {" + " and ".join(work.get("authors", [])) + "},")
        out.extend(
            f"  {BIB_NAMES.get(field, field)} = {{{work[field]}}},"
            for field in BIB_FIELDS
            if work.get(field) not in (None, "")
        )
        out.extend(["}", ""])
    return "\n".join(out)


def users_of(ctx: Ctx, work_key: str) -> list[str]:
    """List the functions whose refs name a work."""
    return [
        name
        for name, entry in ctx["funcs"].items()
        if any(ref.get("work") == work_key for ref in entry.get("refs", []))
    ]


def make_page(ctx: Ctx) -> str:
    """Make the page docs/pages/bibliography.md."""
    out = ["# Bibliography", "", "Each work of the register and the functions that name it.", ""]
    for key, work in ctx["works"].items():
        users = users_of(ctx, key)
        used = ", ".join(f"`{u}`" for u in users) if users else "no function yet"
        out.extend(
            [
                f"## {key}",
                "",
                describe_work(key, work),
                "",
                f"Checked: {work.get('checked', 'no')}",
                "",
                f"Read state: {READ_WORDS[best_read(ctx, key)]}.",
                "",
                f"Used by: {used}.",
                "",
            ],
        )
    return "\n".join(out)


def ref_lines(ctx: Ctx, entry: Entry) -> list[str]:
    """Make the lines of the `# References` section of one function."""
    if entry.get("kind") == "same-as":
        return [f"- Same method as `{entry.get('of', '')}`."]
    lines = [f"- Method: {entry.get('method', '').replace('#', ', section ')}."]
    lines.append(f"- Kind: {entry.get('kind', '')}.")
    for ref in entry.get("refs", []):
        work = ctx["works"].get(ref.get("work", ""), {})
        lines.append(
            f"- {ref.get('role', '')}: {author_line(work)}, {work.get('title', '')}, "
            f"locator {ref.get('locator', 'missing')}; read: {ref.get('read', 'none')}.",
        )
    return lines


def edit_doc(lines: list[str], index: int, new: list[str]) -> None:
    """Put the References section at the end of the doc block above lines[index]."""
    end = index - 1
    while end >= 0 and lines[end].lstrip().startswith("#["):
        end -= 1
    if end < 0 or not lines[end].lstrip().startswith("///"):
        return
    start = end
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    indent = lines[end][: len(lines[end]) - len(lines[end].lstrip())]
    texts = ["", "# References", *new]
    block = [f"{indent}/// {text}" if text else f"{indent}///" for text in texts]
    marks = [n for n in range(start, end + 1) if lines[n].strip() == "/// # References"]
    cut = marks[0] if marks else end + 1
    if cut > start and lines[cut - 1].strip() == "///":
        cut -= 1
    lines[cut : end + 1] = block


def make_rustdoc(ctx: Ctx) -> dict[Path, str]:
    """Map of source path to the new text, with the References sections."""
    result = {}
    by_file: dict[Path, list[dict[str, Any]]] = {}
    for pub in ctx["pubs"]:
        by_file.setdefault(pub["file"], []).append(pub)
    for path, pubs in by_file.items():
        lines = read_text(path).split("\n")
        for pub in sorted(pubs, key=lambda p: -p["line"]):
            entry = lookup(ctx["funcs"], pub["key"])
            if entry is not None:
                edit_doc(lines, pub["line"], ref_lines(ctx, entry))
        result[path] = "\n".join(lines)
    return result


def sources_line(ctx: Ctx, key: str, entry: Entry) -> str:
    """Make the Sources line of one function for docs/pages/functions.md."""
    if entry.get("kind") == "same-as":
        return f"- **Sources:** same method as `{entry.get('of', '')}`."
    works = [ref.get("work", "") for ref in entry.get("refs", [])]
    done = "complete" if is_complete(ctx, key) else "not complete"
    cited = ", ".join(works) if works else "none named"
    return f"- **Sources:** {cited}; method in {entry.get('method', '')}; record {done}."


def make_functions_page(ctx: Ctx) -> str | None:
    """Make docs/pages/functions.md with a Sources line for each function."""
    path = ctx["root"] / "docs" / "pages" / "functions.md"
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8").split("\n")
    lines = [ln for ln in text if not ln.startswith("- **Sources:**")]
    heads = {ln[4:].strip(): n for n, ln in enumerate(lines) if ln.startswith("### ")}
    for pub in sorted(ctx["pubs"], key=lambda p: -heads.get(p["key"], -1)):
        entry = lookup(ctx["funcs"], pub["key"])
        if entry is None or pub["key"] not in heads:
            continue
        end = heads[pub["key"]] + 1
        while end < len(lines) and not lines[end].startswith("#"):
            end += 1
        while lines[end - 1].strip() == "":
            end -= 1
        lines.insert(end, sources_line(ctx, pub["key"], entry))
    return "\n".join(lines)


def counts(ctx: Ctx) -> tuple[int, int]:
    """Count the public functions and the complete ones."""
    total = len(ctx["pubs"])
    done = sum(1 for pub in ctx["pubs"] if is_complete(ctx, pub["key"]))
    return total, done


def readme_line(ctx: Ctx) -> str:
    """Make the one README line with the true counts and a link."""
    total, done = counts(ctx)
    return (
        f"Sources: {done} of {total} public functions have a complete source and method record; "
        "the rest are in docs/missing-citations.txt; "
        "see [the bibliography]"
        "(https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/bibliography.md)."
    )


def make_readme(ctx: Ctx) -> str | None:
    """README.md with the Sources line after the language line."""
    path = ctx["root"] / "README.md"
    if not path.is_file():
        return None
    lines: list[str] = []
    for ln in path.read_text(encoding="utf-8").split("\n"):
        if ln.startswith("Sources: "):
            if lines and not lines[-1].strip():
                lines.pop()
            continue
        lines.append(ln)
    at = next((n for n, ln in enumerate(lines) if ln.startswith("**Languages:**")), 0)
    end = next((n for n in range(at + 2, len(lines)) if not lines[n].strip()), len(lines))
    lines[end:end] = ["", readme_line(ctx)]
    return "\n".join(lines)


def outputs(ctx: Ctx) -> dict[Path, str]:
    """Map of path to the text that --write gives."""
    root = ctx["root"]
    out = {
        root / "docs" / "bibliography" / "works.bib": make_bib(ctx),
        root / "docs" / "pages" / "bibliography.md": make_page(ctx),
    }
    out.update(make_rustdoc(ctx))
    page = make_functions_page(ctx)
    if page is not None:
        out[root / "docs" / "pages" / "functions.md"] = page
    readme = make_readme(ctx)
    if readme is not None:
        out[root / "README.md"] = readme
    return out


def check_written(ctx: Ctx) -> list[str]:
    """Faults for each written file that differs from the output of --write."""
    return [
        f"{path.relative_to(ctx['root'])}: differs from the output of --write; run --write"
        for path, text in outputs(ctx).items()
        if read_text(path) != text
    ]


def run_check(ctx: Ctx) -> int:
    """Run every check; print each fault; give the exit code."""
    faults = check_listing(ctx) + check_entries(ctx) + check_specs(ctx) + check_written(ctx)
    for fault in faults:
        print(f"bibliography: {fault}", file=sys.stderr)
    if not faults:
        total, done = counts(ctx)
        print(f"bibliography: ok ({done} of {total} functions complete)")
    return 1 if faults else 0


def run_write(ctx: Ctx) -> int:
    """Write the generated files."""
    for path, text in outputs(ctx).items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


def run_list(ctx: Ctx) -> int:
    """Print the key of each public function."""
    for pub in ctx["pubs"]:
        print(pub["key"])
    return 0


def main(argv: list[str]) -> int:
    """Entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true")
    group.add_argument("--write", action="store_true")
    group.add_argument("--list", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args(argv)
    ctx = load_ctx(args.root)
    if args.write:
        return run_write(ctx)
    return run_list(ctx) if args.list else run_check(ctx)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
