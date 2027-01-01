"""Run fresh SVERIF calls through the Python binding, using binary input/output records.

The Rust tests supply inputs and compare results. This runner computes no references.
"""

import ctypes
import importlib
import json
import os
import struct
import sys
import threading
from collections.abc import Callable, Iterator
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))
# The binding is loaded from the checkout, without requiring an installed package.
frame = importlib.import_module("pyrmathframe")
functions = importlib.import_module("pyrmathframe._functions")
native = importlib.import_module("pyrmathframe._native")
KINDS = vars(functions)["_KINDS"]
convert = vars(functions)["_convert"]


def bits(value: float) -> str:
    """Encode a binary64 value without decimal rounding."""
    return str(struct.unpack("<Q", struct.pack("<d", value))[0])


def flat(value: object) -> Iterator:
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
        layout = (
            [6, *([1] * (len(values) - 6))] if name.startswith("section_") else [1] * len(values)
        )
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
    if name == "frame_mechanism":
        model["supports"] = []
    n = 4 if truss else 6
    work, disp, react = [0.0] * (n * (n + 1)), [0.0] * n, [0.0] * n
    solve = "truss_solve" if truss else "frame_solve"
    if name.endswith("imposed"):
        SURFACE.truss_solve_imposed(model, [a[7]], [a[8], 0, 0, 0], work, disp, react)
    elif name == "frame_solve_prescribed":
        SURFACE.frame_solve_prescribed(model, [a[8], 0, 0, 0, 0, 0], work, disp, react)
    elif name == "frame_solve_with_axial":
        SURFACE.frame_solve_with_axial(model, [a[7]], work, disp, react)
    elif name == "frame_solve_p_delta":
        SURFACE.frame_solve_p_delta(model, 80, 1e-5, [0.0], work, disp, react)
    else:
        getattr(SURFACE, solve)(model, work, disp, react)
    if name.startswith("bar_") or name == "member_end_forces":
        out = [0.0] * (1 if truss else 6)
        args = [model, *([[a[7]]] if name.endswith("imposed") else []), disp, out]
        getattr(SURFACE, name)(*args)
        return out
    return disp + react


def evaluate(name: str, a: list) -> object:
    """Evaluate through the public Python surface, including caller-owned buffers."""
    if name.startswith(
        ("truss_solve", "bar_forces", "frame_solve", "frame_mechanism", "member_end_forces")
    ):
        return model_call(name, a)
    return getattr(SURFACE, name)(*arguments(name, a))


class CSurface:
    """Call the C exports directly, separately from public Python wrappers."""

    def __getattr__(self, name: str) -> Callable:
        """Use the binding's ABI declarations, checking raw status and output buffers."""

        def call(*args: object) -> object:
            kinds, out = KINDS[name]
            converted, _keep, writes = convert(
                name, kinds, functions.PARAMETERS[name], args, ctypes.c_double
            )
            detail = native.ErrorDetail()
            result = (ctypes.c_double * (out if isinstance(out, int) else 0))()
            count = ctypes.c_size_t()
            output = [ctypes.byref(count)] if out == "n" else [result] if out else []
            export = getattr(native.LIB, "rm_frame_" + name)
            status = export(*converted, *output, ctypes.byref(detail))
            functions.check(status, detail)
            for value, array in writes:
                value[:] = array
            return list(result)

        return call


def transform(value: object, *, encode: bool) -> object:
    """Recursively transport every number as binary64 bits in a JSON string."""
    if isinstance(value, dict):
        return {key: transform(item, encode=encode) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [transform(item, encode=encode) for item in value]
    if value is None:
        return None
    if not isinstance(value, (str, int, float)):
        msg = "transport values must be numbers or encoded bit strings"
        raise TypeError(msg)
    return bits(float(value)) if encode else struct.unpack("<d", struct.pack("<Q", int(value)))[0]


class RemoteSurface:
    """Keep one binding process alive for every call of the Rust test."""

    def __init__(self, binding: str) -> None:
        """Launch a binding adapter with piped, line-buffered transport."""
        commands = {
            "go": ["go", "-C", "go", "run", "../tools/sverif/cross_go.go"],
            "perl": ["perl", "tools/sverif/cross_perl.pl"],
            "node": ["node", "tools/sverif/cross_node.mjs", "node"],
            "excel": ["node", "--experimental-strip-types", "tools/sverif/cross_node.mjs", "excel"],
            "octave": [
                "octave",
                "--no-gui",
                "--no-window-system",
                "--norc",
                "--quiet",
                "--eval",
                "crash_dumps_octave_core(false); addpath('tools/sverif'); cross_octave()",
            ],
        }
        child_read, parent_write = os.pipe()
        parent_read, child_write = os.pipe()
        command = commands[binding]
        self.pid = os.posix_spawnp(
            command[0],
            command,
            os.environ.copy(),
            file_actions=[
                (os.POSIX_SPAWN_DUP2, child_read, 0),
                (os.POSIX_SPAWN_DUP2, child_write, 1),
                (os.POSIX_SPAWN_CLOSE, parent_write),
                (os.POSIX_SPAWN_CLOSE, parent_read),
            ],
        )
        os.close(child_read)
        os.close(child_write)
        self.input = os.fdopen(parent_write, "w", buffering=1)
        self.output = os.fdopen(parent_read)
        self.binding = binding

    def __getattr__(self, name: str) -> Callable:
        """Forward one public function call and copy its writable buffers back."""

        def call(*args: object) -> object:
            payload = json.dumps({"Name": name, "Args": transform(args, encode=True)})
            self.input.write(payload + "\n")
            self.input.flush()
            line = self.output.readline()
            if not line:
                msg = f"{self.binding} exited before replying to {name}"
                raise RuntimeError(msg)
            reply = json.loads(line)
            if "error" in reply:
                functions.check(
                    ["", "InvalidInputError", "UnstableError", "NoValueError"].index(
                        reply["error"]
                    ),
                    native.ErrorDetail(),
                )
            for arg, changed in zip(args, reply.get("args", []), strict=True):
                if isinstance(arg, list) and changed is not None:
                    decoded = transform(changed, encode=False)
                    arg[:] = list(flat(decoded))
            return transform(reply.get("result"), encode=False)

        return call


MODE = sys.argv[1]
SURFACE = (
    CSurface()
    if MODE == "c"
    else frame
    if MODE in {"python", "octave"}
    else RemoteSurface(MODE)
)


def octave_batch() -> None:
    """Feed Octave a complete batch, allowing its input stream to reach EOF."""
    remote = RemoteSurface("octave")
    payload = []
    for line in sys.stdin:
        name, encoded = line.rstrip("\n").split("\t")
        values = transform(encoded.split(","), encode=False)
        assert isinstance(values, list)
        compact = name.startswith(
            ("truss_solve", "bar_forces", "frame_solve", "frame_mechanism", "member_end_forces")
        )
        args = [values] if compact else arguments(name, values)
        payload.append(
            json.dumps({"Name": name, "Args": transform(args, encode=True), "Compact": compact})
        )

    def write() -> None:
        remote.input.write("\n".join(payload) + "\n")
        remote.input.close()

    writer = threading.Thread(target=write)
    writer.start()
    for line in remote.output:
        reply = json.loads(line)
        if "error" in reply:
            print("err\t" + reply["error"])
        else:
            print("ok\t" + ",".join(reply["result"]))
    writer.join()
    _, status = os.waitpid(remote.pid, 0)
    if status:
        sys.exit(1)


def main() -> None:
    """Read calls and emit exactly one result or error record per call."""
    if MODE == "octave":
        octave_batch()
        return
    for line in sys.stdin:
        name, encoded = line.rstrip("\n").split("\t")
        values = [struct.unpack("<d", struct.pack("<Q", int(x)))[0] for x in encoded.split(",")]
        try:
            result = evaluate(name, values)
            print("ok\t" + ",".join(bits(x) for x in flat(result)))
        except frame.FrameError as error:
            print("err\t" + type(error).__name__)
    if isinstance(SURFACE, RemoteSurface):
        SURFACE.input.close()
        SURFACE.output.close()
        _, status = os.waitpid(SURFACE.pid, 0)
        if status:
            sys.exit(1)


if __name__ == "__main__":
    main()
