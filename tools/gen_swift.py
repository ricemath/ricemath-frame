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
MODEL_TYPE = {
    "rm_frame_truss": "Truss",
    "rm_frame_truss_f32": "TrussF32",
    "rm_frame_frame": "FrameModel",
    "rm_frame_frame_f32": "FrameModelF32",
}
ROWS = re.compile(r"^(\w+) \(\*(\w+)\)\[(\d+)\]$")
CONVERT = "Measured(value: {0}.value, stdDev: {0}.std_dev, note: Note(code: {0}.note))"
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
        return (
            self.name.removeprefix("rm_frame_")
            .removesuffix("_u")
            .removesuffix("_propagate")
            .removesuffix("_f32")
        )


def parse_param(text: str) -> Param:
    """Parse one C parameter text."""
    text = text.strip()
    if "error_detail" in text:
        return Param("detail", "", "detail")
    rows = ROWS.match(text)
    array = ARRAY.match(text)
    pointer = POINTER.match(text)
    scalar = SCALAR.match(text)
    param = Param("model", text, text)
    if rows:
        param = Param("rows", rows.group(1), rows.group(2), int(rows.group(3)))
    elif array:
        kind = "arrin" if array.group(1) else "arrout"
        param = Param(kind, array.group(2), array.group(3), int(array.group(4)))
    elif pointer and pointer.group(2) in MODEL_TYPE:
        param = Param("model", pointer.group(2), pointer.group(3), const=True)
    elif pointer:
        param = Param("ptr", pointer.group(2), pointer.group(3), const=bool(pointer.group(1)))
    elif scalar:
        param = Param("scalar", scalar.group(1), scalar.group(2))
    return param


def mark_slices(params: list[Param]) -> None:
    """Mark an output pointer that has a length argument as an output slice."""
    for index, param in enumerate(params[:-1]):
        if param.kind == "ptr" and param.name == "out" and params[index + 1].name == "out_len":
            param.kind = "outslice"


def read_functions() -> list[Func]:
    """Read every function of the headers in file order."""
    funcs = []
    for header in HEADERS:
        text = (ROOT / "capi/include" / header).read_text(encoding="utf-8")
        for line in text.splitlines():
            found = PROTO.match(line)
            if found:
                args = [] if found.group(2) == "void" else found.group(2).split(", ")
                params = [parse_param(a) for a in args]
                mark_slices(params)
                funcs.append(Func(found.group(1), params))
    return funcs


def skip_reason(func: Func) -> str:
    """Return why the function has no Swift call, or an empty text."""
    reason = ""
    if func.name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if func.name in HAND_WRITTEN:
        reason = "hand"
    elif func.name.endswith("_propagate"):
        reason = SKIP_PROPAGATE
    elif "frame3d_combine" in func.name:
        reason = SKIP_COMBINE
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
    if param.kind == "model":
        return MODEL_TYPE[param.ctype]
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
        is_len = False
        if previous is not None and param.kind == "scalar":
            is_len = param.name == previous.name + "_len"
            is_len = is_len and previous.kind not in ("rows", "outslice")
        is_scalar_out = is_out_pointer(param)
        pointer_array = param.kind == "ptr" and not is_scalar_out
        if (param.kind in ("arrin", "scalar", "model") and not is_len) or pointer_array:
            keep.append(param)
        previous = param
    return keep


def result_type(func: Func) -> str:
    """Return the Swift result type."""
    for param in func.params:
        if param.kind in ("arrout", "rows", "outslice"):
            return "[" + SWIFT_TYPE.get(param.ctype, element(param)) + "]"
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
        elif param.kind == "model":
            kind = element(param)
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
        elif param.kind == "model":
            args[param.name] = "raw"
        elif param.kind == "outslice":
            kind = SWIFT_TYPE[param.ctype]
            lines.append(f"var {word} = [{kind}](repeating: 0, count: max(outLen, 0))")
            args[param.name] = "&" + word
        elif param.kind == "rows":
            lines += rows_setup(param)
            args[param.name] = "rowsPointer"
        elif param.kind in ("scalar", "ptr"):
            lines += value_setup(param, word, args)
    return lines, args


def value_setup(param: Param, word: str, args: dict[str, str]) -> list[str]:
    """Return the setup lines of a scalar or a pointer parameter."""
    lines = []
    if param.kind == "scalar" and param.ctype in MEASURED:
        raw = "raw" + word.capitalize()
        lines.append(f"let {raw} = {param.ctype}(value: {word}.value, std_dev: {word}.stdDev)")
        args[param.name] = raw
    elif param.kind == "scalar":
        args[param.name] = word
    else:
        args[param.name] = word if param.const else "&" + word
        if is_out_pointer(param) and param.ctype in MEASURED_OUT:
            lines.append(f"var {word} = {param.ctype}()")
        elif is_out_pointer(param):
            lines.append(f"var {word}: {SWIFT_TYPE[param.ctype]} = 0")
    return lines


def rows_setup(param: Param) -> list[str]:
    """Return the lines that make the rows of member end forces."""
    kind = SWIFT_TYPE[param.ctype]
    tuple_type = "(" + ", ".join([kind] * param.count) + ")"
    zeros = "(" + ", ".join(["0"] * param.count) + ")"
    return [
        "let rowCount = max(outLen, 0)",
        f"let rowsPointer = UnsafeMutablePointer<{tuple_type}>",
        "    .allocate(capacity: max(rowCount, 1))",
        f"rowsPointer.initialize(repeating: {zeros}, count: max(rowCount, 1))",
        "defer { rowsPointer.deallocate() }",
    ]


def rows_return(param: Param) -> str:
    """Return the line that copies the rows to a list."""
    fields = ", ".join(f"rowsPointer[$0].{k}" for k in range(param.count))
    return f"return (0..<rowCount).flatMap {{ [{fields}] }}"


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
        elif (
            param.kind == "scalar"
            and previous
            and param.name == previous.name + "_len"
            and previous.kind not in ("rows", "outslice")
        ):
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
        if param.kind == "rows":
            return rows_return(param)
        if param.kind == "ptr" and param.ctype in MEASURED_OUT:
            return "return " + CONVERT.format(word)
        if param.kind in ("arrout", "outslice") or is_out_pointer(param):
            return "return " + label(param.name)
    return ""


def render(func: Func) -> str:
    """Return the Swift source of one call."""
    lines, args = body_prelude(func)
    call = f"{func.name}({body_args(func, args)})"
    code = [f"/// Calls `{func.name}`.", signature(func) + " {"]
    code += ["    " + line for line in lines]
    code.append("    var detail = rm_frame_error_detail()")
    if any(p.kind == "model" for p in func.params):
        code += ["    let code = try model.withRaw { raw in", f"        {call}", "    }"]
    else:
        code.append(f"    let code = {call}")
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
    text = BANNER + "// The model types of the trusses and the frames.\n\n"
    text += "import CRiceMathFrame\n"
    for suffix, kind, raw in (("", "Double", ""), ("F32", "Float", "_f32")):
        text += MODEL_TEMPLATE.replace("@S@", suffix).replace("@T@", kind).replace("@C@", raw)
    files[SRC / "GeneratedModels.swift"] = text
    return files


def skip_text(funcs: list[Func]) -> str:
    """Return the text of the skip list."""
    rows = [f"{f.name}\t{skip_reason(f)}\n" for f in funcs if skip_reason(f) not in ("", "hand")]
    return "".join(rows)

MODEL_TEMPLATE = """
/// A bar of a truss.
public struct Bar@S@: Sendable {
    public var start: Int
    public var end: Int
    public var e: @T@
    public var area: @T@

    /// Make a bar between two nodes.
    public init(start: Int, end: Int, e: @T@, area: @T@) {
        self.start = start
        self.end = end
        self.e = e
        self.area = area
    }
}

/// A member of a frame. `release` is 0 neither, 1 start, 2 end, 3 both.
public struct Member@S@: Sendable {
    public var start: Int
    public var end: Int
    public var e: @T@
    public var area: @T@
    public var inertia: @T@
    public var release: Int32

    /// Make a member between two nodes.
    public init(start: Int, end: Int, e: @T@, area: @T@, inertia: @T@, release: Int32 = 0) {
        self.start = start
        self.end = end
        self.e = e
        self.area = area
        self.inertia = inertia
        self.release = release
    }
}

/// A support: three fix flags (1 fixed) and three spring stiffnesses.
public struct Support@S@: Sendable {
    public var node: Int
    public var fix: [Int32]
    public var spring: [@T@]

    /// Make a support of one node.
    public init(node: Int, fix: [Int32], spring: [@T@] = [0, 0, 0]) {
        self.node = node
        self.fix = fix
        self.spring = spring
    }
}

/// A load on a node: two forces and a moment.
public struct NodalLoad@S@: Sendable {
    public var node: Int
    public var force: [@T@]

    /// Make a load of one node.
    public init(node: Int, force: [@T@]) {
        self.node = node
        self.force = force
    }
}

/// The end forces of a load on a member.
public struct MemberLoad@S@: Sendable {
    public var member: Int
    public var fef: [@T@]

    /// Make the load of one member.
    public init(member: Int, fef: [@T@]) {
        self.member = member
        self.fef = fef
    }
}

/// A truss. `nodes` is the flat list `[x, y, x, y, ...]`.
public struct Truss@S@: Sendable {
    public var nodes: [@T@]
    public var bars: [Bar@S@]
    public var supports: [Support@S@]
    public var loads: [NodalLoad@S@]

    /// Make a truss.
    public init(nodes: [@T@], bars: [Bar@S@], supports: [Support@S@], loads: [NodalLoad@S@]) {
        self.nodes = nodes
        self.bars = bars
        self.supports = supports
        self.loads = loads
    }

    func withRaw(_ body: (UnsafePointer<rm_frame_truss@C@>) -> Int32) throws -> Int32 {
        try require(nodes, multipleOf: 2, name: "nodes")
        let rawBars = bars.map {
            rm_frame_bar@C@(start: $0.start, end: $0.end, e: $0.e, area: $0.area)
        }
        let rawSupports = try supports.map { try $0.raw() }
        let rawLoads = try loads.map { try $0.raw() }
        return nodes.withUnsafeBufferPointer { points in
            rawBars.withUnsafeBufferPointer { barPointer in
                rawSupports.withUnsafeBufferPointer { supportPointer in
                    rawLoads.withUnsafeBufferPointer { loadPointer in
                        let pairs = UnsafeRawPointer(points.baseAddress)?
                            .assumingMemoryBound(to: (@T@, @T@).self)
                        let model = rm_frame_truss@C@(
                            nodes: pairs, n_nodes: points.count / 2,
                            bars: barPointer.baseAddress, n_bars: barPointer.count,
                            supports: supportPointer.baseAddress, n_supports: supportPointer.count,
                            loads: loadPointer.baseAddress, n_loads: loadPointer.count)
                        return withUnsafePointer(to: model) { body($0) }
                    }
                }
            }
        }
    }
}

/// A frame. `nodes` is the flat list `[x, y, x, y, ...]`.
public struct FrameModel@S@: Sendable {
    public var nodes: [@T@]
    public var members: [Member@S@]
    public var supports: [Support@S@]
    public var loads: [NodalLoad@S@]
    public var memberLoads: [MemberLoad@S@]

    /// Make a frame.
    public init(
        nodes: [@T@], members: [Member@S@], supports: [Support@S@], loads: [NodalLoad@S@],
        memberLoads: [MemberLoad@S@] = []
    ) {
        self.nodes = nodes
        self.members = members
        self.supports = supports
        self.loads = loads
        self.memberLoads = memberLoads
    }

    func withRaw(_ body: (UnsafePointer<rm_frame_frame@C@>) -> Int32) throws -> Int32 {
        try require(nodes, multipleOf: 2, name: "nodes")
        let rawMembers = members.map {
            rm_frame_member@C@(
                start: $0.start, end: $0.end, e: $0.e, area: $0.area, inertia: $0.inertia,
                release: $0.release)
        }
        let rawSupports = try supports.map { try $0.raw() }
        let rawLoads = try loads.map { try $0.raw() }
        let rawMemberLoads = try memberLoads.map { try $0.raw() }
        return nodes.withUnsafeBufferPointer { points in
            rawMembers.withUnsafeBufferPointer { memberPointer in
                rawSupports.withUnsafeBufferPointer { supportPointer in
                    rawLoads.withUnsafeBufferPointer { loadPointer in
                        rawMemberLoads.withUnsafeBufferPointer { memberLoadPointer in
                            let pairs = UnsafeRawPointer(points.baseAddress)?
                                .assumingMemoryBound(to: (@T@, @T@).self)
                            let model = rm_frame_frame@C@(
                                nodes: pairs, n_nodes: points.count / 2,
                                members: memberPointer.baseAddress, n_members: memberPointer.count,
                                supports: supportPointer.baseAddress,
                                n_supports: supportPointer.count,
                                loads: loadPointer.baseAddress, n_loads: loadPointer.count,
                                member_loads: memberLoadPointer.baseAddress,
                                n_member_loads: memberLoadPointer.count)
                            return withUnsafePointer(to: model) { body($0) }
                        }
                    }
                }
            }
        }
    }
}

extension Support@S@ {
    func raw() throws -> rm_frame_support@C@ {
        try require(fix, count: 3, name: "fix")
        try require(spring, count: 3, name: "spring")
        return rm_frame_support@C@(
            node: node, fix: (fix[0], fix[1], fix[2]), spring: (spring[0], spring[1], spring[2]))
    }
}

extension NodalLoad@S@ {
    func raw() throws -> rm_frame_nodal_load@C@ {
        try require(force, count: 3, name: "force")
        return rm_frame_nodal_load@C@(node: node, force: (force[0], force[1], force[2]))
    }
}

extension MemberLoad@S@ {
    func raw() throws -> rm_frame_member_load@C@ {
        try require(fef, count: 6, name: "fef")
        return rm_frame_member_load@C@(
            member: member, fef: (fef[0], fef[1], fef[2], fef[3], fef[4], fef[5]))
    }
}
"""


UNIT = {
    "e": "force per area", "g": "force per area", "a_shear": "area", "iy": "length^4",
    "iz": "length^4", "j": "length^4", "l": "length", "x": "length", "depth": "length",
    "w": "force per length", "w1": "force per length", "w2": "force per length",
    "p": "force", "p_cr": "force", "alpha": "1 per temperature", "dt": "temperature",
    "dt_grad": "temperature", "start": "[x, y] in length", "end": "[x, y] in length",
    "up": "direction", "q": "6 end forces", "d": "6 end displacements", "fef": "6 end forces",
    "model": "the model", "work": "work list", "disp": "length and radians",
    "react": "force and force * length", "axial": "force", "strain": "length per length",
    "prescribed": "length and radians", "out_len": "count", "max_iter": "count",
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


RESULT_RULES = (
    (("fef_", "released_fixed_end", "spring_fixed_end"),
     "6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length"),
    (("section_forces",), "[N, V, M] in force, force, force * length"),
    (("section_deflection",), "[u, v] in length"),
    (("inclined_rotation", "frame3d_rotation"), "rotation table, 3 by 3, no unit"),
    (("bar_forces",), "the force of each bar (force)"),
    (("member_end_forces",), "6 end forces for each member, in force, force, force * length"),
    (("local_load", "projected_load"), "[along, across] in force per length"),
)


def result_text(base: str, func: Func) -> str:
    """Return the result text of the table line."""
    outs = [p for p in func.params if p.kind == "arrout"]
    scalar = [p for p in func.params if is_out_pointer(p)]
    if base.endswith("_check"):
        return "no value; it throws when the model is not valid"
    if "solve" in base:
        return "writes `disp` (length, radians) and `react` (force, force * length)"
    for prefixes, text in RESULT_RULES:
        if base.startswith(prefixes):
            return text
    if "stiffness" in base and outs:
        side = int(outs[0].count ** 0.5)
        return f"stiffness table, {side} by {side}, in force and length units"
    if scalar:
        return "one number" + (" (a count)" if scalar[0].ctype == "size_t" else "")
    return "no value, the arguments change"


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
        ins = [p for p in first.params if p.kind in ("arrin", "scalar", "ptr", "model")]
        ins = [p for p in ins if p.name == "out_len" or not p.name.endswith("_len")]
        ins = [p for p in ins if not is_out_pointer(p)]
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


MODEL_FIELDS = {
    "rm_frame_support": ("Support", ["node", "fix", "spring"]),
    "rm_frame_nodal_load": ("NodalLoad", ["node", "force"]),
    "rm_frame_bar": ("Bar", ["start", "end", "e", "area"]),
    "rm_frame_member": ("Member", ["start", "end", "e", "area", "inertia", "release"]),
    "rm_frame_member_load": ("MemberLoad", ["member", "fef"]),
}
MODEL_ITEMS = {
    "rm_frame_truss": ("Truss", {"nodes": 0, "bars": 2, "supports": 4, "loads": 6}),
    "rm_frame_frame": (
        "FrameModel",
        {"nodes": 0, "members": 2, "supports": 4, "loads": 6, "memberLoads": 8},
    ),
}
NODES = re.compile(r"^const (?:double|float) (\w+)\[\d+\]\[2\] = \{(.*)\};$")
STRUCT = re.compile(r"^(rm_frame_\w+?)(_f32)? (\w+)(?:\[\d+\])? = (.*);$")


def split_top(text: str) -> list[str]:
    """Split a C initializer at the commas that are not inside braces."""
    items, depth, start = [], 0, 0
    for index, char in enumerate(text):
        depth += (char == "{") - (char == "}")
        if char == "," and depth == 0:
            items.append(text[start:index].strip())
            start = index + 1
    items.append(text[start:].strip())
    return [item for item in items if item]


def swift_value(text: str) -> str:
    """Return a C initializer value as a Swift value."""
    if text.startswith("{"):
        return "[" + ", ".join(number(v) for v in split_top(text[1:-1])) + "]"
    return number(text)


def struct_init(base: str, suffix: str, text: str) -> str:
    """Return a Swift value for one struct initializer or a name."""
    if not text.startswith("{"):
        return text
    name, fields = MODEL_FIELDS[base]
    items = split_top(text[1:-1])
    pairs = ", ".join(f"{f}: {swift_value(v)}" for f, v in zip(fields, items, strict=False))
    return f"{name}{suffix}({pairs})"


def wrap_items(text: str) -> str:
    """Return the Swift list for a pointer or an array name of a model."""
    return "[" + text[1:] + "]" if text.startswith("&") else text


def model_line(base: str, suffix: str, name: str, text: str) -> str:
    """Return the Swift line of a truss or a frame model."""
    kind, positions = MODEL_ITEMS[base]
    items = split_top(text[1:-1])
    pairs = ", ".join(f"{k}: {wrap_items(items[i])}" for k, i in positions.items())
    return f"        let {name} = {kind}{suffix}({pairs})"


def model_lines(lines: list[str]) -> list[str]:
    """Return the Swift lines that make the model of a block."""
    out = []
    for line in lines:
        nodes = NODES.match(line)
        struct = STRUCT.match(line)
        if nodes:
            kind = "Double" if "double" in line else "Float"
            values = ", ".join(number(v) for v in re.findall(r"-?[\d.]+", nodes.group(2)))
            out.append(f"        let {nodes.group(1)}: [{kind}] = [{values}]")
        elif struct and struct.group(1) in MODEL_ITEMS:
            suffix = "F32" if struct.group(2) else ""
            out.append(model_line(struct.group(1), suffix, struct.group(3), struct.group(4)))
        elif struct and struct.group(1) in MODEL_FIELDS:
            suffix = "F32" if struct.group(2) else ""
            items = split_top(struct.group(4)[1:-1])
            if "[" in line.split("=")[0]:
                value = ", ".join(struct_init(struct.group(1), suffix, i) for i in items)
                value = "[" + value + "]"
            else:
                value = struct_init(struct.group(1), suffix, "{" + ", ".join(items) + "}")
            out.append(f"        let {struct.group(3)} = {value}")
    return out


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
    if param.kind in ("arrout", "rows", "outslice"):
        kind = "[" + SWIFT_ARRAY[param.ctype] + "]"
    else:
        kind = SWIFT_TYPE[param.ctype]
    return f"        let {carg}: {kind} = try "


def replay_block(lines: list[str], by_name: dict[str, Func]) -> str:
    """Return the Swift text of one replay block."""
    decls, call = read_block(lines)
    if call is None or call.group(1) not in by_name:
        return ""
    func = by_name[call.group(1)]
    if skip_reason(func):
        return ""
    out = ["    do {", *model_lines(lines)]
    args = []
    result = ""
    scalars: set[str] = set()
    previous = None
    for param, raw in zip(func.params, call.group(2).split(", "), strict=False):
        carg = re.sub(r"^.*\)", "", raw).strip() if "(*)" in raw else raw
        has_len = previous is not None and previous.kind not in ("rows", "outslice")
        previous = param
        if param.kind == "scalar" and param.name.endswith("_len") and has_len:
            continue
        if param.kind == "model":
            args.append("model: model")
        elif param.kind in ("arrout", "rows", "outslice") or is_out_pointer(param):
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
    out.extend((f'        try replay.compare("{row}", [{", ".join(parts)}])', "    }"))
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
