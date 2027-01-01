"""Generate the Kotlin wrapper, the replay, and the function table."""

import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
MARK_START = "<!-- gen:kotlin-functions -->"
MARK_END = "<!-- /gen:kotlin-functions -->"
HEADER_RE = re.compile(r"rm_frame_([A-Za-z0-9_]+)\s*\(")
PUB_RE = re.compile(r"^pub use [\w:]+::\{?([^;]*?)\}?;", re.MULTILINE)
NAME_RE = re.compile(r"[a-z][a-z0-9_]*")
CALL_RE = re.compile(
    r'(?:Uncertainty\.(run|propagate)|Native\.(?:call|fixedString|fixedInt))'
    r'\(\s*"([^"]+)"'
)
OUT_RE = re.compile(r"\bout\[(\d+)\]")
PARAM_RE = re.compile(r"([\w.]+(?:\[\])?)\s+(\w+)")
BRACKET_RE = re.compile(
    r"\[([A-Za-z][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z][A-Za-z0-9_]*)+)\]"
)
KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun",
    "if", "in", "interface", "is", "null", "object", "package", "return",
    "super", "this", "throw", "true", "try", "typealias", "typeof", "val",
    "var", "when", "while",
}
TYPE_KOTLIN = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "String": "String",
    "boolean": "Boolean",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "long[]": "LongArray",
    "int[]": "IntArray",
    "Measured": "Measured",
    "Uncertain[]": "NamedUncertain",
    "FrameException.Kind": "FrameException.Kind",
    "Truss": "JFrame.Truss",
    "TrussF32": "JFrame.TrussF32",
    "FrameModel": "JFrame.FrameModel",
    "FrameF32": "JFrame.FrameF32",
    "Bar": "JFrame.Bar",
    "BarF32": "JFrame.BarF32",
    "Member": "JFrame.Member",
    "MemberF32": "JFrame.MemberF32",
    "Support": "JFrame.Support",
    "SupportF32": "JFrame.SupportF32",
    "NodalLoad": "JFrame.NodalLoad",
    "NodalLoadF32": "JFrame.NodalLoadF32",
    "MemberLoad": "JFrame.MemberLoad",
    "MemberLoadF32": "JFrame.MemberLoadF32",
    "Bar[]": "Array<JFrame.Bar>",
    "BarF32[]": "Array<JFrame.BarF32>",
    "Member[]": "Array<JFrame.Member>",
    "MemberF32[]": "Array<JFrame.MemberF32>",
    "Support[]": "Array<JFrame.Support>",
    "SupportF32[]": "Array<JFrame.SupportF32>",
    "NodalLoad[]": "Array<JFrame.NodalLoad>",
    "NodalLoadF32[]": "Array<JFrame.NodalLoadF32>",
    "MemberLoad[]": "Array<JFrame.MemberLoad>",
    "MemberLoadF32[]": "Array<JFrame.MemberLoadF32>",
}
RETURN_KOTLIN = {
    "void": "Unit",
    "double[]": "NamedDoubles",
    "float[]": "NamedFloats",
    "Uncertain[]": "NamedUncertain",
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "String": "String",
    "FrameException.Kind": "FrameException.Kind",
}
CTORS = {
    "Bar": ["long", "long", "double", "double"],
    "BarF32": ["long", "long", "float", "float"],
    "Member": ["long", "long", "double", "double", "double", "int"],
    "MemberF32": ["long", "long", "float", "float", "float", "int"],
    "Support": ["long", "int[]", "double[]"],
    "SupportF32": ["long", "int[]", "float[]"],
    "NodalLoad": ["long", "double[]"],
    "NodalLoadF32": ["long", "float[]"],
    "MemberLoad": ["long", "double[]"],
    "MemberLoadF32": ["long", "float[]"],
    "Truss": ["double[]", "Bar[]", "Support[]", "NodalLoad[]"],
    "TrussF32": ["float[]", "BarF32[]", "SupportF32[]", "NodalLoadF32[]"],
    "FrameModel": ["double[]", "Member[]", "Support[]", "NodalLoad[]", "MemberLoad[]"],
    "FrameF32": [
        "float[]", "MemberF32[]", "SupportF32[]", "NodalLoadF32[]", "MemberLoadF32[]",
    ],
}
UNITS = {
    "e": "force per area",
    "g": "force per area",
    "a": "area",
    "area": "area",
    "aShear": "area",
    "i": "length to the fourth power",
    "iy": "length to the fourth power",
    "iz": "length to the fourth power",
    "j": "length to the fourth power",
    "l": "length",
    "w": "force per length",
    "w1": "force per length",
    "w2": "force per length",
    "qx": "force per length",
    "qy": "force per length",
    "n": "force",
    "p": "force",
    "m": "force times length",
    "alpha": "per temperature",
    "dt": "temperature",
    "dtGrad": "temperature per length",
    "depth": "length",
    "x": "length",
    "start": "length",
    "end": "length",
    "up": "length",
    "k1": "moment per radian",
    "k2": "moment per radian",
    "release": "release code",
    "cos": "number",
    "sin": "number",
    "q": "end forces",
    "d": "end movement",
    "tol": "number",
    "value": "number",
    "stdDev": "standard deviation",
    "corr": "correlation",
}
END_FORCES = ["n1", "v1", "m1", "n2", "v2", "m2"]
LOCAL_AXES = ["u1", "v1", "turn1", "u2", "v2", "turn2"]
GLOBAL_AXES = ["x1", "y1", "turn1", "x2", "y2", "turn2"]
TRUSS_AXES = ["x1", "y1", "x2", "y2"]
SKIP_STMT = ("if ", "if(", "rows ", "rows=", "System.out", "throw ")
WIDEN = {
    "int": {"int", "long", "double", "float"},
    "double": {"double"},
    "float": {"float"},
    "long": {"long"},
    "double[]": {"double[]"},
    "float[]": {"float[]"},
    "long[]": {"long[]"},
    "int[]": {"int[]"},
    "string": {"String"},
}


@dataclass
class Param:
    """One Java parameter."""

    jtype: str
    name: str
    default: str = ""


@dataclass
class Method:
    """One public Java method."""

    name: str
    jtype: str
    params: list[Param]
    summary: str
    c_name: str
    size: int | None


@dataclass
class Expr:
    """One converted Java expression."""

    code: str
    kind: str
    literal: bool = False
    raw: str = ""


def _die(text: str) -> NoReturn:
    """Stop the generator."""
    message = text
    raise SystemExit(message)


def _read(path: Path) -> str:
    """Return the text of one repository file."""
    return path.read_text(encoding="utf-8")


def _norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def _quote_name(name: str) -> str:
    """Return a Kotlin identifier, quoted when it is a keyword."""
    if name in KEYWORDS:
        return "`" + name + "`"
    return name


def _base_of(c_name: str) -> str:
    """Return the plain function name of a C form."""
    suffixes = ("_f32_propagate", "_f32_u", "_propagate", "_f32", "_u")
    for suffix in suffixes:
        if c_name.endswith(suffix) and len(c_name) > len(suffix):
            return c_name[: -len(suffix)]
    return c_name


def header_names(text: str) -> list[str]:
    """Return C function names in first-seen order."""
    found: list[str] = []
    seen: set[str] = set()
    for name in HEADER_RE.findall(text):
        if name not in seen:
            seen.add(name)
            found.append(name)
    return found


def out_sizes(text: str) -> dict[str, int]:
    """Return fixed output widths from the C header."""
    sizes: dict[str, int] = {}
    for match in re.finditer(r"rm_frame_(\w+)\s*\(([^;]*)\)", text):
        width = OUT_RE.search(match.group(2))
        if width:
            sizes[match.group(1)] = int(width.group(1))
    return sizes


def root_names(text: str) -> list[str]:
    """Return the public function names that the crate root re-exports."""
    names: list[str] = []
    for body in PUB_RE.findall(text):
        for part in body.split(","):
            item = part.strip()
            if NAME_RE.fullmatch(item):
                names.append(item)
    return names


def page_sections(text: str) -> dict[str, dict[str, str]]:
    """Map each functions.md header to its plain line, inputs and result."""
    sections: dict[str, dict[str, str]] = {}
    current = ""
    bucket: dict[str, str] = {}
    for line in text.splitlines():
        if line.startswith("### "):
            if current:
                sections[current] = bucket
            current = line[4:].strip()
            bucket = {}
        elif current and line.startswith("**In plain words:**"):
            bucket["plain"] = line
        elif current and "- **Inputs:**" in line:
            bucket["inputs"] = line.split(":**", 1)[1].strip()
        elif current and "- **Result:**" in line:
            bucket["result"] = line.split(":**", 1)[1].strip()
    if current:
        sections[current] = bucket
    return sections


def _section_for(name: str, sections: dict[str, dict[str, str]]) -> dict[str, str]:
    """Return the functions.md section for one name."""
    if name in sections:
        return sections[name]
    key = _norm(name)
    for header, body in sections.items():
        if _norm(header) == key:
            return body
    return {}


def _c_name_of(body: str) -> str:
    """Return the C function that one Java method implements."""
    match = CALL_RE.search(body)
    if not match:
        return ""
    kind, name = match.group(1), match.group(2)
    if kind == "run":
        return name + "_u"
    if kind == "propagate":
        return name + "_propagate"
    return name


def _summary_of(prefix: str) -> str:
    """Return the first sentence of a javadoc block."""
    comment = prefix.rfind("/**")
    if comment < 0:
        return "Call the Java method."
    block = prefix[comment:prefix.rfind("*/")]
    lines: list[str] = []
    for raw in block.splitlines():
        line = raw.strip()
        if line.startswith("/**"):
            line = line[3:].strip()
        line = line.lstrip("*").strip()
        if line.startswith("@"):
            break
        if line:
            lines.append(line)
    text = " ".join(lines).strip().replace("*/", "").replace("$", "")
    return text or "Call the Java method."


def _parse_params(blob: str) -> list[Param]:
    """Return the parameters of one Java signature."""
    params: list[Param] = []
    depth = 0
    buf: list[str] = []
    parts: list[str] = []
    for char in blob:
        if char == "<":
            depth += 1
            buf.append(char)
        elif char == ">":
            depth -= 1
            buf.append(char)
        elif char == "," and depth == 0:
            parts.append("".join(buf))
            buf = []
        else:
            buf.append(char)
    if "".join(buf).strip():
        parts.append("".join(buf))
    for part in parts:
        match = PARAM_RE.fullmatch(part.strip())
        if not match:
            _die("unparsed parameter " + part.strip())
        params.append(Param(match.group(1), match.group(2)))
    return params


def parse_methods(text: str) -> list[Method]:
    """Return the public static methods of Frame.java."""
    starts = [match.start() for match in re.finditer(r"public static ", text)]
    methods: list[Method] = []
    for index, start in enumerate(starts):
        end = starts[index + 1] if index + 1 < len(starts) else len(text)
        chunk = text[start:end]
        paren = chunk.find("(")
        brace = chunk.find("{")
        if paren < 0 or brace < 0:
            _die("method has no signature")
        head = chunk[:paren]
        name = head.split()[-1]
        jtype = " ".join(head.split()[2:-1])
        params = _parse_params(chunk[paren + 1:brace].rsplit(")", 1)[0])
        body = chunk[brace:]
        c_name = _c_name_of(body)
        if not c_name:
            _die("no C call in " + name)
        methods.append(Method(
            name, jtype, params, _summary_of(text[:start]), c_name, None,
        ))
    return methods


def _attach_sizes(methods: list[Method], sizes: dict[str, int]) -> None:
    """Store the fixed output width on each method."""
    for method in methods:
        base = _base_of(method.c_name)
        if method.c_name in sizes:
            method.size = sizes[method.c_name]
        elif base in sizes:
            method.size = sizes[base]


def _kotlin_type(param: Param) -> str:
    """Return the Kotlin type of one parameter."""
    if param.name == "corr" and param.jtype == "double[]":
        return "DoubleArray?"
    if param.jtype not in TYPE_KOTLIN:
        _die("no Kotlin type for " + param.jtype)
    return TYPE_KOTLIN[param.jtype]


def _ordered_params(method: Method) -> list[Param]:
    """Return parameters with defaults after the required ones."""
    names = {param.name for param in method.params}
    required: list[Param] = []
    optional: list[Param] = []
    for param in method.params:
        default = ""
        if param.name == "corr" and param.jtype == "double[]":
            default = "null"
        elif param.name == "release" and param.jtype == "int":
            default = "0"
        elif param.name.endswith("Len") and param.jtype == "long":
            base = param.name[:-3]
            array = base[:1].lower() + base[1:]
            if array in names:
                default = array + ".size.toLong()"
        item = Param(param.jtype, param.name, default)
        if default:
            optional.append(item)
        else:
            required.append(item)
    return required + optional


def _bracket_names(result: str) -> list[str]:
    """Return identifier lists written in square brackets."""
    match = BRACKET_RE.search(result)
    if not match:
        return []
    return [part.strip().lower() for part in match.group(1).split(",")]


def _square_names(found: list[str]) -> list[str]:
    """Expand a side list into row-major field names."""
    return [row + "_" + col for row in found for col in found]


def _fallback_names(c_name: str, size: int) -> list[str]:
    """Return field names from the function name and the width."""
    end_force = "fef" in c_name or "fixed_end" in c_name or "end_force" in c_name
    names: list[str]
    if size == 6 and end_force:
        names = END_FORCES.copy()
    elif size == 36:
        axes = GLOBAL_AXES if "global" in c_name else LOCAL_AXES
        names = _square_names(axes.copy())
    elif size == 16 and "truss" in c_name:
        names = _square_names(TRUSS_AXES.copy())
    elif size == 3:
        names = ["n", "v", "m"]
    elif size == 2 and "load" in c_name:
        names = ["along", "across"]
    elif size == 2:
        names = ["u", "v"]
    else:
        names = ["v" + str(index) for index in range(size)]
    return names


def _field_names(c_name: str, size: int | None, result: str) -> list[str] | None:
    """Return result field names, or None when the width is not fixed."""
    if size is None:
        return None
    found = _bracket_names(result)
    if found and len(found) == size:
        return found
    if found and len(found) * len(found) == size:
        return _square_names(found)
    return _fallback_names(c_name, size)


def _names_expr(names: list[str] | None) -> str:
    """Return a Kotlin list expression for field names."""
    if not names:
        return "null"
    body = ", ".join('"' + name + '"' for name in names)
    return "listOf(" + body + ")"


def _cell(text: str) -> str:
    """Return one markdown table cell."""
    return " ".join(text.split()).replace("|", "/")


def _reason_for(c_name: str) -> str:
    """Return why one C function has no Kotlin call."""
    if c_name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if c_name == "note_text":
        return "The Java package has no public method. Read the note on the uncertain result."
    if c_name.endswith("_f32_u"):
        return "The Java package has no float measured method."
    if c_name.endswith("_f32_propagate"):
        return "The Java package has no float propagate method."
    if c_name.endswith("_u"):
        return "The Java package has no measured method for this function."
    return "The Java package has no public method for this function."


def _kdoc(method: Method, params: list[Param], names: list[str] | None) -> list[str]:
    """Return the KDoc lines of one wrapper."""
    lines = [
        "    /**",
        "     * " + method.summary,
        "     * Call for `rm_frame_" + method.c_name + "`.",
    ]
    for param in params:
        unit = UNITS.get(param.name, "see the Java method")
        lines.append("     * @param " + param.name + " " + unit)
    if method.jtype != "void":
        label = ", ".join(names) if names else "the Java result"
        lines.append("     * @return " + label)
    lines.extend((
        "     * @throws FrameException when the Java call rejects the input",
        "     */",
    ))
    return lines


def _signature(method: Method, params: list[Param]) -> str:
    """Return the Kotlin signature of one wrapper."""
    rendered: list[str] = []
    for param in params:
        piece = _quote_name(param.name) + ": " + _kotlin_type(param)
        if param.default:
            piece += " = " + param.default
        rendered.append(piece)
    ret = RETURN_KOTLIN.get(method.jtype)
    if ret is None:
        _die("no Kotlin return for " + method.jtype + " in " + method.name)
    args = ", ".join(rendered)
    return "    fun " + method.name + "(" + args + "): " + ret + " {"


def _java_arg(param: Param) -> str:
    """Return one argument of the Java call."""
    if param.jtype == "Measured":
        return param.name + ".toJava()"
    return param.name


def _body_of(method: Method, names: list[str] | None) -> list[str]:
    """Return the body lines of one wrapper."""
    args = ", ".join(_java_arg(param) for param in method.params)
    call = "JFrame." + method.name + "(" + args + ")"
    listed = _names_expr(names)
    if method.jtype == "void":
        return ["        " + call, "    }"]
    if method.jtype == "double[]":
        return ["        return namedDoubles(" + call + ", " + listed + ")", "    }"]
    if method.jtype == "float[]":
        return ["        return namedFloats(" + call + ", " + listed + ")", "    }"]
    if method.jtype == "Uncertain[]":
        return ["        return namedUncertain(" + call + ", " + listed + ")", "    }"]
    return ["        return " + call, "    }"]


def _render_method(method: Method, sections: dict[str, dict[str, str]]) -> list[str]:
    """Return the Kotlin source of one wrapper."""
    section = _section_for(_base_of(method.c_name), sections)
    names = _field_names(method.c_name, method.size, section.get("result", ""))
    params = _ordered_params(method)
    lines = _kdoc(method, params, names)
    lines.append(_signature(method, params))
    lines.extend(_body_of(method, names))
    lines.append("")
    return lines


def _banner(kind: str) -> list[str]:
    """Return the first lines of a generated Kotlin file."""
    return [
        "// DO NOT EDIT. tools/gen_kotlin.py writes this file.",
        "// Generated " + kind + ". Change the generator, then run it again.",
        "package com.ricemath.frame.kotlin",
        "",
    ]


def render_types() -> str:
    """Return Types.kt."""
    lines = _banner("types")
    lines.extend([
        "import com.ricemath.frame.Measured as JMeasured",
        "import com.ricemath.frame.Uncertain as JUncertain",
        "",
        "/**",
        " * A number and its standard deviation.",
        " * A standard deviation of 0 is an exact input.",
        " *",
        " * @property value the nominal value",
        " * @property stdDev the standard deviation, not negative",
        " */",
        "data class Measured(val value: Double, val stdDev: Double = 0.0) {",
        "    private val javaForm: JMeasured = JMeasured(value, stdDev)",
        "",
        "    /** Return the Java measured value. */",
        "    fun toJava(): JMeasured = javaForm",
        "}",
        "",
        "/**",
        " * One output, its standard deviation and its note.",
        " *",
        " * @property value the nominal value",
        " * @property stdDev the standard deviation, in the unit of the output",
        " * @property gradient partial derivatives, in the order of the plain inputs",
        " * @property warnings near-limit notes; the result is still valid",
        " * @property note the unavailable reason, or null when a standard deviation exists",
        " */",
        "class Uncertain(",
        "    val value: Double,",
        "    val stdDev: Double,",
        "    val gradient: DoubleArray,",
        "    val warnings: List<String>,",
        "    val note: String?,",
        ")",
        "",
        "/**",
        " * Double results with a name for each field.",
        " *",
        " * @property names field names, in result order",
        " * @property values the values, in the same order",
        " */",
        "class NamedDoubles(val names: List<String>, val values: DoubleArray) {",
        "    /** Return the named field. */",
        "    operator fun get(name: String): Double = values[indexOf(names, name)]",
        "",
        "    /** Return the fields as text. */",
        "    override fun toString(): String = renderDoubles(names, values)",
        "}",
        "",
        "/**",
        " * Float results with a name for each field.",
        " *",
        " * @property names field names, in result order",
        " * @property values the values, in the same order",
        " */",
        "class NamedFloats(val names: List<String>, val values: FloatArray) {",
        "    /** Return the named field. */",
        "    operator fun get(name: String): Float = values[indexOf(names, name)]",
        "",
        "    /** Return the fields as text. */",
        "    override fun toString(): String = renderFloats(names, values)",
        "}",
        "",
        "/**",
        " * Uncertain results with a name for each field.",
        " *",
        " * @property names field names, in result order",
        " * @property items one uncertain value for each field",
        " */",
        "class NamedUncertain(val names: List<String>, val items: List<Uncertain>) {",
        "    /** Return the named field. */",
        "    operator fun get(name: String): Uncertain = items[indexOf(names, name)]",
        "",
        "    /** Return the fields as text. */",
        "    override fun toString(): String = renderUncertain(names, items)",
        "}",
        "",
        "/** Return the Kotlin view of one Java uncertain value. */",
        "fun fromJava(raw: JUncertain): Uncertain {",
        "    if (!raw.isAvailable) {",
        "        return Uncertain(",
        "            Double.NaN, Double.NaN, doubleArrayOf(), emptyList(),",
        "            raw.unavailableReason,",
        "        )",
        "    }",
        "    return Uncertain(raw.value, raw.stdDev, raw.gradient, raw.warnings.toList(), null)",
        "}",
        "",
        "/** Choose fixed names when they match the width. */",
        "internal fun chooseNames(fixed: List<String>?, size: Int): List<String> {",
        "    if (fixed != null && fixed.size == size) {",
        "        return fixed",
        "    }",
        '    return List(size) { index -> "v" + index }',
        "}",
        "",
        "/** Wrap a Java double array. */",
        "internal fun namedDoubles(raw: DoubleArray, fixed: List<String>?): NamedDoubles {",
        "    return NamedDoubles(chooseNames(fixed, raw.size), raw)",
        "}",
        "",
        "/** Wrap a Java float array. */",
        "internal fun namedFloats(raw: FloatArray, fixed: List<String>?): NamedFloats {",
        "    return NamedFloats(chooseNames(fixed, raw.size), raw)",
        "}",
        "",
        "/** Wrap a Java uncertain array. */",
        "internal fun namedUncertain(",
        "    raw: Array<JUncertain>,",
        "    fixed: List<String>?,",
        "): NamedUncertain {",
        "    val items = raw.map { item -> fromJava(item) }",
        "    return NamedUncertain(chooseNames(fixed, items.size), items)",
        "}",
        "",
        "private fun indexOf(names: List<String>, name: String): Int {",
        "    val index = names.indexOf(name)",
        "    if (index < 0) {",
        '        val message = "no field " + name',
        "        throw IllegalArgumentException(message)",
        "    }",
        "    return index",
        "}",
        "",
        "private fun renderDoubles(names: List<String>, values: DoubleArray): String {",
        '    return names.indices.joinToString(", ") { index ->',
        '        names[index] + "=" + values[index]',
        "    }",
        "}",
        "",
        "private fun renderFloats(names: List<String>, values: FloatArray): String {",
        '    return names.indices.joinToString(", ") { index ->',
        '        names[index] + "=" + values[index]',
        "    }",
        "}",
        "",
        "private fun renderUncertain(names: List<String>, items: List<Uncertain>): String {",
        '    return names.indices.joinToString(", ") { index ->',
        "        val item = items[index]",
        '        names[index] + "=" + item.value + " +/- " + item.stdDev',
        "    }",
        "}",
        "",
    ])
    return "\n".join(lines)


def render_frame(methods: list[Method], sections: dict[str, dict[str, str]]) -> str:
    """Return Frame.kt."""
    lines = _banner("wrappers")
    lines.extend([
        "import com.ricemath.frame.Frame as JFrame",
        "import com.ricemath.frame.FrameException",
        "",
        "/**",
        " * Thin Kotlin calls over the Java frame package.",
        " * The functions do no calculation and make no native call of their own.",
        " */",
        "object Frame {",
    ])
    for method in methods:
        lines.extend(_render_method(method, sections))
    lines.extend(("}", ""))
    return "\n".join(lines)


def _input_fallback(method: Method | None) -> str:
    """Return an inputs cell built from parameter names."""
    if method is None:
        return "none"
    parts: list[str] = []
    for param in method.params:
        if param.name.endswith("Len"):
            continue
        unit = UNITS.get(param.name, "number")
        parts.append("`" + param.name + "` " + unit)
    return ", ".join(parts) if parts else "none"


def _result_fallback(method: Method | None) -> str:
    """Return a result cell when functions.md has no sentence."""
    text = "one number, in the units of the inputs"
    if method is None:
        text = "not in the Kotlin package"
    elif method.jtype == "void":
        text = "filled output lists, in the units of the inputs"
    elif method.jtype in {"double[]", "float[]", "Uncertain[]"} and method.size:
        text = str(method.size) + " numbers, in the units of the inputs"
    elif method.jtype in {"double[]", "float[]", "Uncertain[]"}:
        text = "numbers, in the units of the inputs"
    elif method.jtype == "String":
        text = "text"
    elif method.jtype in {"long", "int"}:
        text = "a count"
    return text


def _method_for_base(base: str, methods: list[Method]) -> Method | None:
    """Return the plain method for a table row, or another form."""
    ranked = {"plain": 0, "f32": 1, "u": 2, "propagate": 3}
    best: Method | None = None
    best_rank = 9
    for method in methods:
        if _base_of(method.c_name) != base:
            continue
        kind = "plain"
        if method.c_name.endswith("_propagate"):
            kind = "propagate"
        elif method.c_name.endswith("_u"):
            kind = "u"
        elif method.c_name.endswith("_f32"):
            kind = "f32"
        if ranked[kind] < best_rank:
            best = method
            best_rank = ranked[kind]
    return best


def _table_rows(
    order: list[str],
    methods: list[Method],
    sections: dict[str, dict[str, str]],
    missing: set[str],
) -> list[str]:
    """Return markdown rows, one plain function per row."""
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    for base in order:
        section = _section_for(base, sections)
        method = _method_for_base(base, methods)
        inputs = section.get("inputs") or _input_fallback(method)
        result = section.get("result") or _result_fallback(method)
        if method is None or base in missing:
            result = "Not in the Kotlin package. " + result
        rows.append("| `" + base + "` | " + _cell(inputs) + " | " + _cell(result) + " |")
    return rows


def _extra_bases(names: list[str], seen: set[str]) -> list[str]:
    """Return batch and bulk names that the table does not yet list."""
    extra: list[str] = []
    for name in names:
        if name in seen:
            continue
        if "batch" in name or "bulk" in name:
            extra.append(name)
    return extra


def render_table(
    headers: list[str],
    methods: list[Method],
    sections: dict[str, dict[str, str]],
    roots: list[str],
    missing: set[str],
) -> str:
    """Return the generated region of the page."""
    order: list[str] = []
    seen: set[str] = set()
    for name in headers:
        base = _base_of(name)
        if base not in seen:
            seen.add(base)
            order.append(base)
    for name in _extra_bases(list(sections) + roots, seen):
        seen.add(name)
        order.append(name)
    lines = _table_rows(order, methods, sections, missing)
    lines.append("")
    for name in roots:
        section = _section_for(name, sections)
        plain = section.get("plain", "")
        if not plain:
            _die("functions.md has no plain words for " + name)
        lines.extend(("### " + name, "", plain, ""))
    return "\n".join(lines).rstrip() + "\n"


def _render_tsv(missing: list[str]) -> str:
    """Return the not-in-this-package table."""
    rows = [name + "\t" + _reason_for(name) for name in sorted(missing)]
    return "\n".join(rows) + ("\n" if rows else "")


def splice(page: str, block: str) -> str:
    """Replace the generated region of the Kotlin page."""
    if MARK_START not in page or MARK_END not in page:
        _die("kotlin/README.md has no function markers")
    pre, rest = page.split(MARK_START, 1)
    _old, post = rest.split(MARK_END, 1)
    middle = MARK_START + "\n" + block.rstrip() + "\n" + MARK_END
    return pre + middle + post


class Scan:
    """Read one Java expression."""

    def __init__(self, text: str, methods: dict[str, list[Method]]) -> None:
        """Store the expression and the Java methods."""
        self.text = text
        self.methods = methods
        self.at = 0

    def skip(self) -> None:
        """Pass spaces."""
        while self.at < len(self.text) and self.text[self.at].isspace():
            self.at += 1

    def _peek(self) -> str:
        """Return the next character, or empty at the end."""
        self.skip()
        if self.at >= len(self.text):
            return ""
        return self.text[self.at]

    def _take(self, token: str) -> None:
        """Require one exact token."""
        self.skip()
        if not self.text.startswith(token, self.at):
            _die("expected " + token + " in " + self.text[self.at:self.at + 40])
        self.at += len(token)

    def parse(self) -> Expr:
        """Parse one expression."""
        self.skip()
        if self.text.startswith("new", self.at) and self._boundary(3):
            return self._parse_new()
        if self._peek() == '"':
            return self._parse_string()
        if self._peek() == "-" or self._peek().isdigit() or self._peek() == ".":
            return self._parse_number()
        return self._parse_name()

    def _boundary(self, size: int) -> bool:
        """Tell whether a word ends after size characters."""
        end = self.at + size
        return end >= len(self.text) or not self.text[end].isalnum()

    def _parse_string(self) -> Expr:
        """Parse one quoted string."""
        self._take('"')
        buf: list[str] = []
        while self.at < len(self.text) and self.text[self.at] != '"':
            buf.append(self.text[self.at])
            self.at += 1
        self._take('"')
        raw = '"' + "".join(buf) + '"'
        return Expr(raw, "string", literal=True, raw=raw)

    def _parse_number(self) -> Expr:
        """Parse one numeric literal."""
        self.skip()
        start = self.at
        if self.text[self.at] == "-":
            self.at += 1
        while self.at < len(self.text) and self.text[self.at] in "0123456789.eE":
            self.at += 1
        if self.at < len(self.text) and self.text[self.at] in "fFlL":
            self.at += 1
        raw = self.text[start:self.at]
        return Expr(raw, _number_kind(raw), literal=True, raw=raw)

    def _parse_new(self) -> Expr:
        """Parse a Java new expression."""
        self._take("new")
        type_name = self._qual()
        if self._peek() == "[":
            return self._parse_array(type_name)
        self._take("(")
        args = self._list_until(")")
        return self._render_ctor(type_name, args)

    def _parse_array(self, type_name: str) -> Expr:
        """Parse a new array expression."""
        self._take("[")
        if self._peek() == "]":
            self._take("]")
            self._take("{")
            return self._render_init(type_name, self._list_until("}"))
        size = self.parse()
        self._take("]")
        return _blank_array(type_name, size)

    def _parse_name(self) -> Expr:
        """Parse a name or a call."""
        qual = self._qual()
        if self._peek() != "(":
            return Expr(qual, "name")
        self._take("(")
        args = self._list_until(")")
        return self._render_call(qual, args)

    def _qual(self) -> str:
        """Read a dotted name."""
        self.skip()
        start = self.at
        while self.at < len(self.text):
            char = self.text[self.at]
            if not char.isalnum() and char not in "._":
                break
            self.at += 1
        if start == self.at:
            _die("expected a name in " + self.text[:80])
        return self.text[start:self.at]

    def _list_until(self, closer: str) -> list[Expr]:
        """Parse comma-separated expressions."""
        items: list[Expr] = []
        if self._peek() == closer:
            self._take(closer)
            return items
        items.append(self.parse())
        while self._peek() == ",":
            self._take(",")
            items.append(self.parse())
        self._take(closer)
        return items

    def _render_ctor(self, type_name: str, args: list[Expr]) -> Expr:
        """Return a Kotlin constructor call."""
        simple = type_name.rsplit(".", maxsplit=1)[-1]
        types = CTORS.get(simple)
        if types is None:
            _die("no constructor for " + simple)
        if len(types) != len(args):
            _die("constructor arity " + simple)
        fitted = list(starmap(_fit, zip(args, types, strict=True)))
        code = "JFrame." + simple + "(" + ", ".join(fitted) + ")"
        return Expr(code, simple)

    def _render_init(self, type_name: str, args: list[Expr]) -> Expr:
        """Return a Kotlin array builder."""
        simple = type_name.rsplit(".", maxsplit=1)[-1]
        kind, maker, target = _init_kind(simple)
        if target:
            fitted = [_fit(arg, target) for arg in args]
            return Expr(maker + "(" + ", ".join(fitted) + ")", kind)
        inner = ", ".join(arg.code for arg in args)
        return Expr("arrayOf(" + inner + ")", simple + "[]")

    def _render_call(self, qual: str, args: list[Expr]) -> Expr:
        """Return a Kotlin call."""
        if qual == "compare":
            inner = ", ".join(arg.code for arg in args)
            return Expr("compare(" + inner + ")", "unit")
        if not qual.startswith("Frame."):
            _die("unexpected call " + qual)
        name = qual.split(".", 1)[1]
        chosen = _pick(name, args, self.methods)
        zipped = zip(args, chosen.params, strict=True)
        pairs = [param.name + " = " + _fit(arg, param.jtype) for arg, param in zipped]
        code = "Frame." + name + "(" + ", ".join(pairs) + ")"
        return Expr(code, chosen.jtype)


def _number_kind(raw: str) -> str:
    """Return the kind of one numeric literal."""
    if raw[-1] in "fF":
        return "float"
    if raw[-1] in "lL":
        return "long"
    if "." in raw or "e" in raw.lower():
        return "double"
    return "int"


def _init_kind(simple: str) -> tuple[str, str, str]:
    """Return the array kind, the builder and the element target."""
    table = {
        "double": ("double[]", "doubleArrayOf", "double"),
        "float": ("float[]", "floatArrayOf", "float"),
        "long": ("long[]", "longArrayOf", "long"),
        "int": ("int[]", "intArrayOf", "int"),
    }
    if simple in table:
        return table[simple]
    return simple + "[]", "arrayOf", ""


def _blank_array(type_name: str, size: Expr) -> Expr:
    """Return an empty Kotlin array of one size."""
    simple = type_name.rsplit(".", maxsplit=1)[-1]
    makers = {
        "double": ("DoubleArray", "double[]"),
        "float": ("FloatArray", "float[]"),
        "long": ("LongArray", "long[]"),
        "int": ("IntArray", "int[]"),
    }
    if simple not in makers:
        _die("blank array " + simple)
    maker, kind = makers[simple]
    return Expr(maker + "(" + size.code + ")", kind)


def _fit(expr: Expr, target: str) -> str:
    """Format a literal for the Java parameter type."""
    if not expr.literal or expr.kind == "string":
        return expr.code
    return _format_literal(expr.raw, target)


def _format_literal(raw: str, target: str) -> str:
    """Return a Kotlin literal for one target type."""
    text = raw[:-1] if raw[-1] in "fFlL" else raw
    if target == "double":
        if "." not in text and "e" not in text.lower():
            return text + ".0"
        return text
    if target == "float":
        body = text if "." in text or "e" in text.lower() else text + ".0"
        return body + "f"
    if target == "long":
        return text + "L"
    if target == "int":
        return text.split(".", 1)[0]
    return raw


def _score_arg(kind: str, jtype: str) -> int:
    """Score one argument against one parameter type."""
    if kind == jtype:
        return 3
    if kind == "name":
        return 1
    allowed = WIDEN.get(kind, {kind})
    if jtype in allowed:
        return 2
    simple = jtype.replace("[]", "")
    if kind in {simple, jtype}:
        return 3
    return -1


def _pick(name: str, args: list[Expr], methods: dict[str, list[Method]]) -> Method:
    """Choose the Java overload that matches the arguments."""
    best: Method | None = None
    best_score = -1
    for method in methods.get(name, []):
        if len(method.params) != len(args):
            continue
        total = 0
        ok = True
        for arg, param in zip(args, method.params, strict=True):
            one = _score_arg(arg.kind, param.jtype)
            if one < 0:
                ok = False
                break
            total += one
        if ok and total > best_score:
            best = method
            best_score = total
    if best is None:
        _die("no overload for " + name)
    return best


def _split_statements(body: str) -> list[str]:
    """Split the Java main body on semicolons outside parentheses."""
    parts: list[str] = []
    buf: list[str] = []
    depth = 0
    quote = False
    for char in body:
        if quote:
            buf.append(char)
            if char == '"':
                quote = False
            continue
        if char == '"':
            quote = True
            buf.append(char)
        elif char in "([":
            depth += 1
            buf.append(char)
        elif char in ")]":
            depth -= 1
            buf.append(char)
        elif char == ";" and depth == 0:
            parts.append("".join(buf))
            buf = []
        else:
            buf.append(char)
    tail = "".join(buf).strip()
    if tail:
        parts.append(tail)
    return parts


def _peel(stmt: str) -> tuple[str, str, str]:
    """Return leading braces, the statement and extra trailing braces."""
    text = stmt.strip()
    lead: list[str] = []
    while text[:1] in "{}":
        lead.append(text[0])
        text = text[1:].strip()
    trail: list[str] = []
    extra_close = text.endswith("}") and text.count("}") > text.count("{")
    extra_open = text.endswith("{") and text.count("{") > text.count("}")
    while text and (extra_close or extra_open):
        trail.append(text[-1])
        text = text[:-1].strip()
        extra_close = text.endswith("}") and text.count("}") > text.count("{")
        extra_open = text.endswith("{") and text.count("{") > text.count("}")
    return "".join(lead), text, "".join(reversed(trail))


def _main_body(text: str) -> str:
    """Return the inside of ReferenceTest.main."""
    start = text.index("public static void main")
    open_at = text.index("{", start)
    depth = 0
    for index in range(open_at, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[open_at + 1:index]
    _die("main method does not close")


def _convert_statement(stmt: str, methods: dict[str, list[Method]]) -> str | None:
    """Return one Kotlin statement, or None when the Java line is bookkeeping."""
    if stmt.startswith(SKIP_STMT):
        return None
    matched = re.match(r"^([\w.\[\]]+)\s+(\w+)\s*=\s*(.*)$", stmt, re.DOTALL)
    if matched:
        scan = Scan(matched.group(3).strip(), methods)
        expr = scan.parse()
        scan.skip()
        if scan.at != len(scan.text):
            _die("leftover assignment " + stmt[:80])
        return "val " + matched.group(2) + " = " + expr.code
    if stmt.startswith(("compare(", "Frame.")):
        scan = Scan(stmt, methods)
        expr = scan.parse()
        scan.skip()
        if scan.at != len(scan.text):
            _die("leftover " + stmt[:80])
        return expr.code
    _die("unparsed statement " + stmt[:80])


def _compared_names(statements: list[str]) -> list[str]:
    """Return the function names passed to compare, in order."""
    names: list[str] = []
    for stmt in statements:
        match = re.match(r'compare\("([^"]+)"', stmt)
        if match:
            names.append(match.group(1))
    return names


def _indent(depth: int) -> str:
    """Return the indent of one generated line."""
    return "    " * depth


def _emit_braces(lines: list[str], braces: str, depth: int) -> int:
    """Append block braces and return the new depth."""
    current = depth
    for brace in braces:
        if brace == "{":
            lines.append(_indent(current) + "run {")
            current += 1
        elif current > 1:
            current -= 1
            lines.append(_indent(current) + "}")
    return current


def render_replay(reference: str, methods: list[Method], covered: list[str]) -> str:
    """Return Replay.kt."""
    grouped: dict[str, list[Method]] = {}
    for method in methods:
        grouped.setdefault(method.name, []).append(method)
    lines = _banner("replay")
    lines.extend([
        "import com.ricemath.frame.Frame as JFrame",
        "import java.nio.file.Files",
        "import java.nio.file.Path",
        "",
        "/** Replay the rows that the Java reference test compares. */",
        "fun replay(path: String) {",
        "    val rows = Files.readAllLines(Path.of(path))",
        "    var row = 0",
        "    fun compare(name: String, vararg parts: Any?) {",
        '        val fields = rows[row].split("\\t")',
        "        row += 1",
        "        if (fields[0] != name) {",
        "            val message = name",
        "            throw IllegalStateException(message)",
        "        }",
        "        val got = ArrayList<Double>()",
        "        for (part in parts) {",
        "            flatten(part, got)",
        "        }",
        "        if (got.size != fields.size - 1) {",
        '            val message = "output count " + name',
        "            throw IllegalStateException(message)",
        "        }",
        "        for (index in got.indices) {",
        "            val want = fields[index + 1].toDouble()",
        "            val left = java.lang.Double.doubleToLongBits(got[index])",
        "            val right = java.lang.Double.doubleToLongBits(want)",
        "            if (left != right) {",
        '                val message = name + " got " + got[index] + " expected " + want',
        "                throw IllegalStateException(message)",
        "            }",
        "        }",
        "    }",
    ])
    emitted: list[str] = []
    depth = 1
    for raw in _split_statements(_main_body(reference)):
        lead, stmt, trail = _peel(raw)
        depth = _emit_braces(lines, lead, depth)
        if stmt:
            code = _convert_statement(stmt, grouped)
            if code:
                lines.append(_indent(depth) + code)
                emitted.append(code)
        depth = _emit_braces(lines, trail, depth)
    while depth > 1:
        depth -= 1
        lines.append(_indent(depth) + "}")
    if not any(item.startswith("compare(") for item in emitted):
        _die("replay converted no comparisons")
    seen = set(_compared_names(emitted))
    lines.extend([
        "    if (row != rows.size) {",
        '        val message = "reference row count"',
        "        throw IllegalStateException(message)",
        "    }",
    ])
    for name in covered:
        if name not in seen:
            lines.append(
                '    println("no replay data: '
                + name
                + ': the Java reference test does not compare this function")'
            )
    lines.extend([
        '    println("C reference: " + row + " functions passed")',
        "}",
        "",
        "private fun flatten(part: Any?, out: MutableList<Double>) {",
        "    when (part) {",
        "        null -> Unit",
        "        is NamedDoubles -> for (value in part.values) out.add(value)",
        "        is NamedFloats -> for (value in part.values) out.add(value.toDouble())",
        "        is DoubleArray -> for (value in part) out.add(value)",
        "        is FloatArray -> for (value in part) out.add(value.toDouble())",
        "        is LongArray -> for (value in part) out.add(value.toDouble())",
        "        is IntArray -> for (value in part) out.add(value.toDouble())",
        "        is Double -> out.add(part)",
        "        is Float -> out.add(part.toDouble())",
        "        is Long -> out.add(part.toDouble())",
        "        is Int -> out.add(part.toDouble())",
        "        else -> {",
        '            val message = "cannot read " + part.javaClass.name',
        "            throw IllegalStateException(message)",
        "        }",
        "    }",
        "}",
        "",
    ])
    return "\n".join(lines)


def build() -> dict[str, str]:
    """Return the generated path texts."""
    frame_h = _read(ROOT / "capi/include/ricemath_frame.h")
    uncertain_h = _read(ROOT / "capi/include/ricemath_frame_uncertain.h")
    names = header_names(frame_h) + [
        name for name in header_names(uncertain_h) if name not in set(header_names(frame_h))
    ]
    if not names:
        _die("the C headers list no function")
    sizes = out_sizes(frame_h)
    sizes.update(out_sizes(uncertain_h))
    methods = parse_methods(_read(ROOT / "java/src/main/java/com/ricemath/frame/Frame.java"))
    _attach_sizes(methods, sizes)
    known = set(names)
    for method in methods:
        if method.c_name not in known:
            _die("Java calls " + method.c_name + " but the headers do not list it")
    covered = {method.c_name for method in methods}
    missing = [name for name in names if name not in covered]
    sections = page_sections(_read(ROOT / "docs/pages/functions.md"))
    # The number forms of src/generated/ follow their plain function and have their own task.
    generated = {
        found
        for path in (ROOT / "src/generated").glob("*.rs")
        for found in re.findall(r"^pub fn (\w+)", _read(path), re.MULTILINE)
    }
    roots = [name for name in root_names(_read(ROOT / "src/lib.rs")) if name not in generated]
    page = splice(
        _read(ROOT / "kotlin/README.md"),
        render_table(names, methods, sections, roots, set(missing)),
    )
    kotlin = "kotlin/src/main/kotlin/com/ricemath/frame/kotlin"
    test = "kotlin/src/test/kotlin/com/ricemath/frame/kotlin"
    reference = _read(ROOT / "java/src/test/java/com/ricemath/frame/ReferenceTest.java")
    covered_names = [method.c_name for method in methods]
    return {
        kotlin + "/Types.kt": render_types(),
        kotlin + "/Frame.kt": render_frame(methods, sections),
        test + "/Replay.kt": render_replay(reference, methods, covered_names),
        "kotlin/not-in-this-package.tsv": _render_tsv(missing),
        "kotlin/README.md": page,
    }


def write_all(files: dict[str, str]) -> None:
    """Write the generated files."""
    for rel, text in files.items():
        path = ROOT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        print("wrote", rel)


def check_all(files: dict[str, str]) -> int:
    """Fail when a generated file differs."""
    bad = 0
    for rel, text in files.items():
        path = ROOT / rel
        current = path.read_text(encoding="utf-8") if path.exists() else ""
        if current != text:
            print("differs", rel)
            bad += 1
    if bad:
        print("gen_kotlin: FAILED")
        return 1
    print("gen_kotlin: ok")
    return 0


def main() -> int:
    """Write the Kotlin package, or check it with --check."""
    files = build()
    if "--check" in sys.argv:
        return check_all(files)
    write_all(files)
    return 0


if __name__ == "__main__":
    sys.exit(main())
