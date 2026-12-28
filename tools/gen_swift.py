"""Write the Swift wrapper files, the skip list and the function table of the Swift page.

Run from any folder. Use --check to compare the files with the headers and fail on a difference.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_frame.h", "ricemath_frame_uncertain.h")
SRC = ROOT / "swift/Sources/RiceMathFrame"
PAGE = ROOT / "swift/README.md"
SKIP_TSV = ROOT / "swift/not-in-this-package.tsv"
REFERENCE_C = ROOT / "java/src/test/c/reference.c"
REPLAY = ROOT / "swift/tests/RiceMathFrameTests/GeneratedReplay.swift"
BEGIN = "<!-- function table: begin -->"
END = "<!-- function table: end -->"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n"
HAND_WRITTEN = ("rm_frame_error_kind", "rm_frame_error_kind_name", "rm_frame_version")
HAND_WRITTEN += ("rm_frame_note_text",)
KEYWORDS = {"in", "is", "as", "do", "for", "if", "let", "var", "func", "init", "self", "case"}
MODEL_WORDS = ("rm_frame_truss", "rm_frame_frame", "(*")
CONVERT = "Measured(value: {0}.value, stdDev: {0}.std_dev, note: Note(code: {0}.note))"
SKIP_MODEL = "The model structs are not in this release. Use the C library for this call."
SKIP_PROPAGATE = "The array form for other languages. Use the call with Uncertain values."
SKIP_COMBINE = "This call needs a matrix of load cases. Use the C library for this call."
SWIFT_TYPE = {"double": "Double", "float": "Float", "int32_t": "Int32", "size_t": "Int"}
MEASURED = {"rm_measured": "Double", "rm_measured_f32": "Float"}
MEASURED_OUT = {"rm_measured_out": "Double", "rm_measured_out_f32": "Float"}
PROTO = re.compile(r"^(?:int32_t |const char \*)(rm_frame_\w+)\((.*)\);$")
ARRAY = re.compile(r"^(const )?(\w+) (\w+)\[(\d+)\]$")
POINTER = re.compile(r"^(const )?(\w+) \*(\w+)$")
SCALAR = re.compile(r"^(\w+) (\w+)$")


@dataclass
class Param:
    """One C parameter."""

    kind: str
    ctype: str
    name: str
    count: int = 0
    const: bool = False


@dataclass
class Func:
    """One C function."""

    name: str
    params: list[Param] = field(default_factory=list)

    @property
    def is_f32(self) -> bool:
        """Return true for the single-precision form."""
        return self.name.endswith(("_f32", "_f32_u"))

    @property
    def is_u(self) -> bool:
        """Return true for the call with uncertain values."""
        return self.name.endswith("_u")

    @property
    def base(self) -> str:
        """Return the name without the prefix and the form suffixes."""
        name = self.name.removeprefix("rm_frame_").removesuffix("_u")
        return name.removesuffix("_propagate").removesuffix("_f32")


def parse_param(text: str) -> Param:
    """Parse one C parameter text."""
    text = text.strip()
    if "error_detail" in text:
        return Param("detail", "", "detail")
    if any(word in text for word in MODEL_WORDS):
        return Param("model", text, text)
    found = ARRAY.match(text)
    if found:
        kind = "arrin" if found.group(1) else "arrout"
        return Param(kind, found.group(2), found.group(3), int(found.group(4)))
    found = POINTER.match(text)
    if found:
        return Param("ptr", found.group(2), found.group(3), const=bool(found.group(1)))
    found = SCALAR.match(text)
    if found:
        return Param("scalar", found.group(1), found.group(2))
    return Param("model", text, text)


def read_functions() -> list[Func]:
    """Read every function of the headers in file order."""
    funcs = []
    for header in HEADERS:
        text = (ROOT / "capi/include" / header).read_text(encoding="utf-8")
        for line in text.splitlines():
            found = PROTO.match(line)
            if found:
                args = [] if found.group(2) == "void" else found.group(2).split(", ")
                funcs.append(Func(found.group(1), [parse_param(a) for a in args]))
    return funcs


def skip_reason(func: Func) -> str:
    """Return why the function has no Swift call, or an empty text."""
    reason = ""
    if func.name in HAND_WRITTEN:
        reason = "hand"
    elif func.name.endswith("_propagate"):
        reason = SKIP_PROPAGATE
    elif "frame3d_combine" in func.name:
        reason = SKIP_COMBINE
    elif any(p.kind == "model" for p in func.params):
        reason = SKIP_MODEL
    return reason


def camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *tail = name.split("_")
    return head + "".join(word.capitalize() for word in tail)


def label(name: str) -> str:
    """Return the Swift name of a C parameter."""
    word = camel(name)
    return word + "_" if word in KEYWORDS else word


def has_float(func: Func) -> bool:
    """Return true when the Swift signature has a type that differs from the double form."""
    return any(p.ctype in ("float", "rm_measured_f32", "rm_measured_out_f32") for p in func.params)


def swift_name(func: Func) -> str:
    """Return the Swift function name."""
    name = camel(func.base)
    if func.is_u:
        name += "Uncertain"
    if func.is_f32 and not has_float(func):
        name += "F32"
    return name


def element(param: Param) -> str:
    """Return the Swift element type of a parameter."""
    if param.ctype in MEASURED:
        return "Uncertain<" + MEASURED[param.ctype] + ">"
    if param.ctype in MEASURED_OUT:
        return "Measured<" + MEASURED_OUT[param.ctype] + ">"
    return SWIFT_TYPE[param.ctype]


def is_out_pointer(param: Param) -> bool:
    """Return true for a pointer that gives one output value."""
    return param.kind == "ptr" and not param.const and param.name in ("out", "iterations")


def swift_params(func: Func) -> list[Param]:
    """Return the C parameters that stay in the Swift signature."""
    keep = []
    previous = None
    for param in func.params:
        is_len = param.kind == "scalar" and previous and param.name == previous.name + "_len"
        is_scalar_out = is_out_pointer(param)
        pointer_array = param.kind == "ptr" and not is_scalar_out
        if (param.kind in ("arrin", "scalar") and not is_len) or pointer_array:
            keep.append(param)
        previous = param
    return keep


def result_type(func: Func) -> str:
    """Return the Swift result type."""
    for param in func.params:
        if param.kind == "arrout":
            return "[" + element(param) + "]"
        if param.kind == "ptr" and param.name in ("out", "iterations"):
            return element(param) if param.ctype in MEASURED_OUT else SWIFT_TYPE[param.ctype]
    return "Void"


def signature(func: Func) -> str:
    """Return the Swift declaration line of a call."""
    items = []
    for param in swift_params(func):
        kind = element(param)
        if param.kind == "arrin":
            kind = "[" + kind + "]"
        elif param.kind == "ptr":
            kind = ("" if param.const else "inout ") + "[" + kind + "]"
        items.append(f"{label(param.name)}: {kind}")
    result = result_type(func)
    tail = "" if result == "Void" else " -> " + result
    return f"public func {swift_name(func)}({', '.join(items)}) throws{tail}"


def body_prelude(func: Func) -> tuple[list[str], dict[str, str]]:
    """Return the setup lines of a call and the C argument text of each parameter."""
    lines: list[str] = []
    args: dict[str, str] = {}
    for param in func.params:
        word = label(param.name)
        if param.kind == "arrin":
            lines.append(f'try require({word}, count: {param.count}, name: "{param.name}")')
            args[param.name] = word
        elif param.kind == "arrout":
            args[param.name] = "&" + word
            init = f"{param.ctype}()" if param.ctype in MEASURED_OUT else "0"
            kind = c_swift(param)
            lines.append(f"var {word} = [{kind}](repeating: {init}, count: {param.count})")
        elif param.kind == "scalar" and param.ctype in MEASURED:
            raw = "raw" + word.capitalize()
            lines.append(f"let {raw} = {param.ctype}(value: {word}.value, std_dev: {word}.stdDev)")
            args[param.name] = raw
        elif param.kind == "scalar":
            args[param.name] = word
        elif param.kind == "ptr":
            args[param.name] = word if param.const else "&" + word
            if param.name in ("out", "iterations") and not param.const:
                if param.ctype in MEASURED_OUT:
                    lines.append(f"var {word} = {param.ctype}()")
                else:
                    lines.append(f"var {word}: {SWIFT_TYPE[param.ctype]} = 0")
    return lines, args


def c_swift(param: Param) -> str:
    """Return the Swift type of the memory that a C array holds."""
    if param.ctype in MEASURED_OUT:
        return param.ctype
    return SWIFT_TYPE[param.ctype]


def body_args(func: Func, args: dict[str, str]) -> str:
    """Return the C argument list."""
    out = []
    previous = None
    for param in func.params:
        if param.kind == "detail":
            out.append("&detail")
        elif param.kind == "scalar" and previous and param.name == previous.name + "_len":
            out.append(label(previous.name) + ".count")
        else:
            out.append(args[param.name])
        previous = param
    return ", ".join(out)


def body_return(func: Func) -> str:
    """Return the return line of a call, or an empty text."""
    for param in func.params:
        word = label(param.name)
        if param.kind == "arrout" and param.ctype in MEASURED_OUT:
            return f"return {word}.map {{ {CONVERT.format('$0')} }}"
        if param.kind == "ptr" and param.ctype in MEASURED_OUT:
            return "return " + CONVERT.format(word)
        if param.kind == "arrout" or (param.kind == "ptr" and param.name in ("out", "iterations")):
            return "return " + label(param.name)
    return ""


def render(func: Func) -> str:
    """Return the Swift source of one call."""
    lines, args = body_prelude(func)
    call = f"{func.name}({body_args(func, args)})"
    code = [f"/// Calls `{func.name}`.", signature(func) + " {"]
    code += ["    " + line for line in lines]
    code += ["    var detail = rm_frame_error_detail()", f"    let code = {call}"]
    code += ["    try check(code, &detail)"]
    ret = body_return(func)
    if ret:
        code.append("    " + ret)
    code.append("}")
    return "\n".join(code) + "\n"


def groups(funcs: list[Func]) -> dict[str, list[Func]]:
    """Group the wrapped calls by output file."""
    out: dict[str, list[Func]] = {"Plain": [], "PlainF32": [], "Uncertain": [], "UncertainF32": []}
    for func in funcs:
        if skip_reason(func):
            continue
        key = ("Uncertain" if func.is_u else "Plain") + ("F32" if func.is_f32 else "")
        out[key].append(func)
    return out


def source_files(funcs: list[Func]) -> dict[Path, str]:
    """Return each generated Swift file with its text."""
    files = {}
    for key, items in groups(funcs).items():
        text = BANNER + "// Each call wraps one function of the C library.\n\n"
        text += "import CRiceMathFrame\n\n"
        text += "\n".join(render(func) for func in items)
        files[SRC / f"Generated{key}.swift"] = text
    return files


def skip_text(funcs: list[Func]) -> str:
    """Return the text of the skip list."""
    rows = [f"{f.name}\t{skip_reason(f)}\n" for f in funcs if skip_reason(f) not in ("", "hand")]
    return "".join(rows)


UNIT = {
    "e": "force per area", "g": "force per area", "a_shear": "area", "iy": "length^4",
    "iz": "length^4", "j": "length^4", "l": "length", "x": "length", "depth": "length",
    "w": "force per length", "w1": "force per length", "w2": "force per length",
    "p": "force", "p_cr": "force", "alpha": "1 per temperature", "dt": "temperature",
    "dt_grad": "temperature", "start": "[x, y] in length", "end": "[x, y] in length",
    "up": "direction", "q": "6 end forces", "d": "6 end displacements", "fef": "6 end forces",
    "cos": "no unit", "sin": "no unit", "tol": "no unit", "release": "code 0 to 3",
}


def unit_of(base: str, name: str) -> str:
    """Return the unit text of an input of a function."""
    place = base.startswith(("fef_", "section_"))
    special = {
        "a": "length" if place else "area",
        "b": "length" if place else "vector",
        "i": "length^4",
        "m": "force * length",
        "n": "force" if "geometric" in base else (
            "force per length" if "axial" in base or base == "section_forces" else "count"),
        "k1": "force * length per radian",
        "k2": "force * length per radian",
    }
    return special.get(name) or UNIT.get(name, "number")


def result_text(base: str, func: Func) -> str:
    """Return the result text of the table line."""
    outs = [p for p in func.params if p.kind == "arrout"]
    scalar = [p for p in func.params if p.kind == "ptr" and p.name in ("out", "iterations")]
    count = outs[0].count if outs else 0
    text = "no value, the arguments change"
    if scalar:
        text = "one number" + (" (a count)" if scalar[0].ctype == "size_t" else "")
    if base.startswith(("fef_", "released_fixed_end", "spring_fixed_end")):
        text = "6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length"
    elif base.startswith(("section_forces",)):
        text = "[N, V, M] in force, force, force * length"
    elif base.startswith("section_deflection"):
        text = "[u, v] in length"
    elif "stiffness" in base and count:
        side = int(count**0.5)
        text = f"stiffness table, {side} by {side}, in force and length units"
    elif "rotation" in base:
        text = "rotation table, 3 by 3, no unit"
    elif base in ("local_load", "projected_load"):
        text = "[along, across] in force per length"
    return text


def table_text(funcs: list[Func]) -> str:
    """Return the function table of the page."""
    rows: dict[str, list[Func]] = {}
    for func in funcs:
        if func.name not in HAND_WRITTEN:
            rows.setdefault(func.base, []).append(func)
    skipped = {b for b, items in rows.items() if all(skip_reason(f) for f in items)}
    lines = ["| Function | Inputs with units | Result with unit | Forms |", "|---|---|---|---|"]
    for base, items in rows.items():
        first = items[0]
        ins = [p for p in first.params if p.kind in ("arrin", "scalar", "ptr")]
        ins = [p for p in ins if not p.name.endswith("_len") and not is_out_pointer(p)]
        inputs = ", ".join(f"`{p.name}` ({unit_of(base, p.name)})" for p in ins) or "none"
        forms = ["`Double`", "`Float`"]
        if any(f.is_u for f in items):
            forms.append("with `std_dev` (`Uncertain`, `Measured`)")
        if base in skipped:
            forms = ["not in this package, use the C call"]
            inputs = "see the C header"
        name = camel(base) if base not in skipped else base
        result = "see the C header" if base in skipped else result_text(base, first)
        lines.append(f"| `{name}` | {inputs} | {result} | {'; '.join(forms)} |")
    return "\n".join(lines)


def page_text(funcs: list[Func]) -> str:
    """Return the page with the new function table."""
    text = PAGE.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        return text
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return head + BEGIN + "\n" + table_text(funcs) + "\n" + END + tail


DECL = re.compile(r"^(double|float|size_t) (\w+)\[(\d+)\] = \{(.*)\};$")
CALL = re.compile(r"^int status = (rm_frame_\w+)\((.*)\);$")
PRINTED = re.compile(r"printf\(\"\\t%\.17g\", \(double\)(\w+)\[i\]\)")
SWIFT_ARRAY = {"double": "Double", "float": "Float"}


def reference_blocks() -> list[list[str]]:
    """Return the lines of each block of the C reference program."""
    blocks: list[list[str]] = []
    current: list[str] | None = None
    for line in REFERENCE_C.read_text(encoding="utf-8").splitlines():
        if line == "{":
            current = []
        elif line == "}" and current is not None:
            blocks.append(current)
            current = None
        elif current is not None:
            current.append(line)
    return blocks


def number(text: str) -> str:
    """Return a C number as a Swift number."""
    return re.sub(r"(\d)f$", r"\1", text.strip())


def read_block(lines: list[str]) -> tuple[dict[str, tuple[str, list[str]]], re.Match[str] | None]:
    """Return the array declarations and the C call of a block."""
    decls = {}
    call = None
    for line in lines:
        found = DECL.match(line)
        if found:
            decls[found.group(2)] = (found.group(1), [number(v) for v in found.group(4).split(",")])
        found = CALL.match(line)
        if found:
            call = found
    return decls, call


def result_line(param: Param, carg: str) -> str:
    """Return the first part of the line that keeps the result of a call."""
    if param.kind == "arrout":
        kind = "[" + SWIFT_ARRAY[param.ctype] + "]"
    else:
        kind = SWIFT_TYPE[param.ctype]
    return f"        let {carg}: {kind} = try "


def replay_block(lines: list[str], by_name: dict[str, Func]) -> str:
    """Return the Swift text of one replay block."""
    decls, call = read_block(lines)
    if call is None or "&model" in call.group(2) or call.group(1) not in by_name:
        return ""
    func = by_name[call.group(1)]
    if skip_reason(func):
        return ""
    out = ["    do {"]
    args = []
    result = ""
    scalars: set[str] = set()
    for param, carg in zip(func.params, call.group(2).split(", "), strict=False):
        if param.kind == "scalar" and param.name.endswith("_len"):
            continue
        if param.kind == "arrout" or (param.kind == "ptr" and param.name == "out"):
            result = result_line(param, carg)
            if param.kind == "ptr":
                scalars.add(carg)
        elif param.kind in ("arrin", "ptr"):
            ctype, values = decls[carg]
            word = "let" if param.kind == "arrin" or param.const else "var"
            out.append(f"        {word} {carg}: [{SWIFT_ARRAY[ctype]}] = [{', '.join(values)}]")
            args.append(f"{label(param.name)}: {'' if word == 'let' else '&'}{carg}")
        elif param.kind == "scalar":
            args.append(f"{label(param.name)}: {number(carg)}")
    out.append((result or "        try ") + f"{swift_name(func)}({', '.join(args)})")
    printed = [m for line in lines for m in PRINTED.findall(line)]
    parts = [f"[Double({n})]" if n in scalars else f"{n}.map {{ Double($0) }}" for n in printed]
    row = func.name.removeprefix("rm_frame_")
    out.append(f'        try replay.compare("{row}", [{", ".join(parts)}])')
    out.append("    }")
    return "\n".join(out) + "\n"


def replay_text(funcs: list[Func]) -> str:
    """Return the generated replay file."""
    by_name = {f.name: f for f in funcs}
    body = "".join(replay_block(lines, by_name) for lines in reference_blocks())
    head = BANNER + "// The inputs come from the C reference program of the Java tests.\n\n"
    head += "import RiceMathFrame\n\n"
    head += "func replayAll(_ replay: Replay) throws {\n"
    return head + body + "}\n"


def main() -> int:
    """Write the files, or compare them with --check."""
    funcs = read_functions()
    files = source_files(funcs)
    files[SKIP_TSV] = skip_text(funcs)
    files[REPLAY] = replay_text(funcs)
    if PAGE.exists():
        files[PAGE] = page_text(funcs)
    bad = 0
    for path, text in files.items():
        if "--check" in sys.argv:
            current = path.read_text(encoding="utf-8") if path.exists() else None
            if current != text:
                print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
