import enum
from collections.abc import Sequence
from fractions import Fraction
from typing import Protocol, TypeAlias, TypedDict, overload

class _Float32(Protocol):
    def __float__(self) -> float: ...

_Real: TypeAlias = float | int | Fraction | _Float32
Point: TypeAlias = Sequence[_Real]
Matrix: TypeAlias = tuple[tuple[float, ...], ...]
Vector: TypeAlias = tuple[float, ...]
B: TypeAlias = list[float]
F: TypeAlias = float
S: TypeAlias = Sequence[F]
V: TypeAlias = Vector

# Private model shapes of the `frame` and `truss` dictionaries, in the C field order of
# python/pyrmathframe/_functions.py (_model). Private, so no public name is added.
class _FrameModel(TypedDict, total=False):
    nodes: Sequence[Sequence[_Real]]  # x, y
    members: Sequence[Sequence[_Real]]  # start, end, e, area, inertia, release code
    supports: Sequence[Sequence[int | Sequence[int] | Sequence[_Real]]]  # node, fix flags, springs
    loads: Sequence[int | Sequence[_Real]]  # node, force
    member_loads: Sequence[int | Sequence[_Real]]  # member, fixed-end forces

class _TrussModel(TypedDict, total=False):
    nodes: Sequence[Sequence[_Real]]  # x, y
    bars: Sequence[Sequence[_Real]]  # start, end, e, area
    supports: Sequence[Sequence[int | Sequence[int] | Sequence[_Real]]]  # node, fix flags, springs
    loads: Sequence[int | Sequence[_Real]]  # node, force

__version__: str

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

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

class NearLimitWarning(UserWarning): ...
class BadStdDevError(FrameError, ValueError): ...
class BadCorrelationError(FrameError, ValueError): ...
class UnavailableError(FrameError, ArithmeticError): ...

class UncertainResult(Sequence[object]):
    unavailable: dict[str, str]

@overload
def frame_local_stiffness(e: _Real, a: _Real, i: _Real, l: _Real) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame_local_stiffness(
    e: _Real | Measured, a: _Real | Measured, i: _Real | Measured, l: _Real | Measured
) -> Matrix | UncertainResult | Measured: ...
@overload
def frame_local_stiffness_f32(e: _Real, a: _Real, i: _Real, l: _Real) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame_local_stiffness_f32(
    e: _Real | Measured, a: _Real | Measured, i: _Real | Measured, l: _Real | Measured
) -> Matrix | UncertainResult | Measured: ...
def frame_global_stiffness(e: _Real, a: _Real, i: _Real, start: Point, end: Point) -> Matrix: ...
def frame_global_stiffness_f32(
    e: _Real, a: _Real, i: _Real, start: Point, end: Point
) -> Matrix: ...
def truss_global_stiffness(e: _Real, a: _Real, start: Point, end: Point) -> Matrix: ...
def truss_global_stiffness_f32(e: _Real, a: _Real, start: Point, end: Point) -> Matrix: ...
@overload
def frame_local_geometric_stiffness(n: _Real, l: _Real) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame_local_geometric_stiffness(
    n: _Real | Measured, l: _Real | Measured
) -> Matrix | UncertainResult | Measured: ...
@overload
def frame_local_geometric_stiffness_f32(n: _Real, l: _Real) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame_local_geometric_stiffness_f32(
    n: _Real | Measured, l: _Real | Measured
) -> Matrix | UncertainResult | Measured: ...
def frame_global_geometric_stiffness(n: _Real, start: Point, end: Point) -> Matrix: ...
def frame_global_geometric_stiffness_f32(n: _Real, start: Point, end: Point) -> Matrix: ...
@overload
def fef_uniform(w: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_uniform(
    w: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_uniform_f32(w: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_uniform_f32(
    w: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_partial_uniform(w: _Real, a: _Real, b: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_partial_uniform(
    w: _Real | Measured, a: _Real | Measured, b: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_partial_uniform_f32(w: _Real, a: _Real, b: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_partial_uniform_f32(
    w: _Real | Measured, a: _Real | Measured, b: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_point(p: _Real, a: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_point(
    p: _Real | Measured, a: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_point_f32(p: _Real, a: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_point_f32(
    p: _Real | Measured, a: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_couple(m: _Real, a: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_couple(
    m: _Real | Measured, a: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_couple_f32(m: _Real, a: _Real, l: _Real) -> Vector: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_couple_f32(
    m: _Real | Measured, a: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
def ldlt_solve(a: Sequence[_Real], b: Sequence[_Real]) -> Vector: ...
def ldlt_solve_f32(a: Sequence[_Real], b: Sequence[_Real]) -> Vector: ...
@overload
def inclined_rotation(cos: _Real, sin: _Real) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inclined_rotation(
    cos: _Real | Measured, sin: _Real | Measured
) -> Matrix | UncertainResult | Measured: ...
def inclined_restrain(
    k: Sequence[_Real], f: Sequence[_Real], node: int, cos: _Real, sin: _Real
) -> tuple[Vector, Vector]: ...
def inclined_restore(v: Sequence[_Real], node: int, cos: _Real, sin: _Real) -> Vector: ...
def half_bandwidth(a: Sequence[_Real], n: int) -> int: ...
def band_from_dense(a: Sequence[_Real], n: int, bw: int) -> Vector: ...
def band_ldlt_solve(band: Sequence[_Real], bw: int, b: Sequence[_Real]) -> Vector: ...
@overload
def inclined_rotation_f32(cos: _Real, sin: _Real) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inclined_rotation_f32(
    cos: _Real | Measured, sin: _Real | Measured
) -> Matrix | UncertainResult | Measured: ...
def inclined_restrain_f32(
    k: Sequence[_Real], f: Sequence[_Real], node: int, cos: _Real, sin: _Real
) -> tuple[Vector, Vector]: ...
def inclined_restore_f32(v: Sequence[_Real], node: int, cos: _Real, sin: _Real) -> Vector: ...
def half_bandwidth_f32(a: Sequence[_Real], n: int) -> int: ...
def band_from_dense_f32(a: Sequence[_Real], n: int, bw: int) -> Vector: ...
def band_ldlt_solve_f32(band: Sequence[_Real], bw: int, b: Sequence[_Real]) -> Vector: ...
def work_len(n: int) -> int: ...
def check_slices(n: int, work: int, disp: int, react: int) -> None: ...
def check_slices_f32(n: int, work: int, disp: int, react: int) -> None: ...
def local_load(qx: _Real, qy: _Real, start: Point, end: Point) -> Vector: ...
def local_load_f32(qx: _Real, qy: _Real, start: Point, end: Point) -> Vector: ...
def projected_load(qy: _Real, start: Point, end: Point) -> Vector: ...
def projected_load_f32(qy: _Real, start: Point, end: Point) -> Vector: ...
@overload
def released_local_stiffness(e: _Real, a: _Real, i: _Real, l: _Real, release: int) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def released_local_stiffness(
    e: _Real | Measured, a: _Real | Measured, i: _Real | Measured, l: _Real | Measured, release: int
) -> Matrix | UncertainResult | Measured: ...
def released_local_stiffness_f32(
    e: _Real, a: _Real, i: _Real, l: _Real, release: int
) -> Matrix: ...
def timoshenko_local_stiffness(
    e: _Real, g: _Real, a: _Real, a_shear: _Real, i: _Real, l: _Real
) -> Matrix: ...
def timoshenko_local_stiffness_f32(
    e: _Real, g: _Real, a: _Real, a_shear: _Real, i: _Real, l: _Real
) -> Matrix: ...
def timoshenko_global_stiffness(
    e: _Real, g: _Real, a: _Real, a_shear: _Real, i: _Real, start: Point, end: Point
) -> Matrix: ...
def timoshenko_global_stiffness_f32(
    e: _Real, g: _Real, a: _Real, a_shear: _Real, i: _Real, start: Point, end: Point
) -> Matrix: ...
def released_fixed_end(l: _Real, fef: Sequence[_Real], release: int) -> Vector: ...
def released_fixed_end_f32(l: _Real, fef: Sequence[_Real], release: int) -> Vector: ...
def spring_local_stiffness(
    e: _Real, a: _Real, i: _Real, l: _Real, k1: _Real, k2: _Real
) -> Matrix: ...
def spring_local_stiffness_f32(
    e: _Real, a: _Real, i: _Real, l: _Real, k1: _Real, k2: _Real
) -> Matrix: ...
def spring_fixed_end(
    e: _Real, i: _Real, l: _Real, k1: _Real, k2: _Real, fef: Sequence[_Real]
) -> Vector: ...
def spring_fixed_end_f32(
    e: _Real, i: _Real, l: _Real, k1: _Real, k2: _Real, fef: Sequence[_Real]
) -> Vector: ...
def frame3d_rotation(start: S, end: S, up: S) -> Matrix: ...
def frame3d_rotation_f32(start: S, end: S, up: S) -> Matrix: ...
@overload
def frame3d_local_stiffness(
    e: _Real, g: _Real, area: _Real, iy: _Real, iz: _Real, j: _Real, l: _Real
) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame3d_local_stiffness(
    e: _Real | Measured,
    g: _Real | Measured,
    area: _Real | Measured,
    iy: _Real | Measured,
    iz: _Real | Measured,
    j: _Real | Measured,
    l: _Real | Measured,
) -> Matrix | UncertainResult | Measured: ...
@overload
def frame3d_local_stiffness_f32(
    e: _Real, g: _Real, area: _Real, iy: _Real, iz: _Real, j: _Real, l: _Real
) -> Matrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame3d_local_stiffness_f32(
    e: _Real | Measured,
    g: _Real | Measured,
    area: _Real | Measured,
    iy: _Real | Measured,
    iz: _Real | Measured,
    j: _Real | Measured,
    l: _Real | Measured,
) -> Matrix | UncertainResult | Measured: ...
def frame3d_global_stiffness(
    e: _Real, g: _Real, area: _Real, iy: _Real, iz: _Real, j: _Real, start: S, end: S, up: S
) -> Matrix: ...
def frame3d_global_stiffness_f32(
    e: _Real, g: _Real, area: _Real, iy: _Real, iz: _Real, j: _Real, start: S, end: S, up: S
) -> Matrix: ...
@overload
def frame3d_amplify_p_delta_af(
    first_order: int | Fraction, p: int | Fraction, p_cr: int | Fraction
) -> Fraction: ...
@overload
def frame3d_amplify_p_delta_af(first_order: _Real, p: _Real, p_cr: _Real) -> float | Fraction: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame3d_amplify_p_delta_af(
    first_order: _Real | Measured, p: _Real | Measured, p_cr: _Real | Measured
) -> float | Fraction | UncertainResult | Measured: ...
@overload
def frame3d_amplify_p_delta_af_f32(first_order: _Real, p: _Real, p_cr: _Real) -> F: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def frame3d_amplify_p_delta_af_f32(
    first_order: _Real | Measured, p: _Real | Measured, p_cr: _Real | Measured
) -> float | UncertainResult | Measured: ...
def frame3d_combine(cases: Sequence[S], factors: S) -> Vector: ...
def frame3d_combine_f32(cases: Sequence[S], factors: S) -> Vector: ...
def frame_solve(frame: _FrameModel, work: B, disp: B, react: B) -> None: ...
def frame_solve_f32(frame: _FrameModel, work: B, disp: B, react: B) -> None: ...
def member_end_forces(frame: _FrameModel, disp: S, out: B) -> None: ...
def member_end_forces_f32(frame: _FrameModel, disp: S, out: B) -> None: ...
def frame_solve_with_axial(frame: _FrameModel, axial: S, work: B, disp: B, react: B) -> None: ...
def frame_solve_with_axial_f32(
    frame: _FrameModel, axial: S, work: B, disp: B, react: B
) -> None: ...
def frame_solve_p_delta(
    frame: _FrameModel, max_iter: int, tol: _Real, axial: B, work: B, disp: B, react: B
) -> int: ...
def frame_solve_p_delta_f32(
    frame: _FrameModel, max_iter: int, tol: _Real, axial: B, work: B, disp: B, react: B
) -> int: ...
def frame_solve_prescribed(
    frame: _FrameModel, prescribed: S, work: B, disp: B, react: B
) -> None: ...
def frame_solve_prescribed_f32(
    frame: _FrameModel, prescribed: S, work: B, disp: B, react: B
) -> None: ...
@overload
def fef_thermal(
    e: _Real, a: _Real, i: _Real, alpha: _Real, dt: _Real, dt_grad: _Real, depth: _Real
) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_thermal(
    e: _Real | Measured,
    a: _Real | Measured,
    i: _Real | Measured,
    alpha: _Real | Measured,
    dt: _Real | Measured,
    dt_grad: _Real | Measured,
    depth: _Real | Measured,
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_thermal_f32(
    e: _Real, a: _Real, i: _Real, alpha: _Real, dt: _Real, dt_grad: _Real, depth: _Real
) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_thermal_f32(
    e: _Real | Measured,
    a: _Real | Measured,
    i: _Real | Measured,
    alpha: _Real | Measured,
    dt: _Real | Measured,
    dt_grad: _Real | Measured,
    depth: _Real | Measured,
) -> Vector | UncertainResult | Measured: ...
def truss_solve(truss: _TrussModel, work: B, disp: B, react: B) -> None: ...
def truss_solve_f32(truss: _TrussModel, work: B, disp: B, react: B) -> None: ...
def bar_forces(truss: _TrussModel, disp: S, out: B) -> None: ...
def bar_forces_f32(truss: _TrussModel, disp: S, out: B) -> None: ...
def truss_solve_imposed(
    truss: _TrussModel, strain: S, prescribed: S, work: B, disp: B, react: B
) -> None: ...
def truss_solve_imposed_f32(
    truss: _TrussModel, strain: S, prescribed: S, work: B, disp: B, react: B
) -> None: ...
def bar_forces_imposed(truss: _TrussModel, strain: S, disp: S, out: B) -> None: ...
def bar_forces_imposed_f32(truss: _TrussModel, strain: S, disp: S, out: B) -> None: ...
@overload
def fef_linear(w1: _Real, w2: _Real, a: _Real, b: _Real, l: _Real) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_linear(
    w1: _Real | Measured,
    w2: _Real | Measured,
    a: _Real | Measured,
    b: _Real | Measured,
    l: _Real | Measured,
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_linear_f32(w1: _Real, w2: _Real, a: _Real, b: _Real, l: _Real) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_linear_f32(
    w1: _Real | Measured,
    w2: _Real | Measured,
    a: _Real | Measured,
    b: _Real | Measured,
    l: _Real | Measured,
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_axial_uniform(n: _Real, l: _Real) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_axial_uniform(
    n: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_axial_uniform_f32(n: _Real, l: _Real) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_axial_uniform_f32(
    n: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_axial_point(p: _Real, a: _Real, l: _Real) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_axial_point(
    p: _Real | Measured, a: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
@overload
def fef_axial_point_f32(p: _Real, a: _Real, l: _Real) -> V: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fef_axial_point_f32(
    p: _Real | Measured, a: _Real | Measured, l: _Real | Measured
) -> Vector | UncertainResult | Measured: ...
def section_forces(q: S, w: _Real, n: _Real, l: _Real, x: _Real) -> V: ...
def section_forces_f32(q: S, w: _Real, n: _Real, l: _Real, x: _Real) -> V: ...
def section_deflection(d: S, e: _Real, i: _Real, w: _Real, l: _Real, x: _Real) -> V: ...
def section_deflection_f32(d: S, e: _Real, i: _Real, w: _Real, l: _Real, x: _Real) -> V: ...
def section_forces_point(q: S, p: _Real, a: _Real, l: _Real, x: _Real) -> V: ...
def section_forces_point_f32(q: S, p: _Real, a: _Real, l: _Real, x: _Real) -> V: ...
def section_forces_linear(
    q: S, w1: _Real, w2: _Real, a: _Real, b: _Real, l: _Real, x: _Real
) -> V: ...
def section_forces_linear_f32(
    q: S, w1: _Real, w2: _Real, a: _Real, b: _Real, l: _Real, x: _Real
) -> V: ...
def section_forces_couple(q: S, m: _Real, a: _Real, l: _Real, x: _Real) -> V: ...
def section_forces_couple_f32(q: S, m: _Real, a: _Real, l: _Real, x: _Real) -> V: ...
def section_deflection_point(
    d: S, e: _Real, i: _Real, p: _Real, a: _Real, l: _Real, x: _Real
) -> V: ...
def section_deflection_point_f32(
    d: S, e: _Real, i: _Real, p: _Real, a: _Real, l: _Real, x: _Real
) -> V: ...
def section_deflection_couple(
    d: S, e: _Real, i: _Real, m: _Real, a: _Real, l: _Real, x: _Real
) -> V: ...
def section_deflection_couple_f32(
    d: S, e: _Real, i: _Real, m: _Real, a: _Real, l: _Real, x: _Real
) -> V: ...
def section_deflection_linear(d: S, e: _Real, i: _Real, load: S, l: _Real, x: _Real) -> V: ...
def section_deflection_linear_f32(d: S, e: _Real, i: _Real, load: S, l: _Real, x: _Real) -> V: ...
