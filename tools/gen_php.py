"""Write the PHP FFI binding from the C headers.

Run: python3 -I tools/gen_php.py
     python3 -I tools/gen_php.py --check
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import NoReturn

START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
SUFFIXES = ("_f32_propagate", "_f32_u", "_propagate", "_f32", "_u")
STD_TYPES = (
    "typedef unsigned long size_t;\n"
    "typedef int int32_t;\n"
    "typedef unsigned int uint32_t;\n"
    "typedef unsigned long long uint64_t;\n"
)
MODEL_PHP = {
    "rm_frame_truss": "Truss",
    "rm_frame_truss_f32": "TrussF32",
    "rm_frame_frame": "FrameModel",
    "rm_frame_frame_f32": "FrameF32",
}
UNITS = {
    "l": "length",
    "x": "length",
    "b": "length",
    "depth": "length",
    "e": "force per area",
    "g": "force per area",
    "area": "area",
    "a_shear": "area",
    "i": "length to the 4th power",
    "iy": "length to the 4th power",
    "iz": "length to the 4th power",
    "j": "length to the 4th power",
    "inertia": "length to the 4th power",
    "w": "force per length",
    "w1": "force per length",
    "w2": "force per length",
    "qx": "force per length",
    "qy": "force per length",
    "n": "force",
    "p": "force",
    "m": "force times length",
    "alpha": "one per temperature",
    "dt": "temperature",
    "dt_grad": "temperature",
    "k1": "moment per radian",
    "k2": "moment per radian",
    "release": "release code",
    "cos": "number",
    "sin": "number",
    "first_order": "number",
    "p_cr": "force",
    "tol": "number",
    "max_iter": "count",
    "start": "length",
    "end": "length",
    "up": "direction",
    "q": "force",
    "d": "length",
    "fef": "force",
    "load": "force per length",
    "value": "number",
    "std_dev": "standard deviation",
    "corr": "correlation",
    "node": "count",
    "count": "count",
    "len": "count",
    "bw": "count",
}


@dataclass
class Param:
    """One C parameter after classification."""

    kind: str
    name: str
    ctype: str
    count: int = 0
    extra: str = ""


@dataclass
class Func:
    """One C function."""

    ret: str
    name: str
    params: list[Param]


@dataclass
class Build:
    """Pieces of one generated PHP method."""

    params: list[str] = field(default_factory=list)
    setup: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    back: list[str] = field(default_factory=list)
    ret: str = ""
    ret_type: str = "void"


def fail(message: str) -> NoReturn:
    """Raise ValueError with the message stored first."""
    text = message
    raise ValueError(text)


def root_path() -> Path:
    """Return the repository root."""
    return Path(__file__).resolve().parent.parent


def clean_header(text: str) -> str:
    """Drop preprocessor lines, comments and extern C from one header."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"^#.*$", "", text, flags=re.MULTILINE)
    text = text.replace('extern "C" {', "")
    text = re.sub(r"^\s*\}\s*$", "", text, flags=re.MULTILINE)
    lines = [line.rstrip() for line in text.splitlines()]
    return "\n".join(lines).strip() + "\n"


def declarations(plain: str, uncertain: str) -> str:
    """Return the FFI declaration text."""
    body = STD_TYPES + clean_header(plain) + clean_header(uncertain)
    names = re.findall(r"^typedef\b.*\s(\w+)\s*;\s*$", body, flags=re.MULTILINE)
    dupes = sorted({name for name in names if names.count(name) > 1})
    if dupes:
        fail("typedef repeated: " + ", ".join(dupes))
    head = (
        "/* DO NOT EDIT. python3 -I tools/gen_php.py writes this file. */\n"
        "/* Declarations for FFI. No preprocessor lines. */\n"
        "/* Each type is listed one time. */\n"
    )
    return head + body


def split_params(text: str) -> list[str]:
    """Split a C parameter list on commas that are not inside brackets."""
    raw = text.strip()
    if raw in {"", "void"}:
        return []
    parts: list[str] = []
    buf = ""
    depth = 0
    for char in raw:
        if char in "([":
            depth += 1
        elif char in ")]":
            depth -= 1
        if char == "," and depth == 0:
            parts.append(" ".join(buf.split()))
            buf = ""
        else:
            buf += char
    if buf.strip():
        parts.append(" ".join(buf.split()))
    return parts


def match_param(raw: str) -> Param:
    """Classify one parameter from its C text."""
    patterns = (
        (r"rm_frame_error_detail\s*\*\s*(\w+)", "detail", "", 0),
        (r"(rm_measured_out(?:_f32)?)\s+(\w+)\[(\d+)\]", "measured_out", "", 0),
        (r"(rm_measured_out(?:_f32)?)\s*\*\s*(\w+)", "measured_one", "", 1),
        (r"(rm_measured(?:_f32)?)\s+(\w+)", "measured", "", 0),
        (r"const\s+(rm_frame_\w+)\s*\*\s*(\w+)", "model", "", 0),
        (r"(double|float)\s*\(\*\s*(\w+)\)\s*\[(\d+)\]", "rows", "", 0),
        (r"const\s+(double|float)\s+(\w+)\[(\d+)\]", "array_in", "", 0),
        (r"(double|float)\s+(\w+)\[(\d+)\]", "array_out", "", 0),
        (r"const\s+(double|float)\s*\*\s*(\w+)", "ptr_in", "", 0),
        (r"(size_t|int32_t)\s*\*\s*(\w+)", "int_ptr", "", 0),
        (r"(double|float)\s*\*\s*(\w+)", "ptr_float", "", 0),
        (r"(double|float)\s+(\w+)", "float", "", 0),
        (r"(size_t|int32_t)\s+(\w+)", "int", "", 0),
    )
    for pattern, kind, _unused, count in patterns:
        found = re.fullmatch(pattern, raw)
        if found is None:
            continue
        return param_from(kind, found, count)
    fail("unknown parameter: " + raw)


def param_from(kind: str, found: re.Match[str], count: int) -> Param:
    """Build a Param from one successful match."""
    if kind == "detail":
        return Param(kind, found.group(1), "rm_frame_error_detail")
    if kind in {"measured_out", "rows", "array_in", "array_out"}:
        return Param(kind, found.group(2), found.group(1), int(found.group(3)))
    if kind == "measured_one":
        return Param(kind, found.group(2), found.group(1), count)
    if kind in {"measured", "model", "ptr_in", "int_ptr", "ptr_float", "float", "int"}:
        return Param(kind, found.group(2), found.group(1), count)
    fail("unknown kind " + kind)


def refine(params: list[Param]) -> list[Param]:
    """Turn pointer kinds into input, output or in-out."""
    has_size = any(item.kind == "int" and item.ctype == "size_t" for item in params)
    staged: list[Param] = []
    for item in params:
        if item.kind == "ptr_float":
            kind = "ptr_io" if has_size else "scalar_out"
            staged.append(Param(kind, item.name, item.ctype, item.count, item.extra))
        else:
            staged.append(item)
    has_io = any(item.kind in {"ptr_io", "rows"} for item in staged)
    refined: list[Param] = []
    for index, item in enumerate(staged):
        if item.kind == "int_ptr":
            kind = "int_out_ref" if has_io else "int_out_return"
            refined.append(Param(kind, item.name, item.ctype))
            continue
        if item.kind == "rows":
            nxt = staged[index + 1]
            if nxt.kind != "int":
                fail("row pointer needs a length: " + item.name)
            refined.append(Param(item.kind, item.name, item.ctype, item.count, nxt.name))
            continue
        refined.append(item)
    return refined


def parse_functions(text: str) -> list[Func]:
    """Return every function in the cleaned headers."""
    found = re.findall(
        r"(int32_t|const char \*)\s*(rm_frame_[A-Za-z0-9_]+)\((.*?)\)\s*;",
        text,
        flags=re.DOTALL,
    )
    funcs: list[Func] = []
    for ret, name, args in found:
        params = refine([match_param(raw) for raw in split_params(args)])
        funcs.append(Func(ret, name, params))
    if not funcs:
        fail("the headers list no functions")
    return funcs


def php_name(c_name: str) -> str:
    """Return the PHP method name of a C function."""
    parts = c_name.removeprefix("rm_frame_").split("_")
    return parts[0] + "".join(part.capitalize() for part in parts[1:])


def c_temp(name: str) -> str:
    """Return a PHP temporary for a C buffer."""
    return "$c" + name[:1].upper() + name[1:]


def set_return(build: Build, ret_type: str, expr: str) -> None:
    """Record the single return expression."""
    if build.ret:
        fail("two return values")
    build.ret = expr
    build.ret_type = ret_type


def add_detail(build: Build, param: Param) -> None:
    """Pass the caller-owned error detail."""
    del param
    build.setup.append("        $detail = $ffi->new('rm_frame_error_detail');")
    build.args.append("\\FFI::addr($detail)")


def add_float(build: Build, param: Param) -> None:
    """Pass one floating scalar."""
    build.params.append(f"float ${param.name}")
    build.args.append(f"${param.name}")


def add_int(build: Build, param: Param) -> None:
    """Pass one integer scalar."""
    build.params.append(f"int ${param.name}")
    build.args.append(f"${param.name}")


def add_array_in(build: Build, param: Param) -> None:
    """Copy a fixed input array."""
    temp = c_temp(param.name)
    build.params.append(f"array ${param.name}")
    build.setup.append(
        f"        Library::needCount(${param.name}, {param.count}, '{param.name}');",
    )
    build.setup.append(
        f"        {temp} = Library::putFloats($ffi, ${param.name}, '{param.ctype}');",
    )
    build.args.append(temp)


def add_array_out(build: Build, param: Param) -> None:
    """Allocate a fixed output array and return it."""
    temp = c_temp(param.name)
    build.setup.append(f"        {temp} = $ffi->new('{param.ctype}[{param.count}]');")
    build.args.append(temp)
    set_return(build, "array", f"Library::takeFloats({temp}, {param.count})")


def add_ptr_in(build: Build, param: Param) -> None:
    """Copy a whole input buffer."""
    temp = c_temp(param.name)
    build.params.append(f"array ${param.name}")
    build.setup.append(
        f"        {temp} = Library::putFloats($ffi, ${param.name}, '{param.ctype}');",
    )
    build.args.append(temp)


def add_ptr_io(build: Build, param: Param) -> None:
    """Copy a buffer in and write it back."""
    temp = c_temp(param.name)
    build.params.append(f"array &${param.name}")
    build.setup.append(
        f"        {temp} = Library::putFloats($ffi, ${param.name}, '{param.ctype}');",
    )
    build.args.append(temp)
    build.back.append(
        f"        ${param.name} = Library::takeFloats({temp}, count(${param.name}));",
    )


def add_scalar_out(build: Build, param: Param) -> None:
    """Return one floating output."""
    temp = c_temp(param.name)
    build.setup.append(f"        {temp} = $ffi->new('{param.ctype}');")
    build.args.append(f"\\FFI::addr({temp})")
    set_return(build, "float", f"(float) {temp}->cdata")


def add_int_out_return(build: Build, param: Param) -> None:
    """Return one integer output."""
    temp = c_temp(param.name)
    build.setup.append(f"        {temp} = $ffi->new('{param.ctype}');")
    build.args.append(f"\\FFI::addr({temp})")
    set_return(build, "int", f"(int) {temp}->cdata")


def add_int_out_ref(build: Build, param: Param) -> None:
    """Write one integer into a one-element array."""
    temp = c_temp(param.name)
    build.params.append(f"array &${param.name}")
    build.setup.append(f"        {temp} = $ffi->new('{param.ctype}');")
    build.args.append(f"\\FFI::addr({temp})")
    build.back.append(f"        ${param.name} = [(int) {temp}->cdata];")


def add_rows(build: Build, param: Param) -> None:
    """Pass a row-major output of fixed width."""
    temp = c_temp(param.name)
    length = param.extra
    build.params.append(f"array &${param.name}")
    build.setup.append(
        f"        {temp} = $ffi->new('{param.ctype}[' . ${length} . '][{param.count}]');",
    )
    build.args.append(temp)
    build.back.append(
        f"        ${param.name} = Library::takeRows({temp}, ${length}, {param.count});",
    )


def add_measured(build: Build, param: Param) -> None:
    """Pass one measured value."""
    temp = c_temp(param.name)
    build.params.append(f"Measured ${param.name}")
    build.setup.append(
        f"        {temp} = Library::putMeasured($ffi, ${param.name}, '{param.ctype}');",
    )
    build.args.append(temp)


def add_measured_out(build: Build, param: Param) -> None:
    """Return a list of measured outputs."""
    temp = c_temp(param.name)
    build.setup.append(f"        {temp} = $ffi->new('{param.ctype}[{param.count}]');")
    build.args.append(temp)
    set_return(build, "array", f"Library::takeMeasured({temp}, {param.count})")


def add_measured_one(build: Build, param: Param) -> None:
    """Return one measured output."""
    temp = c_temp(param.name)
    build.setup.append(f"        {temp} = $ffi->new('{param.ctype}');")
    build.args.append(f"\\FFI::addr({temp})")
    expr = (
        f"new MeasuredOut((float) {temp}->value, (float) {temp}->std_dev, (int) {temp}->note)"
    )
    set_return(build, "MeasuredOut", expr)


def add_model(build: Build, param: Param) -> None:
    """Pack a model struct and keep its buffers alive."""
    php = MODEL_PHP[param.ctype]
    build.params.append(f"{php} ${param.name}")
    build.setup.append("        $keep = [];")
    build.setup.append(
        f"        $cModel = Library::packModel($ffi, ${param.name}, $keep);",
    )
    build.args.append("\\FFI::addr($cModel)")


HANDLERS = {
    "detail": add_detail,
    "float": add_float,
    "int": add_int,
    "array_in": add_array_in,
    "array_out": add_array_out,
    "ptr_in": add_ptr_in,
    "ptr_io": add_ptr_io,
    "scalar_out": add_scalar_out,
    "int_out_return": add_int_out_return,
    "int_out_ref": add_int_out_ref,
    "rows": add_rows,
    "measured": add_measured,
    "measured_out": add_measured_out,
    "measured_one": add_measured_one,
    "model": add_model,
}


def emit_text(func: Func) -> str:
    """Return a method that returns C text."""
    php = php_name(func.name)
    if func.params:
        sig = f"int ${func.params[0].name}"
        arg = f"${func.params[0].name}"
    else:
        sig = ""
        arg = ""
    return (
        f"    /** Call {func.name}. */\n"
        f"    public static function {php}({sig}): string\n"
        "    {\n"
        f"        return Library::open()->{func.name}({arg});\n"
        "    }\n"
    )


def emit_direct(func: Func) -> str:
    """Return a method for a fixed integer function."""
    php = php_name(func.name)
    sig = ", ".join(f"int ${item.name}" for item in func.params)
    args = ", ".join(f"${item.name}" for item in func.params)
    return (
        f"    /** Call {func.name}. */\n"
        f"    public static function {php}({sig}): int\n"
        "    {\n"
        f"        return Library::open()->{func.name}({args});\n"
        "    }\n"
    )


def status_method(func: Func, build: Build) -> str:
    """Wrap a status call that checks the detail struct."""
    php = php_name(func.name)
    sig = ", ".join(build.params)
    call = ", ".join(build.args)
    lines = [
        f"    /** Call {func.name}. */",
        f"    public static function {php}({sig}): {build.ret_type}",
        "    {",
        "        $ffi = Library::open();",
        *build.setup,
        f"        $status = $ffi->{func.name}({call});",
        "        Library::check($ffi, $status, $detail);",
        *build.back,
    ]
    if build.ret:
        lines.append(f"        return {build.ret};")
    lines.append("    }")
    lines.append("")
    return "\n".join(lines)


def emit_status(func: Func) -> str:
    """Return a method built from the parameter kinds."""
    build = Build()
    for param in func.params:
        HANDLERS[param.kind](build, param)
    return status_method(func, build)


def emit_propagate(func: Func, by_name: dict[str, Func]) -> str:
    """Return the propagate method of one uncertain function."""
    sibling_name = func.name.replace("_propagate", "_u")
    sibling = by_name.get(sibling_name)
    if sibling is None:
        fail("no uncertain sibling for " + func.name)
    measured = [item for item in sibling.params if item.kind == "measured"]
    outs = [item for item in sibling.params if item.kind in {"measured_out", "measured_one"}]
    if len(outs) != 1:
        fail("propagate output missing for " + func.name)
    n_in = len(measured)
    n_out = outs[0].count if outs[0].kind == "measured_out" else 1
    ctype = "float" if "_f32_" in func.name else "double"
    note = "int32_t"
    extras = [item for item in func.params if item.kind == "int"]
    php = php_name(func.name)
    params = ["array $value", "array $stdDev", "?array $corr"]
    params += [f"int ${item.name}" for item in extras]
    extra_args = ", ".join(f"${item.name}" for item in extras)
    if extra_args:
        extra_args = ", " + extra_args
    sig = ", ".join(params)
    lines = [
        f"    /** Call {func.name}. */",
        f"    public static function {php}({sig}): PropagateResult",
        "    {",
        "        $ffi = Library::open();",
        f"        Library::needCount($value, {n_in}, 'value');",
        f"        Library::needCount($stdDev, {n_in}, 'stdDev');",
        f"        $cValue = Library::putFloats($ffi, $value, '{ctype}');",
        f"        $cDev = Library::putFloats($ffi, $stdDev, '{ctype}');",
        (
            "        $cCorr = $corr === null ? null : "
            f"Library::putFloats($ffi, $corr, '{ctype}');"
        ),
        f"        $outValue = $ffi->new('{ctype}[{n_out}]');",
        f"        $outDev = $ffi->new('{ctype}[{n_out}]');",
        f"        $outNote = $ffi->new('{note}[{n_out}]');",
        f"        $outGrad = $ffi->new('{ctype}[{n_out * n_in}]');",
        "        $detail = $ffi->new('rm_frame_error_detail');",
        (
            f"        $status = $ffi->{func.name}($cValue, $cDev, $cCorr{extra_args}, "
            "$outValue, $outDev, $outNote, $outGrad, \\FFI::addr($detail));"
        ),
        "        Library::check($ffi, $status, $detail);",
        "        return new PropagateResult(",
        f"            Library::takeFloats($outValue, {n_out}),",
        f"            Library::takeFloats($outDev, {n_out}),",
        f"            Library::takeInts($outNote, {n_out}),",
        f"            Library::takeFloats($outGrad, {n_out * n_in}),",
        "        );",
        "    }",
        "",
    ]
    return "\n".join(lines)


def emit_func(func: Func, by_name: dict[str, Func]) -> str:
    """Return the PHP method of one C function."""
    if func.name.endswith("_propagate"):
        return emit_propagate(func, by_name)
    if func.ret == "const char *":
        return emit_text(func)
    if not any(item.kind == "detail" for item in func.params):
        return emit_direct(func)
    return emit_status(func)


def frame_php(funcs: list[Func]) -> str:
    """Return the generated Frame class."""
    by_name = {item.name: item for item in funcs}
    names = [php_name(item.name) for item in funcs]
    dupes = sorted({name for name in names if names.count(name) > 1})
    if dupes:
        fail("PHP name repeated: " + ", ".join(dupes))
    methods = "".join(emit_func(item, by_name) for item in funcs)
    return (
        "<?php\n"
        "declare(strict_types=1);\n"
        "// DO NOT EDIT. python3 -I tools/gen_php.py writes this file.\n"
        "namespace RiceMath\\Frame;\n"
        "\n"
        "final class Frame\n"
        "{\n"
        "    private function __construct()\n"
        "    {\n"
        "    }\n"
        "\n"
        + methods
        + "}\n"
    )


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(text: str) -> list[str]:
    """Return public function names re-exported by the crate root."""
    names: list[str] = []
    for body in re.findall(r"^pub use [\w:]+::\{?([^;]*?)\}?;", text, flags=re.MULTILINE):
        for raw in body.split(","):
            name = raw.strip()
            if re.fullmatch(r"[a-z][a-z0-9_]*", name):
                names.append(name)
    return names


def read_plain(text: str) -> dict[str, dict[str, str]]:
    """Map each functions.md section title to its plain, input and result lines."""
    out: dict[str, dict[str, str]] = {}
    parts = re.split(r"(?=^### )", text, flags=re.MULTILINE)
    for part in parts:
        if not part.startswith("### "):
            continue
        lines = part.splitlines()
        title = lines[0][4:].strip()
        record = {"plain": "", "inputs": "", "result": ""}
        for line in lines:
            if line.startswith("**In plain words:**"):
                record["plain"] = line
            elif line.startswith("- **Inputs:**"):
                record["inputs"] = line.removeprefix("- **Inputs:**").strip()
            elif line.startswith("- **Result:**"):
                record["result"] = line.removeprefix("- **Result:**").strip()
        out[title] = record
    return out


def base_of(name: str) -> str:
    """Return the plain function name shared by float and uncertain forms."""
    short = name.removeprefix("rm_frame_")
    for suffix in SUFFIXES:
        if short.endswith(suffix):
            return short[: -len(suffix)]
    return short


def unit_for(base: str, param_name: str) -> str:
    """Return a short unit word for one input."""
    area_names = ("stiffness", "thermal", "timoshenko", "spring")
    if param_name == "a" and any(word in base for word in area_names):
        return "area"
    if param_name == "a":
        return "length"
    return UNITS.get(param_name, "consistent caller units")


def synth_inputs(func: Func, base: str) -> str:
    """Describe inputs when functions.md has no row."""
    parts: list[str] = []
    skip = {"detail", "array_out", "scalar_out", "int_out_return", "measured_out", "measured_one"}
    for param in func.params:
        if param.kind in skip:
            continue
        parts.append(f"`{param.name}` ({unit_for(base, param.name)})")
    if not parts:
        return "no inputs"
    return ", ".join(parts)


def result_of(param: Param) -> str:
    """Return the result words of one output parameter."""
    counted = {
        "array_out": f"{param.count} numbers",
        "measured_out": (
            f"{param.count} values, each with a standard deviation and a note"
        ),
    }
    fixed = {
        "measured_one": "one value, a standard deviation and a note",
        "scalar_out": "one number",
        "int_out_return": "one count",
        "int_out_ref": "one count",
    }
    if param.kind in counted:
        return counted[param.kind]
    return fixed.get(param.kind, "")


def synth_result(func: Func) -> str:
    """Describe the result when functions.md has no row."""
    for param in func.params:
        text = result_of(param)
        if text:
            return text
    if func.ret == "const char *":
        return "text"
    if func.ret == "int32_t":
        return "one code"
    return "no result value on success"


def cell(text: str) -> str:
    """Keep one table cell on one line."""
    return text.replace("|", "\\|").replace("\n", " ")


def function_table(funcs: list[Func], plain: dict[str, dict[str, str]]) -> str:
    """Return the markdown table of one row per function."""
    groups: dict[str, list[Func]] = {}
    order: list[str] = []
    for func in funcs:
        base = base_of(func.name)
        if base not in groups:
            order.append(base)
            groups[base] = []
        groups[base].append(func)
    for title in plain:
        if ("batch" in title or "bulk" in title) and title not in groups:
            order.append(title)
            groups[title] = []
    rows = [
        "Each row is one function. The float form and the uncertain form share that row.",
        "A batch call has its own row.",
        "",
        "| Function | Inputs | Result |",
        "| --- | --- | --- |",
    ]
    rows.extend(
        table_row(base, groups[base], plain.get(base, {})) for base in order
    )
    return "\n".join(rows)


def table_row(base: str, group: list[Func], record: dict[str, str]) -> str:
    """Return one markdown table row."""
    full = "rm_frame_" + base
    rep = next((item for item in group if item.name == full), None)
    if rep is None and group:
        rep = group[0]
    inputs = record.get("inputs", "")
    result = record.get("result", "")
    if inputs == "" and rep is not None:
        inputs = synth_inputs(rep, base)
    if result == "" and rep is not None:
        result = synth_result(rep)
    if inputs == "":
        inputs = "see the plain words below"
    if result == "":
        result = "see the plain words below"
    if len(group) > 1:
        result = result + " Float and uncertain forms use this result unit."
    return f"| `{base}` | {cell(inputs)} | {cell(result)} |"


def plain_sections(lib_text: str, plain: dict[str, dict[str, str]]) -> str:
    """Return the sections check_pages compares with functions.md."""
    wanted = {norm(name) for name in root_functions(lib_text)}
    found: set[str] = set()
    chunks: list[str] = []
    for title, record in plain.items():
        key = norm(title.split()[0])
        if key not in wanted:
            continue
        if record["plain"] == "":
            fail("no plain words for " + title)
        chunks.append(f"### {title}\n\n{record['plain']}\n")
        found.add(key)
    missing = wanted - found
    if missing:
        fail("missing plain words for " + ", ".join(sorted(missing)))
    return "\n".join(chunks)


def page_block(funcs: list[Func], lib_text: str, page_text: str) -> str:
    """Return the generated region of the PHP page."""
    plain = read_plain(page_text)
    table = function_table(funcs, plain)
    sections = plain_sections(lib_text, plain)
    return table + "\n\n" + sections


def splice(text: str, block: str) -> str:
    """Replace the generated region of the page."""
    if START not in text or END not in text:
        fail("the PHP page has no function markers")
    start = text.index(START)
    end = text.index(END)
    if end < start:
        fail("the function markers are in the wrong order")
    middle = START + "\n" + block.rstrip() + "\n"
    return text[:start] + middle + text[end:]


def collapse_arrays(block: str) -> str:
    """Turn Java array creators into PHP arrays."""
    pattern = re.compile(r"new\s+[\w.]+\s*\[\s*\]\s*\{([^{}]*)\}")
    previous = ""
    while previous != block:
        previous = block
        block = pattern.sub(r"[\1]", block)
    block = re.sub(r"new\s+double\s*\[(\d+)\]", r"array_fill(0, \1, 0.0)", block)
    return re.sub(r"new\s+float\s*\[(\d+)\]", r"array_fill(0, \1, 0.0)", block)


def collect_names(block: str) -> list[str]:
    """Return Java variable names declared in one block."""
    names = re.findall(r"(?:double|float|long|int)(?:\[\])?\s+(\w+)\s*=", block)
    names += re.findall(r"Frame\.\w+\s+(\w+)\s*=", block)
    return names


def prefix_vars(text: str, names: list[str]) -> str:
    """Add a PHP sigil to each declared variable."""
    ordered = sorted(set(names), key=len, reverse=True)
    out: list[str] = []
    index = 0
    while index < len(text):
        if text[index] == '"':
            end = text.find('"', index + 1)
            out.append(text[index : end + 1])
            index = end + 1
            continue
        matched = take_name(text, index, ordered)
        if matched:
            out.append("$" + matched)
            index += len(matched)
            continue
        out.append(text[index])
        index += 1
    return "".join(out)


def take_name(text: str, index: int, names: list[str]) -> str:
    """Return the variable at index, or an empty string."""
    if index > 0 and (text[index - 1].isalnum() or text[index - 1] in {"$", "_"}):
        return ""
    for name in names:
        end = index + len(name)
        if not text.startswith(name, index):
            continue
        if end < len(text) and (text[end].isalnum() or text[end] == "_"):
            continue
        return name
    return ""


def translate_block(block: str) -> str:
    """Turn one Java reference block into PHP."""
    f32 = '_f32"' in block or "_f32," in block
    names = collect_names(block)
    text = re.sub(r"(?<=\d)[fL]\b", "", block)
    text = collapse_arrays(text)
    text = re.sub(
        r"(?:double|float|long|int)(?:\[\])?\s+(\w+)\s*=",
        r"$\1 =",
        text,
    )
    text = re.sub(r"Frame\.(\w+)\s+(\w+)\s*=", r"$\2 =", text)
    for old in (
        "FrameModel",
        "FrameF32",
        "TrussF32",
        "Truss",
        "MemberLoadF32",
        "MemberLoad",
        "MemberF32",
        "Member",
        "NodalLoadF32",
        "NodalLoad",
        "SupportF32",
        "Support",
        "BarF32",
        "Bar",
    ):
        text = text.replace(f"new Frame.{old}(", f"new {old}(")

    def rename(found: re.Match[str]) -> str:
        name = found.group(1)
        if f32 and not name.endswith("F32"):
            name += "F32"
        return "Frame::" + name + "("

    text = re.sub(r"Frame\.(\w+)\(", rename, text)
    text = prefix_vars(text, names)
    if "Frame." in text or "double[]" in text or "float[]" in text:
        fail("Java syntax remains in the replay block")
    return text


def translate_java(source: str) -> str:
    """Return the PHP body of the Java reference test."""
    start = source.find("rows = Files.readAllLines")
    end = source.find("if (row != rows.size())")
    if start < 0 or end < 0:
        fail("ReferenceTest.java has no replay body")
    body = collapse_arrays(source[start:end])
    blocks = re.findall(r"\{([^{}]*)\}", body)
    compares = body.count("compare(")
    if not blocks or len(blocks) != compares:
        fail("replay block count " + str(len(blocks)) + " is not " + str(compares))
    return "\n".join(translate_block(block) for block in blocks)


def replay_php(calls: str) -> str:
    """Return the replay program."""
    return (
        "<?php\n"
        "declare(strict_types=1);\n"
        "// DO NOT EDIT. python3 -I tools/gen_php.py writes this file.\n"
        "namespace RiceMath\\Frame;\n"
        "require dirname(__DIR__) . '/src/bootstrap.php';\n"
        "\n"
        "error_reporting(E_ALL);\n"
        "\n"
        "function fail(string $message): void\n"
        "{\n"
        '    fwrite(STDERR, $message . "\\n");\n'
        "    exit(1);\n"
        "}\n"
        "\n"
        "function bits_same(float $got, float $want): bool\n"
        "{\n"
        "    if (is_nan($got) && is_nan($want)) {\n"
        "        return true;\n"
        "    }\n"
        "    return pack('d', $got) === pack('d', $want);\n"
        "}\n"
        "\n"
        "/** @param list<string> $rows */\n"
        "function compare(string $name, array ...$arrays): void\n"
        "{\n"
        "    global $rows, $row;\n"
        "    if ($row >= count($rows)) {\n"
        "        fail('extra call ' . $name);\n"
        "    }\n"
        '    $fields = explode("\\t", $rows[$row]);\n'
        "    $row++;\n"
        "    if ($fields[0] !== $name) {\n"
        "        fail('expected ' . $fields[0] . ' got ' . $name);\n"
        "    }\n"
        "    $k = 1;\n"
        "    foreach ($arrays as $array) {\n"
        "        foreach ($array as $got) {\n"
        "            if ($k >= count($fields)) {\n"
        "                fail('short row ' . $name);\n"
        "            }\n"
        "            $want = (float) $fields[$k];\n"
        "            $k++;\n"
        "            if (!bits_same((float) $got, $want)) {\n"
        "                fail($name . ' got ' . (float) $got . ' want ' . $want);\n"
        "            }\n"
        "        }\n"
        "    }\n"
        "    if ($k !== count($fields)) {\n"
        "        fail('output count ' . $name);\n"
        "    }\n"
        "}\n"
        "\n"
        "$path = $argv[1] ?? '';\n"
        "if ($path === '' || !is_file($path)) {\n"
        "    fail('replay needs the reference file');\n"
        "}\n"
        "$rows = file($path, FILE_IGNORE_NEW_LINES);\n"
        "if ($rows === false || $rows === []) {\n"
        "    fail('the reference file is empty');\n"
        "}\n"
        "$row = 0;\n"
        + calls
        + "\nif ($row !== count($rows)) {\n"
        "    fail('reference row count');\n"
        "}\n"
        "$seen = [];\n"
        "foreach ($rows as $line) {\n"
        '    $seen[explode("\\t", $line)[0]] = true;\n'
        "}\n"
        "$header = '';\n"
        "foreach (['capi/include/ricemath_frame.h', "
        "'capi/include/ricemath_frame_uncertain.h'] as $file) {\n"
        "    $header .= (string) file_get_contents(dirname(__DIR__, 2) . '/' . $file);\n"
        "}\n"
        "preg_match_all('/\\brm_frame_[A-Za-z0-9_]+(?=\\s*\\()/', $header, $found);\n"
        "$names = array_values(array_unique($found[0]));\n"
        "if ($names === []) {\n"
        "    fail('the headers list no functions');\n"
        "}\n"
        "foreach ($names as $name) {\n"
        "    $short = substr($name, strlen('rm_frame_'));\n"
        "    if (!isset($seen[$short])) {\n"
        "        $reason = 'the Java reference program does not record this function';\n"
        "        echo 'no replay data: ' . $name . ': ' . $reason . \"\\n\";\n"
        "    }\n"
        "}\n"
        "echo 'replay ' . $row . \" functions\\n\";\n"
    )


def write_files(paths: dict[Path, str], *, check: bool) -> int:
    """Write each file, or fail when a file differs."""
    stale: list[str] = []
    for path, text in paths.items():
        old = path.read_text() if path.exists() else ""
        if old == text:
            continue
        if check:
            stale.append(str(path))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if stale:
        print("gen_php.py: out of date: " + ", ".join(stale))
        return 1
    print("gen_php.py: ok")
    return 0


def build(root: Path) -> dict[Path, str]:
    """Return the generated file texts."""
    plain = (root / "capi/include/ricemath_frame.h").read_text()
    uncertain = (root / "capi/include/ricemath_frame_uncertain.h").read_text()
    lib_text = (root / "src/lib.rs").read_text()
    page_text = (root / "docs/pages/functions.md").read_text()
    java = (root / "java/src/test/java/com/ricemath/frame/ReferenceTest.java").read_text()
    cleaned = clean_header(plain) + clean_header(uncertain)
    funcs = parse_functions(cleaned)
    readme = (root / "php/README.md").read_text()
    return {
        root / "php/src/declarations.h": declarations(plain, uncertain),
        root / "php/src/Frame.php": frame_php(funcs),
        root / "php/tests/replay.php": replay_php(translate_java(java)),
        root / "php/README.md": splice(readme, page_block(funcs, lib_text, page_text)),
    }


def main() -> int:
    """Write the PHP sources, or check that they are current."""
    return write_files(build(root_path()), check="--check" in sys.argv)


if __name__ == "__main__":
    sys.exit(main())
