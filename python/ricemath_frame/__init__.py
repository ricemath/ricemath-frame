"""Pure-Python ctypes bindings for the ricemath-frame C library."""

from ._errors import (
    FrameError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
    UnstableError,
)
from ._functions import Release, public
from ._native import LIB, LibraryNotFoundError

_FUNCTIONS = public()
check_slices = _FUNCTIONS["check_slices"]
check_slices_f32 = _FUNCTIONS["check_slices_f32"]
fef_couple = _FUNCTIONS["fef_couple"]
fef_couple_f32 = _FUNCTIONS["fef_couple_f32"]
fef_partial_uniform = _FUNCTIONS["fef_partial_uniform"]
fef_partial_uniform_f32 = _FUNCTIONS["fef_partial_uniform_f32"]
fef_point = _FUNCTIONS["fef_point"]
fef_point_f32 = _FUNCTIONS["fef_point_f32"]
fef_uniform = _FUNCTIONS["fef_uniform"]
fef_uniform_f32 = _FUNCTIONS["fef_uniform_f32"]
frame_global_geometric_stiffness = _FUNCTIONS["frame_global_geometric_stiffness"]
frame_global_geometric_stiffness_f32 = _FUNCTIONS["frame_global_geometric_stiffness_f32"]
frame_global_stiffness = _FUNCTIONS["frame_global_stiffness"]
frame_global_stiffness_f32 = _FUNCTIONS["frame_global_stiffness_f32"]
frame_local_geometric_stiffness = _FUNCTIONS["frame_local_geometric_stiffness"]
frame_local_geometric_stiffness_f32 = _FUNCTIONS["frame_local_geometric_stiffness_f32"]
frame_local_stiffness = _FUNCTIONS["frame_local_stiffness"]
frame_local_stiffness_f32 = _FUNCTIONS["frame_local_stiffness_f32"]
ldlt_solve = _FUNCTIONS["ldlt_solve"]
ldlt_solve_f32 = _FUNCTIONS["ldlt_solve_f32"]
local_load = _FUNCTIONS["local_load"]
local_load_f32 = _FUNCTIONS["local_load_f32"]
projected_load = _FUNCTIONS["projected_load"]
projected_load_f32 = _FUNCTIONS["projected_load_f32"]
released_fixed_end = _FUNCTIONS["released_fixed_end"]
released_fixed_end_f32 = _FUNCTIONS["released_fixed_end_f32"]
released_local_stiffness = _FUNCTIONS["released_local_stiffness"]
released_local_stiffness_f32 = _FUNCTIONS["released_local_stiffness_f32"]
spring_fixed_end = _FUNCTIONS["spring_fixed_end"]
spring_fixed_end_f32 = _FUNCTIONS["spring_fixed_end_f32"]
spring_local_stiffness = _FUNCTIONS["spring_local_stiffness"]
spring_local_stiffness_f32 = _FUNCTIONS["spring_local_stiffness_f32"]
timoshenko_global_stiffness = _FUNCTIONS["timoshenko_global_stiffness"]
timoshenko_global_stiffness_f32 = _FUNCTIONS["timoshenko_global_stiffness_f32"]
timoshenko_local_stiffness = _FUNCTIONS["timoshenko_local_stiffness"]
timoshenko_local_stiffness_f32 = _FUNCTIONS["timoshenko_local_stiffness_f32"]
truss_global_stiffness = _FUNCTIONS["truss_global_stiffness"]
truss_global_stiffness_f32 = _FUNCTIONS["truss_global_stiffness_f32"]
work_len = _FUNCTIONS["work_len"]
frame_solve = _FUNCTIONS["frame_solve"]
frame_solve_f32 = _FUNCTIONS["frame_solve_f32"]
member_end_forces = _FUNCTIONS["member_end_forces"]
member_end_forces_f32 = _FUNCTIONS["member_end_forces_f32"]
frame_solve_with_axial = _FUNCTIONS["frame_solve_with_axial"]
frame_solve_with_axial_f32 = _FUNCTIONS["frame_solve_with_axial_f32"]
frame_solve_p_delta = _FUNCTIONS["frame_solve_p_delta"]
frame_solve_p_delta_f32 = _FUNCTIONS["frame_solve_p_delta_f32"]
frame_solve_prescribed = _FUNCTIONS["frame_solve_prescribed"]
frame_solve_prescribed_f32 = _FUNCTIONS["frame_solve_prescribed_f32"]
fef_thermal = _FUNCTIONS["fef_thermal"]
fef_thermal_f32 = _FUNCTIONS["fef_thermal_f32"]
truss_solve = _FUNCTIONS["truss_solve"]
truss_solve_f32 = _FUNCTIONS["truss_solve_f32"]
bar_forces = _FUNCTIONS["bar_forces"]
bar_forces_f32 = _FUNCTIONS["bar_forces_f32"]
truss_solve_imposed = _FUNCTIONS["truss_solve_imposed"]
truss_solve_imposed_f32 = _FUNCTIONS["truss_solve_imposed_f32"]
bar_forces_imposed = _FUNCTIONS["bar_forces_imposed"]
bar_forces_imposed_f32 = _FUNCTIONS["bar_forces_imposed_f32"]
fef_linear = _FUNCTIONS["fef_linear"]
fef_linear_f32 = _FUNCTIONS["fef_linear_f32"]
fef_axial_uniform = _FUNCTIONS["fef_axial_uniform"]
fef_axial_uniform_f32 = _FUNCTIONS["fef_axial_uniform_f32"]
fef_axial_point = _FUNCTIONS["fef_axial_point"]
fef_axial_point_f32 = _FUNCTIONS["fef_axial_point_f32"]
section_forces = _FUNCTIONS["section_forces"]
section_forces_f32 = _FUNCTIONS["section_forces_f32"]
section_deflection = _FUNCTIONS["section_deflection"]
section_deflection_f32 = _FUNCTIONS["section_deflection_f32"]
section_forces_point = _FUNCTIONS["section_forces_point"]
section_forces_point_f32 = _FUNCTIONS["section_forces_point_f32"]
section_forces_linear = _FUNCTIONS["section_forces_linear"]
section_forces_linear_f32 = _FUNCTIONS["section_forces_linear_f32"]
section_forces_couple = _FUNCTIONS["section_forces_couple"]
section_forces_couple_f32 = _FUNCTIONS["section_forces_couple_f32"]
section_deflection_point = _FUNCTIONS["section_deflection_point"]
section_deflection_point_f32 = _FUNCTIONS["section_deflection_point_f32"]
section_deflection_couple = _FUNCTIONS["section_deflection_couple"]
section_deflection_couple_f32 = _FUNCTIONS["section_deflection_couple_f32"]
section_deflection_linear = _FUNCTIONS["section_deflection_linear"]
section_deflection_linear_f32 = _FUNCTIONS["section_deflection_linear_f32"]
__version__: str = LIB.rm_frame_version().decode()
__all__ = [
    "frame_solve",
    "frame_solve_f32",
    "member_end_forces",
    "member_end_forces_f32",
    "frame_solve_with_axial",
    "frame_solve_with_axial_f32",
    "frame_solve_p_delta",
    "frame_solve_p_delta_f32",
    "frame_solve_prescribed",
    "frame_solve_prescribed_f32",
    "fef_thermal",
    "fef_thermal_f32",
    "truss_solve",
    "truss_solve_f32",
    "bar_forces",
    "bar_forces_f32",
    "truss_solve_imposed",
    "truss_solve_imposed_f32",
    "bar_forces_imposed",
    "bar_forces_imposed_f32",
    "fef_linear",
    "fef_linear_f32",
    "fef_axial_uniform",
    "fef_axial_uniform_f32",
    "fef_axial_point",
    "fef_axial_point_f32",
    "section_forces",
    "section_forces_f32",
    "section_deflection",
    "section_deflection_f32",
    "section_forces_point",
    "section_forces_point_f32",
    "section_forces_linear",
    "section_forces_linear_f32",
    "section_forces_couple",
    "section_forces_couple_f32",
    "section_deflection_point",
    "section_deflection_point_f32",
    "section_deflection_couple",
    "section_deflection_couple_f32",
    "section_deflection_linear",
    "section_deflection_linear_f32",

    "FrameError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Release",
    "UnknownError",
    "UnstableError",
    "check_slices",
    "check_slices_f32",
    "fef_couple",
    "fef_couple_f32",
    "fef_partial_uniform",
    "fef_partial_uniform_f32",
    "fef_point",
    "fef_point_f32",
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
    "ldlt_solve",
    "ldlt_solve_f32",
    "local_load",
    "local_load_f32",
    "projected_load",
    "projected_load_f32",
    "released_fixed_end",
    "released_fixed_end_f32",
    "released_local_stiffness",
    "released_local_stiffness_f32",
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
    "work_len",
]
