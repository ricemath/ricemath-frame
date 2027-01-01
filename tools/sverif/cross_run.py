"""Run fresh SVERIF calls through the Python binding, using binary input/output records.

The Rust tests supply inputs and compare results. This runner computes no references.
"""

import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))
import pyrmathframe as frame


def bits(value: float) -> str:
    """Encode a binary64 value without decimal rounding."""
    return str(struct.unpack("<Q", struct.pack("<d", value))[0])


def flat(value: object):
    """Flatten the binding's matrix or vector result in row order."""
    if isinstance(value, (list, tuple)):
        for item in value:
            yield from flat(item)
    else:
        yield value


def arguments(name: str, values: list) -> list:
    """Group the compact fresh-point arguments into public binding arguments."""
    if name == "released_fixed_end":
        return [values[0], values[2:8], int(values[1])]
    widths = {
        "frame_global_stiffness": [1, 1, 1, 2, 2],
        "truss_global_stiffness": [1, 1, 2, 2],
        "frame_global_geometric_stiffness": [1, 2, 2],
        "local_load": [1, 1, 2, 2],
        "projected_load": [1, 2, 2],
        "timoshenko_global_stiffness": [1, 1, 1, 1, 1, 2, 2],
        "spring_fixed_end": [1, 1, 1, 1, 1, 6],
        "section_deflection_linear": [6, 1, 1, 4, 1, 1],
    }
    layout = widths.get(name)
    if layout is None:
        layout = [6, *([1] * (len(values) - 6))] if name.startswith("section_") else [1] * len(values)
    result, pos = [], 0
    for width in layout:
        result.append(values[pos] if width == 1 else values[pos : pos + width])
        pos += width
    if name == "released_local_stiffness":
        result[-1] = int(result[-1])
    return result


def model_call(name: str, a: list) -> list:
    """Construct the same one-member input model as the Rust fresh-point dispatcher."""
    truss = name.startswith(("truss_", "bar_"))
    model = {
        "nodes": [(0, 0), (a[3], 0)],
        "supports": [(0, (1, 1, 0 if truss else 1), (0, 0, 0))],
        "loads": [(1, (a[4], 0 if truss else a[5], 0 if truss else a[6]))],
    }
    if truss:
        model["bars"] = [(0, 1, a[0], a[1])]
        model["supports"].append((1, (0, 1, 0), (0, 0, 0)))
    else:
        model["members"] = [(0, 1, a[0], a[1], a[2], 0)]
    n = 4 if truss else 6
    work, disp, react = [0.0] * (n * (n + 1)), [0.0] * n, [0.0] * n
    solve = "truss_solve" if truss else "frame_solve"
    if name.endswith("imposed"):
        getattr(frame, "truss_solve_imposed")(
            model, [a[7]], [a[8], 0, 0, 0], work, disp, react
        )
    elif name == "frame_solve_prescribed":
        frame.frame_solve_prescribed(model, [a[8], 0, 0, 0, 0, 0], work, disp, react)
    elif name == "frame_solve_with_axial":
        frame.frame_solve_with_axial(model, [a[7]], work, disp, react)
    elif name == "frame_solve_p_delta":
        frame.frame_solve_p_delta(model, 80, 1e-5, [0.0], work, disp, react)
    else:
        getattr(frame, solve)(model, work, disp, react)
    if name.startswith("bar_") or name == "member_end_forces":
        out = [0.0] * (1 if truss else 6)
        args = [model, *([[a[7]]] if name.endswith("imposed") else []), disp, out]
        getattr(frame, name)(*args)
        return out
    return disp + react


def evaluate(name: str, a: list) -> object:
    """Evaluate through the public Python surface, including caller-owned buffers."""
    if name.startswith(("truss_solve", "bar_forces", "frame_solve", "member_end_forces")):
        return model_call(name, a)
    return getattr(frame, name)(*arguments(name, a))


def main() -> None:
    """Read calls and emit exactly one result or error record per call."""
    for line in sys.stdin:
        name, encoded = line.rstrip("\n").split("\t")
        values = [struct.unpack("<d", struct.pack("<Q", int(x)))[0] for x in encoded.split(",")]
        try:
            result = evaluate(name, values)
            print("ok\t" + ",".join(bits(x) for x in flat(result)))
        except frame.FrameError as error:
            print("err\t" + type(error).__name__)


if __name__ == "__main__":
    main()
