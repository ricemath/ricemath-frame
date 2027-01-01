"""Write the COBOL and C test programs of cobol/ from the C header into one folder."""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEADER = HERE.parents[1] / "capi/include/ricemath_frame.h"
UNCERTAIN_HEADER = HERE.parents[1] / "capi/include/ricemath_frame_uncertain.h"
# These return something else than a status. The frames of the two programs call them.
SKIP = {"rm_frame_error_kind", "rm_frame_error_kind_name", "rm_frame_version"}
ELEMENT_FIXTURES = [
    *("frame_local_stiffness", "frame_global_stiffness", "truss_global_stiffness"),
    *("released_local_stiffness", "released_fixed_end", "fef_uniform", "fef_partial_uniform"),
    *("fef_point", "fef_couple", "fef_linear", "fef_axial_uniform", "fef_axial_point"),
    *("fef_thermal", "local_load", "projected_load", "section_forces", "section_deflection"),
    *("frame_local_geometric_stiffness", "frame_global_geometric_stiffness"),
    *("timoshenko_local_stiffness", "timoshenko_global_stiffness"),
    *("spring_local_stiffness", "spring_fixed_end"),
    *("section_forces_point", "section_forces_linear", "section_forces_couple"),
    *("section_deflection_point", "section_deflection_linear", "section_deflection_couple"),
]
# Inputs of the comparison with C. Any value serves: both programs use the same one.
SCALARS = {"e": "200000000", "g": "80000000", "area": "0.01", "a": "1", "b": "3", "l": "4"}
SCALARS |= {"i": "0.0001", "iy": "0.0001", "iz": "0.0002", "j": "0.0003", "p_cr": "100", "p": "10"}
SCALARS |= {"cos": "0.6", "sin": "0.8", "tol": "0.000001", "alpha": "0.000012", "depth": "0.5"}
SCALARS |= {"x": "2"}
SIZES = {"n": 3, "a_len": 9, "k_len": 9, "bw": 1, "band_len": 6, "node": 0, "count": 2, "len": 3}
SIZES |= {"work_len": 512, "max_iter": 20}
# Array inputs with their own values.
ARRAYS = {
    "start": ["0", "0", "0"],
    "end": ["3", "4", "12"],
    "up": ["0", "1", "0"],
    "a": ["10", "1", "0", "1", "10", "1", "0", "1", "10"],
    "k": ["10", "1", "0", "1", "10", "1", "0", "1", "10"],
    "prescribed": ["0.001", "0", "0", "0", "0", "0"],
    "strain": ["0.001", "0", "0", "0", "0", "0"],
    "axial": ["0.001", "0", "0", "0", "0", "0"],
    "disp": ["0", "0", "0", "0.001", "0.002", "0.003"],
}
# Pointers that are not const but hold input values.
IN_OUT = {"a", "b", "k", "f", "v", "band"}


@dataclass
class Param:
    """One C parameter: its name, its kind and the size of its array."""

    name: str
    kind: str
    size: int


def pointer_kind(base: str) -> str:
    """Return the kind of a pointer or array parameter."""
    kind = "in" if base.startswith("const") else "out"
    return kind + ("size" if "size_t" in base else "")


def parse(text: str) -> Param:
    """Read one parameter of a prototype."""
    match = re.fullmatch(r"(.*?)[ *(]*(\w+)\)?((?:\[\d+\])*)", text)
    if match is None:
        raise ValueError(text)
    base, name, dims = match.group(1), match.group(2), match.group(3)
    size = int(dims[1:-1]) if dims else 0
    kind = {"int32_t": "int", "size_t": "size"}.get(base, "float")
    if "rm_frame_" in base:
        kind = "model"
    elif "(*" in text:
        kind, size = "rows", 6
    elif "*" in text or dims:
        kind = pointer_kind(base)
    return Param(name, kind, size)


def prototypes() -> dict[str, list[Param]]:
    """Return each int32 function with its parameters, without the detail."""
    found = re.findall(r"^int32_t (rm_frame_\w+)\((.*)\);$", HEADER.read_text(), re.MULTILINE)
    return {
        name: [parse(t) for t in body.split(", ") if not t.endswith("*detail")]
        for name, body in found
        # The forms of this language come with its own task: no _ratio or _i64 call.
        if not name.endswith(("_ratio", "_i64"))
    }


@dataclass
class Call:
    """The two programs while one call of one function is written."""

    name: str
    zero: bool
    cob: list[str]
    c: list[str]
    using: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    slot: int = 1
    sizes: int = 1
    outs: int = 0

    @property
    def num(self) -> str:
        """Return the name of the input table."""
        return "VF" if self.name.endswith("_f32") else "VD"

    @property
    def model(self) -> str:
        """Return the model that this function takes."""
        return "TRUSS" if "truss" in self.name or "bar_forces" in self.name else "FRAME"

    def put(self, index: int, text: str) -> None:
        """Set one input value in both programs from the same text."""
        reader = "rm_numf" if self.num == "VF" else "rm_num"
        self.cob.append(f'CALL "{reader}" USING z"{text}" BY REFERENCE {self.num}({index})')
        self.c.append(f'    {reader}("{text}", &{self.num}[{index}]);')

    def add(self, using: str, arg: str) -> None:
        """Add one argument to both calls."""
        self.using.append(using)
        self.args.append(arg)

    def array(self, param: Param) -> None:
        """Add an array that holds input values."""
        base = self.slot * 20
        texts = ARRAYS.get(param.name, [str((k % 5) + 1) for k in range(param.size or 6)])
        for k, text in enumerate(texts[: param.size or len(texts)]):
            self.put(base + k, text)
        self.add(f"BY REFERENCE {self.num}({base})", f"&{self.num}[{base}]")
        self.slot += 1

    def scalar(self, param: Param) -> None:
        """Add a number passed by value."""
        self.put(self.slot, "0" if self.zero else SCALARS.get(param.name, "1.5"))
        self.add(f"BY VALUE {self.num}({self.slot})", f"{self.num}[{self.slot}]")
        self.slot += 1

    def length(self, param: Param, params: list[Param]) -> None:
        """Add a size_t, which is a length or a count."""
        value = SIZES.get(param.name, 6)
        if any(p.kind == "model" for p in params):
            dofs = 4 if self.model == "TRUSS" else 6
            one = param.name in ("axial_len", "strain_len", "out_len")
            value = 1 if one else SIZES.get(param.name, dofs)
        self.cob.append(f"MOVE {value} TO SZ({self.sizes})")
        self.add(f"BY VALUE SZ({self.sizes})", str(value))
        self.sizes += 1

    def result(self, param: Param) -> None:
        """Add a result, which starts with the marker 91."""
        table = self.num + "O"
        if param.kind == "rows":
            ctype = "float" if self.num == "VF" else "double"
            self.add(f"BY REFERENCE {table}(1)", f"({ctype}(*)[6])&{table}[1]")
            return
        offset = 1 + 600 * self.outs
        self.outs += 1
        self.add(f"BY REFERENCE {table}({offset})", f"&{table}[{offset}]")

    def param(self, param: Param, params: list[Param]) -> None:
        """Add one parameter according to its kind."""
        if param.kind == "float":
            self.scalar(param)
        elif param.kind == "size":
            self.length(param, params)
        elif param.kind == "int":
            self.add("BY VALUE RELEASE-CODE", "2")
        elif param.kind == "outsize":
            self.add("BY REFERENCE OUT-SIZE", "&OUT_SIZE")
        elif param.kind == "model":
            model = self.model + ("F32" if self.num == "VF" else "")
            self.add(f"BY REFERENCE M-{model}", f"&M_{model}")
        elif param.kind == "in" or (param.kind == "out" and param.name in IN_OUT):
            self.array(param)
        else:
            self.result(param)

    def dumps(self, label: str) -> None:
        """Print everything that the call could have written."""
        single = self.num == "VF"
        rows = [
            (f"{self.num}(1)", f"&{self.num}[1]", "1600" if single else "3200"),
            (f"{self.num}O(1)", f"&{self.num}O[1]", "12000" if single else "24000"),
            ("OUT-SIZE", "&OUT_SIZE", "8"),
            ("DETAIL-AREA", "&detail", "208"),
        ]
        for part, (cob_ref, c_ref, count) in enumerate(rows):
            self.cob.append(
                f'CALL "rm_dump" USING z"{label}.{part}" BY VALUE RC '
                f"BY REFERENCE {cob_ref} BY VALUE SIZE 8 {count}"
            )
            self.c.append(f'    rm_dump("{label}.{part}", rc, {c_ref}, {count});')

    def write(self, params: list[Param], label: str) -> None:
        """Write the whole call into both programs."""
        self.cob.append("PERFORM RESET-DATA")
        self.c.append("    reset();")
        for param in params:
            self.param(param, params)
        joined = " ".join(self.using)
        self.cob.append(f'CALL "{self.name}" USING {joined} BY REFERENCE DETAIL-AREA RETURNING RC')
        self.c.append(f"    rc = {self.name}({', '.join([*self.args, '&detail'])});")
        self.dumps(label)


def calls_programs(out: Path) -> None:
    """Write calls.cob and calls.c: every function, with good inputs and with zeros."""
    cob: list[str] = []
    c: list[str] = []
    for name, params in prototypes().items():
        if name not in SKIP:
            Call(name, zero=False, cob=cob, c=c).write(params, name)
            Call(name, zero=True, cob=cob, c=c).write(params, name + ".zero")
    for suffix, body in (("cob", cob), ("c", c)):
        text = (HERE / f"calls_frame.{suffix}").read_text()
        (out / f"calls.{suffix}").write_text(text.replace("@CALLS@", "\n".join(body)))


def replay_element(name: str, params: list[Param], *, single: bool) -> list[str]:
    """Return the COBOL branch that replays the fixture rows of one element function."""
    num, res = ("FARG", "VFO") if single else ("ARG", "VDO")
    full = f"rm_frame_{name}" + ("_f32" if single else "")
    using, pos, count, release = [], 2, 0, None
    for param in params:
        if param.kind == "out":
            using.append(f"BY REFERENCE {res}(1)")
            count = param.size
        elif param.kind == "int":
            release = pos
            using.append("BY VALUE RELEASE-CODE")
            pos += 1
        elif param.kind == "in":
            using.append(f"BY REFERENCE {num}({pos})")
            pos += param.size
        else:
            using.append(f"BY VALUE {num}({pos})")
            pos += 1
    lines = [f'WHEN "{name}"']
    if name == "released_fixed_end":
        # The fixture row has the release code before the six forces.
        using = [u.replace(f"{num}(3)", f"{num}(4)") for u in using]
        release = 3
    if release is not None:
        lines.append(f"    MOVE {num}({release}) TO RELEASE-CODE")
    names = ",".join(p.name for p in params)
    joined = " ".join(using)
    lines.append(f'    CALL "{full}" USING {joined} BY REFERENCE DETAIL-AREA RETURNING RC')
    lines.append(
        f'    CALL "rm_judge" USING BY VALUE RC BY REFERENCE {res}(1) BY VALUE {count} '
        f'ENTRY-INDEX SINGLE-FLAG BY REFERENCE z"{names}"'
    )
    return lines


def replay_program(out: Path, *, single: bool) -> None:
    """Write replay.cob or replay_f32.cob from its frame."""
    table = prototypes()
    suffix = "_f32" if single else ""
    branches: list[str] = []
    for name in ELEMENT_FIXTURES:
        branches += replay_element(name, table[f"rm_frame_{name}{suffix}"], single=single)
    marks = {
        "@ELEMENTS@": "\n".join(branches),
        "@F32@": suffix[1:].upper(),
        "@_F32@": suffix,
        "@NUM@": "FARG" if single else "ARG",
        "@RES@": "VFO" if single else "VDO",
        "@TYPE@": "COMP-1" if single else "COMP-2",
        "@SINGLE@": "1" if single else "0",
        "@TOL@": "0.00001" if single else "0.000000000001",
    }
    text = (HERE / "replay_frame.cob").read_text()
    for mark, value in marks.items():
        text = text.replace(mark, value)
    (out / f"replay{suffix}.cob").write_text(text)


FUNC_LINE = re.compile(r"^(int32_t|const char \*) ?(rm_frame_\w+)\((.*)\);$")
HELPERS = (
    "int rm_open(void *path);",
    "int rm_next(void *name, void *a, void *f);",
    "int rm_judge(int rc, void *out, int count, int index, int single, void *names);",
    "int rm_num(void *text, void *out);",
    "int rm_numf(void *text, void *out);",
    "int rm_judge_list(int rc, void *out, int count, int single, void *names);",
    "int rm_arg_count(void);",
    "int rm_case(void);",
    "int rm_summary(void);",
    "int rm_dump(void *label, int rc, void *data, size_t n);",
    "int rm_dump_text(void *label, void *text);",
)


def argument_name(text: str) -> str:
    """Return the identifier of one C parameter."""
    cleaned = re.sub(r"\[[^\]]*\]", "", text)
    cleaned = cleaned.replace("(", " ").replace(")", " ").replace("*", " ")
    return cleaned.split()[-1]


def cobol_argument(text: str) -> str:
    """Return one parameter as cobc passes it. Pointers become void *."""
    text = " ".join(text.split())
    if text == "void" or ("*" not in text and "[" not in text):
        return text
    return "void *" + argument_name(text)


def cobol_signature(ret: str, name: str, args: str) -> str:
    """Return one prototype. float stays float so cobc does not promote it."""
    params = ", ".join(cobol_argument(part) for part in args.split(", "))
    shown = "void *" if "*" in ret else ret
    return f"{shown} {name}({params});"


def write_prototypes() -> None:
    """Write the prototypes cobc must see, or a COMP-1 value arrives as zero."""
    lines = [
        "/* Generated by cobol/tests/gen_tests.py. Do not edit by hand. */",
        "/* Pointers are void *: cobc passes BY REFERENCE data as unsigned char *. */",
        "/* float and double stay, so COMP-1 BY VALUE is not promoted to double. */",
        "#include <stddef.h>",
        "#include <stdint.h>",
    ]
    for line in HEADER.read_text().splitlines():
        found = FUNC_LINE.match(line)
        # The forms of this language come with its own task: no _ratio or _i64 prototype.
        if found and not found.group(2).endswith(("_ratio", "_i64")):
            lines.append(cobol_signature(*found.groups()))
    # The uncertain header: only the _propagate calls (arrays by reference) and the note text.
    for line in UNCERTAIN_HEADER.read_text().splitlines():
        found = FUNC_LINE.match(line)
        name = found.group(2) if found else ""
        if found and (name.endswith("_propagate") or name == "rm_frame_note_text"):
            lines.append(cobol_signature(*found.groups()))
    lines.extend(HELPERS)
    path = HERE.parent / "include" / "callproto.h"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n")


def main() -> None:
    """Write the three programs into the folder of the first argument."""
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    write_prototypes()
    calls_programs(out)
    replay_program(out, single=False)
    replay_program(out, single=True)


if __name__ == "__main__":
    main()
