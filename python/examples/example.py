"""Solve a three-bar truss, recover bar forces and show an instability error."""

import sys

import ricemath_frame as frame


def show(label: str, values: list[float] | tuple[float, ...], spec: str = "%.15g") -> None:
    """Write one line: the label, then each value in the given format."""
    sys.stdout.write(label + "".join(" " + spec % value for value in values) + "\n")


def main() -> None:
    """Print the same lines as the C example."""
    model = {
        "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
        "bars": [(0, 1, 2e8, 0.004), (1, 2, 2e8, 0.004), (0, 2, 2e8, 0.004)],
        "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
        "loads": [(2, (10.0, -20.0, 0.0))],
    }
    work = [0.0] * frame.work_len(6)
    disp, react, forces = [0.0] * 6, [0.0] * 6, [0.0] * 3
    frame.truss_solve(model, work, disp, react)
    show("disp", disp)
    show("react", react)
    frame.bar_forces(model, disp, forces)
    show("bar forces", forces)
    show("fef_uniform", frame.fef_uniform(10.0, 4.0))
    show("fef_uniform_f32", frame.fef_uniform_f32(10.0, 4.0), "%.6g")
    model["supports"] = []
    try:
        frame.truss_solve(model, work, disp, react)
    except frame.FrameError as error:
        sys.stdout.write(
            f"unsupported {error.status} {error.kind} {error.kind_name} index {error.index}\n"
        )


if __name__ == "__main__":
    main()
