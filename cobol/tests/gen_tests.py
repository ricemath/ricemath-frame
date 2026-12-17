"""Write the COBOL and C test programs of cobol/ from the C header into one folder."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_frame.h"
SKIP = {"rm_frame_error_kind", "rm_frame_error_kind_name", "rm_frame_version"}
MODEL_FIXTURES = ("truss_solve", "bar_forces", "frame_solve", "member_end_forces")
ELEMENT_FIXTURES = (
    "frame_local_stiffness frame_global_stiffness truss_global_stiffness released_local_stiffness "
    "released_fixed_end fef_uniform fef_partial_uniform fef_point fef_couple fef_linear "
    "fef_axial_uniform fef_axial_point fef_thermal local_load projected_load section_forces "
    "section_deflection"
).split()
# Inputs of the comparison with C. Any value serves: both programs use the same one.
SCALARS = {"e": "200000000", "g": "80000000", "area": "0.01", "a": "1", "b": "3", "l": "4", "x": "2"}
SCALARS |= {"i": "0.0001", "iy": "0.0001", "iz": "0.0002", "j": "0.0003", "p_cr": "100", "p": "10"}
SCALARS |= {"cos": "0.6", "sin": "0.8", "tol": "0.000001", "alpha": "0.000012", "depth": "0.5"}
SIZES = {"n": 3, "a_len": 9, "k_len": 9, "bw": 1, "band_len": 6, "node": 0, "count": 2, "len": 3}
SIZES |= {"work_len": 512, "max_iter": 20, "react": 6, "disp": 6, "work": 512}


def prototypes() -> list[tuple[str, list[tuple[str, str, int]]]]:
    """Return each int32 function with its parameters as (name, kind, array size)."""
    found = []
    for name, body in re.findall(r"^int32_t (rm_frame_\w+)\((.*)\);$", HEADER.read_text(), re.M):
        params = []
        for text in body.split(", "):
            match = re.fullmatch(r"(.*?)[ *(]*(\w+)\)?((?:\[\d+\])*)", text)
            if match is None:
                raise ValueError(text)
            base, arg, dims = match.group(1), match.group(2), match.group(3)
            size = int(dims[1:-1]) if dims else 0
            if arg == "detail":
                continue
            if "rm_frame_" in base:
                kind = "model"
            elif "(*" in text:
                kind, size = "rows", 6
            elif "*" in text or dims:
                kind = "in" if base.startswith("const") else "out"
                kind += "size" if "size_t" in base else ""
            else:
                kind = {"int32_t": "int", "size_t": "size"}.get(base, "float")
            params.append((arg, kind, size))
        found.append((name, params))
    return found


def values(name: str, arg: str, size: int, sizes: dict[str, int]) -> list[str]:
    """Return the input values of an array parameter."""
    if arg == "start":
        return ["0"] * size
    if arg == "end":
        return ["3", "4", "12"][:size]
    if arg == "up":
        return ["0", "1", "0"]
    if arg in ("a", "k"):
        return ["10", "1", "0", "1", "10", "1", "0", "1", "10"]
    if arg in ("prescribed", "strain", "axial"):
        return ["0.001"] + ["0"] * 5
    if arg == "disp":
        return ["0", "0", "0", "0.001", "0.002", "0.003"]
    count = size or max(sizes.get("len", 3) * 2, 6)
    return [str((k % 5) + 1) for k in range(count)] if "combine" in name or size else ["1"] * count


def length(arg: str, params: list[tuple[str, str, int]], n: int) -> int:
    """Return the value of a size_t parameter."""
    names = [p[0] for p in params]
    if "model" not in names:
        return SIZES.get(arg, 6)
    bars = 1
    table = {"axial_len": bars, "strain_len": bars, "out_len": bars, "work_len": 512}
    return table.get(arg, n if arg.endswith("_len") else SIZES.get(arg, 6))


def one_call(  # noqa: PLR0913
    name: str, params: list, label: str, zero: bool, cob: list[str], c: list[str]
) -> None:
    """Add one call of one function to both programs, then the dump of what it wrote."""
    single = name.endswith("_f32")
    num, ctype, fmt = ("VF", "float", "%f") if single else ("VD", "double", "%lf")
    reader = "rm_numf" if single else "rm_num"
    n = 4 if "truss" in name or "bar_forces" in name else 6
    cob.append("PERFORM RESET-DATA")
    c.append("    { reset();")
    using, args, outs = [], [], []
    slot = size_slot = 1
    sizes = {a: length(a, params, n) for a, kind, _ in params if kind == "size"}
    for arg, kind, size in params:
        if kind == "float":
            text = "0" if zero else SCALARS.get(arg, "1.5")
            cob.append(f'CALL "{reader}" USING z"{text}" BY REFERENCE {num}({slot})')
            c.append(f'    sscanf("{text}", "{fmt}", &{num}[{slot}]);')
            using.append(f"BY VALUE {num}({slot})")
            args.append(f"{num}[{slot}]")
            slot += 1
        elif kind == "int":
            using.append("BY VALUE RELEASE-CODE")
            args.append("2")
        elif kind == "size":
            cob.append(f"MOVE {sizes[arg]} TO SZ({size_slot})")
            using.append(f"BY VALUE SZ({size_slot})")
            args.append(str(sizes[arg]))
            size_slot += 1
        elif kind == "model":
            model = "TRUSS" if "truss" in name or "bar_forces" in name else "FRAME"
            model += "F32" if single else ""
            using.append(f"BY REFERENCE M-{model}")
            args.append(f"&M_{model}")
        elif kind == "in":
            base = slot * 20
            for k, text in enumerate(values(name, arg, size, sizes)):
                cob.append(
                    f'CALL "{reader}" USING z"{text}" BY REFERENCE {num}({base + k})'
                )
                c.append(f'    sscanf("{text}", "{fmt}", &{num}[{base + k}]);')
            using.append(f"BY REFERENCE {num}({base})")
            args.append(f"&{num}[{base}]")
            slot += 1
        elif kind == "outsize":
            using.append("BY REFERENCE OUT-SIZE")
            args.append("&OUT_SIZE")
        elif kind == "rows":
            using.append(f"BY REFERENCE {num}O(1)")
            args.append(f"({ctype}(*)[6])&{num}O[1]")
        else:
            # An input and output array gets values; a result array keeps the marker.
            if arg in ("a", "b", "k", "f", "v", "band"):
                base = slot * 20
                for k, text in enumerate(values(name, arg, 0 if arg != "a" else size, sizes)):
                    cob.append(
                        f'CALL "{reader}" USING z"{text}" BY REFERENCE {num}({base + k})'
                    )
                    c.append(f'    sscanf("{text}", "{fmt}", &{num}[{base + k}]);')
                using.append(f"BY REFERENCE {num}({base})")
                args.append(f"&{num}[{base}]")
                slot += 1
            else:
                offset = 1 + 600 * len(outs)
                outs.append(offset)
                using.append(f"BY REFERENCE {num}O({offset})")
                args.append(f"&{num}O[{offset}]")
    cob.append(f'CALL "{name}" USING {" ".join(using)} BY REFERENCE DETAIL-AREA RETURNING RC')
    c.append(f"    rc = {name}({', '.join([*args, '&detail'])});")
    for part, cob_data, c_data, bytes_ in (
        ("in", num, num, "1600" if single else "3200"),
        ("out", f"{num}O", f"{num}O", "12000" if single else "24000"),
        ("size", "OUT-SIZE", "&OUT_SIZE", "8"),
        ("detail", "DETAIL-AREA", "&detail", "208"),
    ):
        ref = f"{cob_data}(1)" if cob_data.startswith("S") else cob_data
        cptr = f"&{c_data}[1]" if c_data.startswith("S") else c_data
        cob.append(
            f'CALL "rm_dump" USING z"{label}.{part}" BY VALUE RC '
            f"BY REFERENCE {ref} BY VALUE SIZE 8 {bytes_}"
        )
        c.append(f'    rm_dump("{label}.{part}", rc, {cptr}, {bytes_}); }}'[: None if part == "detail" else -2])


def calls_programs(out: Path) -> None:
    """Write calls.cob and calls.c: every function, with good inputs and with zeros."""
    template = Path(__file__).resolve().parent
    cob: list[str] = []
    c: list[str] = []
    for name, params in prototypes():
        one_call(name, params, name, zero=False, cob=cob, c=c)
        one_call(name, params, name + ".zero", zero=True, cob=cob, c=c)
    for suffix, source, body in (("cob", "calls_frame.cob", cob), ("c", "calls_frame.c", c)):
        text = (template / source).read_text()
        (out / f"calls.{suffix}").write_text(text.replace("@CALLS@", "\n".join(body)))


def replay_element(name: str, params: list, single: bool) -> list[str]:
    """Return the COBOL branch that replays the fixture rows of one element function."""
    num = "FARG" if single else "ARG"
    res = "VFO" if single else "VDO"
    full = f"rm_frame_{name}" + ("_f32" if single else "")
    using, pos, count, release = [], 2, 0, None
    for arg, kind, size in params:
        if kind == "out":
            using.append(f"BY REFERENCE {res}(1)")
            count = size
        elif kind == "int":
            release = pos
            using.append("BY VALUE RELEASE-CODE")
            pos += 1
        elif kind == "in":
            using.append(f"BY REFERENCE {num}({pos})")
            pos += size
        else:
            using.append(f"BY VALUE {num}({pos})")
            pos += 1
        if arg == "detail":
            break
    lines = [f'WHEN "{name}"']
    if release is not None and name == "released_fixed_end":
        # The fixture row has the release code before the six forces.
        using = [u.replace(f"{num}(3)", f"{num}(4)") for u in using]
        release = 3
    if release is not None:
        lines.append(f"    MOVE {num}({release}) TO RELEASE-CODE")
    names = ",".join(a for a, _, _ in params)
    lines.append(f'    CALL "{full}" USING {" ".join(using)} BY REFERENCE DETAIL-AREA RETURNING RC')
    lines.append(
        f'    CALL "rm_judge" USING BY VALUE RC BY REFERENCE {res}(1) BY VALUE {count} '
        f'ENTRY-INDEX SINGLE-FLAG BY REFERENCE z"{names}"'
    )
    return lines


def replay_program(out: Path, single: bool) -> None:
    """Write replay.cob or replay_f32.cob from its frame."""
    table = dict(prototypes())
    branches: list[str] = []
    for name in ELEMENT_FIXTURES:
        full = f"rm_frame_{name}" + ("_f32" if single else "")
        branches += replay_element(name, table[full], single)
    text = (Path(__file__).resolve().parent / "replay_frame.cob").read_text()
    text = text.replace("@ELEMENTS@", "\n".join(branches))
    text = text.replace("@F32@", "F32" if single else "").replace("@_F32@", "_f32" if single else "")
    text = text.replace("@NUM@", "FARG" if single else "ARG")
    text = text.replace("@RES@", "VFO" if single else "VDO")
    text = text.replace("@TYPE@", "COMP-1" if single else "COMP-2")
    text = text.replace("@SINGLE@", "1" if single else "0")
    (out / ("replay_f32.cob" if single else "replay.cob")).write_text(text)


def main() -> None:
    """Write the three programs into the folder of the first argument."""
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    calls_programs(out)
    replay_program(out, single=False)
    replay_program(out, single=True)


if __name__ == "__main__":
    main()
