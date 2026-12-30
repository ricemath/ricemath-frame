"""Generate the optional uncertain C header and its Rust exports, without dependencies."""

import argparse
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = pathlib.Path("capi/include/ricemath_frame_uncertain.h")
EXPORTS = pathlib.Path("capi/src/uncertain_exports.rs")
WASM_TABLE = pathlib.Path("wasm/src/uncertain_table.rs")
MEX_TABLE = pathlib.Path("matlab/src/ricemath_frame_mex_uncertain.h")
PERL_TABLE = pathlib.Path("perl/lib/Math/RiceMath/Frame/UncertainTable.pm")

# name, rust module, rust name, inputs, number of outputs, release flag
# Functions whose plain Perl form takes array references (points, vectors). The Perl dispatch treats
# a reference argument as a measured input, so these stay out of the Perl table until Perl has a
# form for them.
PERL_PLAIN_ARRAYS = frozenset(
    {
        "frame_global_stiffness",
        "truss_global_stiffness",
        "frame_global_geometric_stiffness",
        "frame3d_global_stiffness",
        "local_load",
        "projected_load",
        "timoshenko_global_stiffness",
        "released_fixed_end",
        "spring_fixed_end",
        "section_forces",
        "section_deflection",
        "section_forces_point",
        "section_forces_couple",
        "section_forces_linear",
        "section_deflection_point",
        "section_deflection_couple",
        "section_deflection_linear",
    }
)

FUNCTIONS = [
    ("frame_local_stiffness", "element", "frame_local_stiffness", "e a i l", 36, False),
    (
        "frame_local_geometric_stiffness",
        "element",
        "frame_local_geometric_stiffness",
        "n l",
        36,
        False,
    ),
    ("released_local_stiffness", "release", "released_local_stiffness", "e a i l", 36, True),
    (
        "timoshenko_local_stiffness",
        "release",
        "timoshenko_local_stiffness",
        "e g a a_shear i l",
        36,
        False,
    ),
    ("spring_local_stiffness", "release", "spring_local_stiffness", "e a i l k1 k2", 36, False),
    ("inclined_rotation", "inclined", "inclined_rotation", "cos sin", 9, False),
    ("fef_uniform", "fixed_end", "fef_uniform", "w l", 6, False),
    ("fef_partial_uniform", "fixed_end", "fef_partial_uniform", "w a b l", 6, False),
    ("fef_point", "fixed_end", "fef_point", "p a l", 6, False),
    ("fef_couple", "fixed_end", "fef_couple", "m a l", 6, False),
    ("fef_linear", "varying", "fef_linear", "w1 w2 a b l", 6, False),
    ("fef_axial_uniform", "varying", "fef_axial_uniform", "n l", 6, False),
    ("fef_axial_point", "varying", "fef_axial_point", "p a l", 6, False),
    ("fef_thermal", "thermal", "fef_thermal", "e a i alpha dt dt_grad depth", 6, False),
    ("frame3d_local_stiffness", "frame3d", "local_stiffness", "e g area iy iz j l", 144, False),
    ("frame3d_amplify_p_delta_af", "frame3d", "amplify_p_delta_af", "first_order p p_cr", 1, False),
    ("frame_global_stiffness", "element", "frame_global_stiffness", "e a i s0 s1 t0 t1", 36, False),
    ("truss_global_stiffness", "element", "truss_global_stiffness", "e a s0 s1 t0 t1", 16, False),
    (
        "frame_global_geometric_stiffness",
        "element",
        "frame_global_geometric_stiffness",
        "n s0 s1 t0 t1",
        36,
        False,
    ),
    (
        "frame3d_global_stiffness",
        "frame3d",
        "global_stiffness",
        "e g area iy iz j s0 s1 s2 t0 t1 t2 u0 u1 u2",
        144,
        False,
    ),
    ("local_load", "projection", "local_load", "qx qy s0 s1 t0 t1", 2, False),
    ("projected_load", "projection", "projected_load", "qy s0 s1 t0 t1", 2, False),
    (
        "timoshenko_global_stiffness",
        "release",
        "timoshenko_global_stiffness",
        "e g a a_shear i s0 s1 t0 t1",
        36,
        False,
    ),
    ("released_fixed_end", "release", "released_fixed_end", "l f0 f1 f2 f3 f4 f5", 6, True),
    ("spring_fixed_end", "release", "spring_fixed_end", "e i l k1 k2 f0 f1 f2 f3 f4 f5", 6, False),
    ("section_forces", "diagram", "section_forces", "q0 q1 q2 q3 q4 q5 w n l x", 3, False),
    (
        "section_deflection",
        "diagram",
        "section_deflection",
        "d0 d1 d2 d3 d4 d5 e i w l x",
        2,
        False,
    ),
    (
        "section_forces_point",
        "diagram",
        "section_forces_point",
        "q0 q1 q2 q3 q4 q5 p a l x",
        3,
        False,
    ),
    (
        "section_forces_couple",
        "diagram",
        "section_forces_couple",
        "q0 q1 q2 q3 q4 q5 m a l x",
        3,
        False,
    ),
    (
        "section_forces_linear",
        "diagram",
        "section_forces_linear",
        "q0 q1 q2 q3 q4 q5 w1 w2 a b l x",
        3,
        False,
    ),
    (
        "section_deflection_point",
        "diagram",
        "section_deflection_point",
        "d0 d1 d2 d3 d4 d5 e i p a l x",
        2,
        False,
    ),
    (
        "section_deflection_couple",
        "diagram",
        "section_deflection_couple",
        "d0 d1 d2 d3 d4 d5 e i m a l x",
        2,
        False,
    ),
    (
        "section_deflection_linear",
        "diagram",
        "section_deflection_linear",
        "d0 d1 d2 d3 d4 d5 e i w1 w2 a b l x",
        2,
        False,
    ),
]

PREAMBLE = """/* Generated by python3 -I tools/gen_capi_uncertain.py. Do not edit by hand. */
#ifndef RICEMATH_FRAME_UNCERTAIN_H
#define RICEMATH_FRAME_UNCERTAIN_H
#include "ricemath_frame.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Numbers with an uncertainty. This header is optional: a program that does not include it sees
 * none of these names. The plain functions do not change.
 *
 * Input: one rm_measured (value, std_dev) for each real input, in the order of the plain function.
 * Output: one rm_measured_out (value, std_dev, note) for each output. The value has the bits of
 * the plain result. A std_dev of 0 is an exact input.
 * The layout of the types is frozen: rm_measured is 2 doubles (16 bytes), rm_measured_out is
 * 2 doubles and an int32_t (24 bytes); the f32 forms are 2 floats (8 bytes) and 12 bytes.
 *
 * READ note after every call. A call with a warning, or with some outputs unavailable, returns
 * status 0, so `if (status)` does not see it. note is 0 (nothing to report) or
 * kind + 256 * (input position + 1): kind 1 near_limit (the result is valid, the nominal value
 * plus or minus 2 std_dev of that input leaves its range), kind 2 unavailable (value and std_dev
 * are NaN). rm_frame_note_text(note) gives a static text.
 *
 * Errors: the status codes of the plain header, and the new kinds 7 bad_std_dev (a std_dev that is
 * negative, infinite or NaN; the argument position names the input), 8 bad_correlation, 9
 * unavailable (the only output has no correct std_dev). An error writes nothing to the outputs.
 *
 * The _propagate form takes arrays for linked inputs and for other languages: value, std_dev,
 * corr (n x n row-major, NULL for independent inputs), and writes out_value, out_std_dev,
 * out_note and out_grad (outputs x inputs, row-major, may be NULL): the full partial derivative
 * of every input, also of an exact input. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_FRAME_BAD_STD_DEV 7 /* A std_dev is negative, infinite or NaN. */
#define RM_FRAME_BAD_CORRELATION 8 /* The correlation matrix is not valid. */
#define RM_FRAME_UNAVAILABLE 9 /* The only output has no correct std_dev. */
#define RM_FRAME_NOTE_NONE 0 /* Nothing to report. */
#define RM_FRAME_NOTE_NEAR_LIMIT 1 /* An input is near the end of its range. */
#define RM_FRAME_NOTE_UNAVAILABLE 2 /* The output is unavailable. */
const char *rm_frame_note_text(int32_t note);"""
EPILOGUE = """#ifdef __cplusplus
}
#endif
#endif
"""


def header() -> str:
    """Return the text of the header."""
    lines = [PREAMBLE]
    for name, _mod, _rust, inputs, outs, rel in FUNCTIONS:
        names = inputs.split()
        lines.append(f"/* {name} */")
        for suffix, real, meas, out_t in (
            ("", "double", "rm_measured", "rm_measured_out"),
            ("_f32", "float", "rm_measured_f32", "rm_measured_out_f32"),
        ):
            out = f"{out_t} out[{outs}]" if outs > 1 else f"{out_t} *out"
            args = ", ".join(f"{meas} {n}" for n in names)
            args += ", int32_t release" if rel else ""
            lines.append(
                f"int32_t rm_frame_{name}{suffix}_u({args}, {out}, rm_frame_error_detail *detail);"
            )
            rel_arg = "int32_t release, " if rel else ""
            lines.append(
                f"int32_t rm_frame_{name}{suffix}_propagate(const {real} *value, "
                f"const {real} *std_dev, const {real} *corr, {rel_arg}{real} *out_value, "
                f"{real} *out_std_dev, int32_t *out_note, {real} *out_grad, "
                "rm_frame_error_detail *detail);"
            )
    return "\n".join(lines) + "\n" + EPILOGUE


def exports() -> str:
    """Return the Rust invocations."""
    lines = ["// Generated by python3 -I tools/gen_capi_uncertain.py. Do not edit by hand."]
    for name, mod, rust, inputs, _outs, rel in FUNCTIONS:
        xs = ", ".join(inputs.split())
        r = "[release]" if rel else "[]"
        for suffix, ty in (("", "f64"), ("_f32", "f32")):
            lines.append(
                f"uncertain_export!({ty}, rm_frame_{name}{suffix}_u, "
                f"rm_frame_{name}{suffix}_propagate, "
                f"ricemath_frame::{mod}::{rust}_propagate, [{xs}], {r});"
            )
    return "\n".join(lines) + "\n"


def wasm_table() -> str:
    """Return the Rust table of the WebAssembly module: the f64 propagate calls by name."""
    lines = [
        "// Generated by python3 -I tools/gen_capi_uncertain.py. Do not edit by hand.",
        "use crate::UPointers;",
        "use ricemath_frame_capi::RmFrameErrorDetail;",
        "",
        "/// Name, inputs, outputs and release flag of each function with an uncertain form.",
        f"pub(crate) const UNCERTAIN: [(&str, usize, usize, bool); {len(FUNCTIONS)}] = [",
    ]
    for name, _mod, _rust, inputs, outs, rel in FUNCTIONS:
        n = len(inputs.split())
        flag = "true" if rel else "false"
        lines.append(f'    ("{name}", {n}, {outs}, {flag}),')
    plain = [f for f in FUNCTIONS if not f[5]]
    rel = [f for f in FUNCTIONS if f[5]]
    lines += [
        "];",
        "",
        'type PlainFn = unsafe extern "C" fn(',
        "    *const f64,",
        "    *const f64,",
        "    *const f64,",
        "    *mut f64,",
        "    *mut f64,",
        "    *mut i32,",
        "    *mut f64,",
        "    *mut RmFrameErrorDetail,",
        ") -> i32;",
        'type ReleaseFn = unsafe extern "C" fn(',
        "    *const f64,",
        "    *const f64,",
        "    *const f64,",
        "    i32,",
        "    *mut f64,",
        "    *mut f64,",
        "    *mut i32,",
        "    *mut f64,",
        "    *mut RmFrameErrorDetail,",
        ") -> i32;",
        "",
        f"const PLAIN: [(&str, PlainFn); {len(plain)}] = [",
    ]
    for name, *_ in plain:
        lines += [
            "    (",
            f'        "{name}",',
            f"        ricemath_frame_capi::uncertain::rm_frame_{name}_propagate,",
            "    ),",
        ]
    lines += ["];", "", f"const RELEASE: [(&str, ReleaseFn); {len(rel)}] = ["]
    for name, *_ in rel:
        lines += [
            "    (",
            f'        "{name}",',
            f"        ricemath_frame_capi::uncertain::rm_frame_{name}_propagate,",
            "    ),",
        ]
    lines += [
        "];",
        "",
        "/// Calls the propagate function of a name; None for an unknown name.",
        "///",
        "/// # Safety",
        "/// The pointers are valid for the sizes of the table row.",
        "pub(crate) unsafe fn propagate(name: &str, p: &UPointers) -> Option<i32> {",
        "    if let Some((_, f)) = PLAIN.iter().find(|row| row.0 == name) {",
        "        // SAFETY: the caller gives pointers valid for the sizes",
        "        // of the table row.",
        "        return Some(unsafe {",
        "            f(",
        "                p.value,",
        "                p.std_dev,",
        "                p.corr,",
        "                p.out_value,",
        "                p.out_std_dev,",
        "                p.out_note,",
        "                p.out_grad,",
        "                p.detail,",
        "            )",
        "        });",
        "    }",
        "    let (_, f) = RELEASE.iter().find(|row| row.0 == name)?;",
        "    // SAFETY: the caller gives pointers valid for the sizes of the table row.",
        "    Some(unsafe {",
        "        f(",
        "            p.value,",
        "            p.std_dev,",
        "            p.corr,",
        "            p.release,",
        "            p.out_value,",
        "            p.out_std_dev,",
        "            p.out_note,",
        "            p.out_grad,",
        "            p.detail,",
        "        )",
        "    })",
        "}",
    ]
    return "\n".join(lines) + "\n"


def perl_table() -> str:
    """Return the Perl module that lists the functions with an uncertain form."""
    lines = [
        "package Math::RiceMath::Frame::UncertainTable;",
        "",
        "# Generated by python3 -I tools/gen_capi_uncertain.py. Do not edit by hand.",
        "use 5.020;",
        "use strict;",
        "use warnings;",
        "our $VERSION = 'v0.2.0';",
        "",
        "# Function name => [ input names, number of outputs, takes a release code ].",
        "our %TABLE = (",
    ]
    # The columns have the widths that perltidy gives them.
    rows = [
        (name, f"[qw({inputs})],", f"{outs},", 1 if rel else 0)
        for name, _mod, _rust, inputs, outs, rel in FUNCTIONS
        if name not in PERL_PLAIN_ARRAYS
    ]
    wide = [max(len(row[k]) for row in rows) for k in range(3)]
    lines += [
        f"    {name:<{wide[0]}} => [ {names:<{wide[1]}} {outs:<{wide[2]}} {rel} ],"
        for name, names, outs, rel in rows
    ]
    lines += [
        ");",
        "",
        "1;",
        "",
        "__END__",
        "",
        "=encoding UTF-8",
        "",
        "=head1 NAME",
        "",
        (
            "Math::RiceMath::Frame::UncertainTable - Functions that accept numbers with"
            " an uncertainty"
        ),
        "",
        "=cut",
    ]
    return "\n".join(lines) + "\n"


def mex_table() -> str:
    """Return the C header of the MEX gateway: the f64 propagate calls by name."""
    lines = [
        "/* Generated by python3 -I tools/gen_capi_uncertain.py. Do not edit by hand. */",
        "#ifndef RICEMATH_FRAME_MEX_UNCERTAIN_H",
        "#define RICEMATH_FRAME_MEX_UNCERTAIN_H",
        '#include "ricemath_frame_uncertain.h"',
        f"#define RM_MEX_U_COUNT {len(FUNCTIONS)}U",
        f"#define RM_MEX_U_MAX_IN {max(len(f[3].split()) for f in FUNCTIONS)}U",
        f"#define RM_MEX_U_MAX_OUT {max(f[4] for f in FUNCTIONS)}U",
        "typedef int32_t (*rm_mex_u_fn)(const double *, const double *, int32_t,",
        "  double *, double *,",
        "                               int32_t *, double *, rm_frame_error_detail *);",
        "typedef struct {",
        "  const char *name;",
        "  const char *inputs;",
        "  rm_mex_u_fn f;",
        "  size_t n_in;",
        "  size_t n_out;",
        "  size_t release;",
        "} rm_mex_u_entry;",
    ]
    for name, _mod, _rust, _inputs, _outs, rel in FUNCTIONS:
        r = "release, " if rel else ""
        lines += [
            f"static int32_t u_{name}(const double *v, const double *s, int32_t release,",
            "  double *ov,",
            "  double *os, int32_t *on, double *og, rm_frame_error_detail *d)",
            "{",
            "  (void)release;",
            f"  return rm_frame_{name}_propagate(v, s, NULL, {r}ov, os, on, og, d);",
            "}",
        ]
    lines.append("static const rm_mex_u_entry RM_MEX_U_TABLE[RM_MEX_U_COUNT] = {")
    for name, _mod, _rust, inputs, outs, rel in FUNCTIONS:
        n = len(inputs.split())
        lines.append(f'  {{"{name}", "{inputs}", u_{name}, {n}U, {outs}U, {1 if rel else 0}U}},')
    lines += ["};", "#endif"]
    return "\n".join(lines) + "\n"


def main() -> int:
    """Write the files, or check them with --check."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    bad = False
    for path, text in (
        (HEADER, header()),
        (EXPORTS, exports()),
        (WASM_TABLE, wasm_table()),
        (PERL_TABLE, perl_table()),
        (MEX_TABLE, mex_table()),
    ):
        full = ROOT / path
        if check:
            if not full.exists() or full.read_text() != text:
                print(f"{path} is not up to date: run python3 -I tools/gen_capi_uncertain.py")
                bad = True
        else:
            full.write_text(text)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
