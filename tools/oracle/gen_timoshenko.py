"""Generate independent Timoshenko member stiffness references."""

import argparse
import datetime as dt
import math
import platform
from importlib import import_module
from importlib.metadata import version
from pathlib import Path

import numpy as np

mp = import_module("mpmath")
MpMatrix = mp.matrix


def oracle(args: list[str]) -> MpMatrix:
    """Build the 6 by 6 matrix from the stated closed form."""
    e, g, area, shear_area, inertia, length = map(mp.mpf, args)
    phi = 12 * e * inertia / (g * shear_area * length**2)
    factor = e * inertia / ((1 + phi) * length**3)
    bending = mp.matrix(
        [
            [12, 6 * length, -12, 6 * length],
            [6 * length, (4 + phi) * length**2, -6 * length, (2 - phi) * length**2],
            [-12, -6 * length, 12, -6 * length],
            [6 * length, (2 - phi) * length**2, -6 * length, (4 + phi) * length**2],
        ]
    )
    result = mp.matrix(6, 6)
    axial = e * area / length
    result[0, 0] = result[3, 3] = axial
    result[0, 3] = result[3, 0] = -axial
    indices = [1, 2, 4, 5]
    for row in range(4):
        for column in range(4):
            result[indices[row], indices[column]] = factor * bending[row, column]
    return result


def route_x(args: list[str]) -> np.ndarray:
    """Invert cantilever tip flexibility and expand it by relative motion."""
    e, g, area, shear_area, inertia, length = map(float, args)
    flexibility = np.array(
        [
            [
                length**3 / (3 * e * inertia) + length / (g * shear_area),
                length**2 / (2 * e * inertia),
            ],
            [length**2 / (2 * e * inertia), length / (e * inertia)],
        ]
    )
    tip_stiffness = np.linalg.inv(flexibility)
    # Relative tip displacement and rotation with the root moving rigidly.
    relative = np.array(
        [
            [-1.0, -length, 1.0, 0.0],
            [0.0, -1.0, 0.0, 1.0],
        ]
    )
    bending = relative.T @ tip_stiffness @ relative
    result = np.zeros((6, 6))
    axial = e * area / length
    result[0, 0] = result[3, 3] = axial
    result[0, 3] = result[3, 0] = -axial
    indices = [1, 2, 4, 5]
    result[np.ix_(indices, indices)] = bending
    return result


def globalize(matrix: np.ndarray, cosine: float, sine: float) -> np.ndarray:
    """Rotate a local member matrix into global axes."""
    transform = np.zeros((6, 6))
    for node in (0, 3):
        transform[node, node] = cosine
        transform[node, node + 1] = sine
        transform[node + 1, node] = -sine
        transform[node + 1, node + 1] = cosine
        transform[node + 2, node + 2] = 1.0
    return transform.T @ matrix @ transform


def global_rows(
    shear_area: float,
    length: float,
    length_text: str,
    dtype: type,
) -> list[str]:
    """Make rotated route O and X rows for three member orientations."""
    rows = []
    for start, end in (
        ("0 0", f"{length_text} 0"),
        ("0 0", f"0 {length_text}"),
        ("0 0", f"{3 * length / 5:.17g} {4 * length / 5:.17g}"),
    ):
        sx, sy = map(mp.mpf, start.split())
        ex, ey = map(mp.mpf, end.split())
        actual_length = mp.sqrt((ex - sx) ** 2 + (ey - sy) ** 2)
        cosine, sine = (ex - sx) / actual_length, (ey - sy) / actual_length
        transform = mp.matrix(6, 6)
        for node in (0, 3):
            transform[node, node] = cosine
            transform[node, node + 1] = sine
            transform[node + 1, node] = -sine
            transform[node + 1, node + 1] = cosine
            transform[node + 2, node + 2] = 1
        local_args = [
            "200",
            "200",
            "2",
            format(shear_area, ".17g"),
            "3",
            str(actual_length),
        ]
        with mp.workdps(60):
            exact_global = transform.T * oracle(local_args) * transform
        cos_x = float(ex - sx) / float(actual_length)
        sin_x = float(ey - sy) / float(actual_length)
        x_global = globalize(route_x(local_args), cos_x, sin_x)
        local_matrix = np.asarray(
            [[float(oracle(local_args)[r, c]) for c in range(6)] for r in range(6)],
            dtype=dtype,
        )
        mirror_global = globalize(local_matrix, cos_x, sin_x)
        global_inputs = [
            "200",
            "200",
            "2",
            format(shear_area, ".17g"),
            "3",
            *start.split(),
            *end.split(),
        ]
        for row in range(6):
            for column in range(row, 6):
                value = exact_global[row, column]
                scale = max(abs(value), mp.mpf("1e-300"))
                xvalue = x_global[row, column]
                assert abs(mp.mpf(float(xvalue)) - value) <= mp.mpf("1e-12") * max(
                    scale, 1
                )
                rounded = dtype(mirror_global[row, column])
                error = float(
                    abs(mp.mpf(float(rounded)) - value) / (np.finfo(dtype).eps * scale)
                )
                bound = 2 ** math.ceil(math.log2(max(16, 4 * error)))
                args_text = " ".join(global_inputs)
                rows.append(
                    f"timoshenko_global_stiffness\t{row * 6 + column} {args_text}\t-\t"
                    f"{mp.nstr(value, 25)}\t{mp.nstr(scale, 25)}\t{bound}\t"
                    f"{xvalue:.17g}"
                )
    return rows


def error_rows() -> list[str]:
    """Make input-error rows for local properties and global endpoints."""
    rows = []
    local_valid = ["200", "200", "2", "24", "3", "1"]
    for index, bad, name in (
        (0, "0", "e"),
        (1, "nan", "g"),
        (2, "-1", "a"),
        (3, "0", "a_shear"),
        (4, "inf", "i"),
        (5, "0", "l"),
    ):
        bad_args = local_valid.copy()
        bad_args[index] = bad
        rows.append(
            f"timoshenko_local_stiffness\t0 {' '.join(bad_args)}\t{name}\t0\t1\t16\t0"
        )
    global_valid = [*local_valid[:5], "0", "0", "1", "0"]
    for index, bad, name in (
        (0, "0", "e"),
        (1, "nan", "g"),
        (2, "-1", "a"),
        (3, "0", "a_shear"),
        (4, "inf", "i"),
        (5, "nan", "start"),
        (7, "inf", "end"),
    ):
        bad_args = global_valid.copy()
        bad_args[index] = bad
        rows.append(
            f"timoshenko_global_stiffness\t0 {' '.join(bad_args)}\t{name}\t0\t1\t16\t0"
        )
    rows.append(
        f"timoshenko_global_stiffness\t0 {' '.join([*local_valid[:5], '0', '0', '0', '0'])}"
        "\tend\t0\t1\t16\t0"
    )
    return rows


def generate(date: dt.date, dtype: type) -> None:
    """Write one precision file and measure its roundoff bound."""
    header = (
        f"# gen_timoshenko.py/1 Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {version('scipy')}; {date}; "
        "# scale=max(abs(o),1e-300); k=least power of 2 >=4*mirror error, >=16; "
        "# function\targs (entry then signature arguments)\terror\to\tscale\tk\tx\n"
    )
    rows = []
    for phi_text in ("1e-6", "0.01", "0.3", "1", "5"):
        for length_text in ("1", "3"):
            length = float(length_text)
            shear_area = 12 * 200 * 3 / (float(phi_text) * 200 * 1.5 * length**2)
            args = ["200", "200", "2", format(shear_area, ".17g"), "3", length_text]
            with mp.workdps(60):
                exact = oracle(args)
            xmat = route_x(args)
            for row in range(6):
                for column in range(row, 6):
                    value = exact[row, column]
                    scale = max(abs(value), mp.mpf("1e-300"))
                    xvalue = xmat[row, column]
                    assert abs(mp.mpf(float(xvalue)) - value) <= mp.mpf("1e-12") * scale
                    rounded = dtype(float(value))
                    error = float(
                        abs(mp.mpf(float(rounded)) - value)
                        / (np.finfo(dtype).eps * scale)
                    )
                    bound = 2 ** math.ceil(math.log2(max(16, 4 * error)))
                    inputs = " ".join(args)
                    rows.append(
                        f"timoshenko_local_stiffness\t{row * 6 + column} {inputs}\t-\t"
                        f"{mp.nstr(value, 25)}\t{mp.nstr(scale, 25)}\t{bound}\t{xvalue:.17g}"
                    )
            rows.extend(global_rows(shear_area, length, length_text, dtype))
    rows.extend(error_rows())
    suffix = "_f32" if dtype == np.float32 else ""
    output = (
        Path(__file__).resolve().parents[2]
        / "tests"
        / "data"
        / f"timoshenko{suffix}.tsv"
    )
    output.parent.mkdir(exist_ok=True)
    output.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    with mp.workdps(60):
        generate(args.date, np.float64)
        generate(args.date, np.float32)
