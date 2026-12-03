import enum
from collections.abc import Sequence
from typing import TypeAlias

Point: TypeAlias = Sequence[float]
Matrix: TypeAlias = tuple[tuple[float, ...], ...]
Vector: TypeAlias = tuple[float, ...]

__version__: str
__all__ = [
    "FrameError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Release",
    "UnknownError",
    "UnstableError",
    "bar_forces",
    "bar_forces_f32",
    "bar_forces_imposed",
    "bar_forces_imposed_f32",
    "check_slices",
    "check_slices_f32",
    "fef_axial_point",
    "fef_axial_point_f32",
    "fef_axial_uniform",
    "fef_axial_uniform_f32",
    "fef_couple",
    "fef_couple_f32",
    "fef_linear",
    "fef_linear_f32",
    "fef_partial_uniform",
    "fef_partial_uniform_f32",
    "fef_point",
    "fef_point_f32",
    "fef_thermal",
    "fef_thermal_f32",
    "fef_uniform",
    "fef_uniform_f32",
    "frame_global_geometric_stiffness",
    "frame_global_geometric_stiffness_f32",
    "frame_global_stiffness",
    "frame_global_stiffness_f32",
    "frame_local_geometric_stiffness",
    "frame_local_geometric_stiffness_f32",
    "frame_local_stiffness",
    "frame_local_stiffness_f32",
    "frame_solve",
    "frame_solve_f32",
    "frame_solve_p_delta",
    "frame_solve_p_delta_f32",
    "frame_solve_prescribed",
    "frame_solve_prescribed_f32",
    "frame_solve_with_axial",
    "frame_solve_with_axial_f32",
    "ldlt_solve",
    "ldlt_solve_f32",
    "local_load",
    "local_load_f32",
    "member_end_forces",
    "member_end_forces_f32",
    "projected_load",
    "projected_load_f32",
    "released_fixed_end",
    "released_fixed_end_f32",
    "released_local_stiffness",
    "released_local_stiffness_f32",
    "section_deflection",
    "section_deflection_couple",
    "section_deflection_couple_f32",
    "section_deflection_f32",
    "section_deflection_linear",
    "section_deflection_linear_f32",
    "section_deflection_point",
    "section_deflection_point_f32",
    "section_forces",
    "section_forces_couple",
    "section_forces_couple_f32",
    "section_forces_f32",
    "section_forces_linear",
    "section_forces_linear_f32",
    "section_forces_point",
    "section_forces_point_f32",
    "spring_fixed_end",
    "spring_fixed_end_f32",
    "spring_local_stiffness",
    "spring_local_stiffness_f32",
    "timoshenko_global_stiffness",
    "timoshenko_global_stiffness_f32",
    "timoshenko_local_stiffness",
    "timoshenko_local_stiffness_f32",
    "truss_global_stiffness",
    "truss_global_stiffness_f32",
    "truss_solve",
    "truss_solve_f32",
    "truss_solve_imposed",
    "truss_solve_imposed_f32",
    "work_len",
]

class Release(enum.IntEnum):
    NEITHER = 0
    START = 1
    END = 2
    BOTH = 3

class LibraryNotFoundError(OSError): ...

class FrameError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class InvalidInputError(FrameError, ValueError): ...
class UnstableError(FrameError, ArithmeticError): ...
class NoValueError(FrameError, ArithmeticError): ...
class NullPointerError(FrameError, ValueError): ...
class PanicError(FrameError, RuntimeError): ...
class UnknownError(FrameError, RuntimeError): ...

def frame_local_stiffness(e: float, a: float, i: float, l: float) -> Matrix: ...
def frame_local_stiffness_f32(e: float, a: float, i: float, l: float) -> Matrix: ...
def frame_global_stiffness(e: float, a: float, i: float, start: Point, end: Point) -> Matrix: ...
def frame_global_stiffness_f32(
    e: float, a: float, i: float, start: Point, end: Point
) -> Matrix: ...
def truss_global_stiffness(e: float, a: float, start: Point, end: Point) -> Matrix: ...
def truss_global_stiffness_f32(e: float, a: float, start: Point, end: Point) -> Matrix: ...
def frame_local_geometric_stiffness(n: float, l: float) -> Matrix: ...
def frame_local_geometric_stiffness_f32(n: float, l: float) -> Matrix: ...
def frame_global_geometric_stiffness(n: float, start: Point, end: Point) -> Matrix: ...
def frame_global_geometric_stiffness_f32(n: float, start: Point, end: Point) -> Matrix: ...
def fef_uniform(w: float, l: float) -> Vector: ...
def fef_uniform_f32(w: float, l: float) -> Vector: ...
def fef_partial_uniform(w: float, a: float, b: float, l: float) -> Vector: ...
def fef_partial_uniform_f32(w: float, a: float, b: float, l: float) -> Vector: ...
def fef_point(p: float, a: float, l: float) -> Vector: ...
def fef_point_f32(p: float, a: float, l: float) -> Vector: ...
def fef_couple(m: float, a: float, l: float) -> Vector: ...
def fef_couple_f32(m: float, a: float, l: float) -> Vector: ...
def ldlt_solve(a: Sequence[float], b: Sequence[float]) -> Vector: ...
def ldlt_solve_f32(a: Sequence[float], b: Sequence[float]) -> Vector: ...
def work_len(n: int) -> int: ...
def check_slices(n: int, work: int, disp: int, react: int) -> None: ...
def check_slices_f32(n: int, work: int, disp: int, react: int) -> None: ...
def local_load(qx: float, qy: float, start: Point, end: Point) -> Vector: ...
def local_load_f32(qx: float, qy: float, start: Point, end: Point) -> Vector: ...
def projected_load(qy: float, start: Point, end: Point) -> Vector: ...
def projected_load_f32(qy: float, start: Point, end: Point) -> Vector: ...
def released_local_stiffness(e: float, a: float, i: float, l: float, release: int) -> Matrix: ...
def released_local_stiffness_f32(
    e: float, a: float, i: float, l: float, release: int
) -> Matrix: ...
def timoshenko_local_stiffness(
    e: float, g: float, a: float, a_shear: float, i: float, l: float
) -> Matrix: ...
def timoshenko_local_stiffness_f32(
    e: float, g: float, a: float, a_shear: float, i: float, l: float
) -> Matrix: ...
def timoshenko_global_stiffness(
    e: float, g: float, a: float, a_shear: float, i: float, start: Point, end: Point
) -> Matrix: ...
def timoshenko_global_stiffness_f32(
    e: float, g: float, a: float, a_shear: float, i: float, start: Point, end: Point
) -> Matrix: ...
def released_fixed_end(l: float, fef: Sequence[float], release: int) -> Vector: ...
def released_fixed_end_f32(l: float, fef: Sequence[float], release: int) -> Vector: ...
def spring_local_stiffness(
    e: float, a: float, i: float, l: float, k1: float, k2: float
) -> Matrix: ...
def spring_local_stiffness_f32(
    e: float, a: float, i: float, l: float, k1: float, k2: float
) -> Matrix: ...
def spring_fixed_end(
    e: float, i: float, l: float, k1: float, k2: float, fef: Sequence[float]
) -> Vector: ...
def spring_fixed_end_f32(
    e: float, i: float, l: float, k1: float, k2: float, fef: Sequence[float]
) -> Vector: ...
def frame_solve(frame: dict, work: list[float], disp: list[float], react: list[float]) -> None: ...
def frame_solve_f32(
    frame: dict, work: list[float], disp: list[float], react: list[float]
) -> None: ...
def member_end_forces(frame: dict, disp: Sequence[float], out: list[float]) -> None: ...
def member_end_forces_f32(frame: dict, disp: Sequence[float], out: list[float]) -> None: ...
def frame_solve_with_axial(
    frame: dict, axial: Sequence[float], work: list[float], disp: list[float], react: list[float]
) -> None: ...
def frame_solve_with_axial_f32(
    frame: dict, axial: Sequence[float], work: list[float], disp: list[float], react: list[float]
) -> None: ...
def frame_solve_p_delta(
    frame: dict,
    max_iter: int,
    tol: float,
    axial: list[float],
    work: list[float],
    disp: list[float],
    react: list[float],
) -> int: ...
def frame_solve_p_delta_f32(
    frame: dict,
    max_iter: int,
    tol: float,
    axial: list[float],
    work: list[float],
    disp: list[float],
    react: list[float],
) -> int: ...
def frame_solve_prescribed(
    frame: dict,
    prescribed: Sequence[float],
    work: list[float],
    disp: list[float],
    react: list[float],
) -> None: ...
def frame_solve_prescribed_f32(
    frame: dict,
    prescribed: Sequence[float],
    work: list[float],
    disp: list[float],
    react: list[float],
) -> None: ...
def fef_thermal(
    e: float, a: float, i: float, alpha: float, dt: float, dt_grad: float, depth: float
) -> Vector: ...
def fef_thermal_f32(
    e: float, a: float, i: float, alpha: float, dt: float, dt_grad: float, depth: float
) -> Vector: ...
def truss_solve(truss: dict, work: list[float], disp: list[float], react: list[float]) -> None: ...
def truss_solve_f32(
    truss: dict, work: list[float], disp: list[float], react: list[float]
) -> None: ...
def bar_forces(truss: dict, disp: Sequence[float], out: list[float]) -> None: ...
def bar_forces_f32(truss: dict, disp: Sequence[float], out: list[float]) -> None: ...
def truss_solve_imposed(
    truss: dict,
    strain: Sequence[float],
    prescribed: Sequence[float],
    work: list[float],
    disp: list[float],
    react: list[float],
) -> None: ...
def truss_solve_imposed_f32(
    truss: dict,
    strain: Sequence[float],
    prescribed: Sequence[float],
    work: list[float],
    disp: list[float],
    react: list[float],
) -> None: ...
def bar_forces_imposed(
    truss: dict, strain: Sequence[float], disp: Sequence[float], out: list[float]
) -> None: ...
def bar_forces_imposed_f32(
    truss: dict, strain: Sequence[float], disp: Sequence[float], out: list[float]
) -> None: ...
def fef_linear(w1: float, w2: float, a: float, b: float, l: float) -> Vector: ...
def fef_linear_f32(w1: float, w2: float, a: float, b: float, l: float) -> Vector: ...
def fef_axial_uniform(n: float, l: float) -> Vector: ...
def fef_axial_uniform_f32(n: float, l: float) -> Vector: ...
def fef_axial_point(p: float, a: float, l: float) -> Vector: ...
def fef_axial_point_f32(p: float, a: float, l: float) -> Vector: ...
def section_forces(q: Sequence[float], w: float, n: float, l: float, x: float) -> Vector: ...
def section_forces_f32(q: Sequence[float], w: float, n: float, l: float, x: float) -> Vector: ...
def section_deflection(
    d: Sequence[float], e: float, i: float, w: float, l: float, x: float
) -> Vector: ...
def section_deflection_f32(
    d: Sequence[float], e: float, i: float, w: float, l: float, x: float
) -> Vector: ...
def section_forces_point(q: Sequence[float], p: float, a: float, l: float, x: float) -> Vector: ...
def section_forces_point_f32(
    q: Sequence[float], p: float, a: float, l: float, x: float
) -> Vector: ...
def section_forces_linear(
    q: Sequence[float], w1: float, w2: float, a: float, b: float, l: float, x: float
) -> Vector: ...
def section_forces_linear_f32(
    q: Sequence[float], w1: float, w2: float, a: float, b: float, l: float, x: float
) -> Vector: ...
def section_forces_couple(q: Sequence[float], m: float, a: float, l: float, x: float) -> Vector: ...
def section_forces_couple_f32(
    q: Sequence[float], m: float, a: float, l: float, x: float
) -> Vector: ...
def section_deflection_point(
    d: Sequence[float], e: float, i: float, p: float, a: float, l: float, x: float
) -> Vector: ...
def section_deflection_point_f32(
    d: Sequence[float], e: float, i: float, p: float, a: float, l: float, x: float
) -> Vector: ...
def section_deflection_couple(
    d: Sequence[float], e: float, i: float, m: float, a: float, l: float, x: float
) -> Vector: ...
def section_deflection_couple_f32(
    d: Sequence[float], e: float, i: float, m: float, a: float, l: float, x: float
) -> Vector: ...
def section_deflection_linear(
    d: Sequence[float], e: float, i: float, load: Sequence[float], l: float, x: float
) -> Vector: ...
def section_deflection_linear_f32(
    d: Sequence[float], e: float, i: float, load: Sequence[float], l: float, x: float
) -> Vector: ...
