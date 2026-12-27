//! WebAssembly module with a plain C ABI over `ricemath-frame`, with no formulas of its own.
//! The host writes an argument list of f64, calls one numbered export and reads an f64 result list.
//! Numbers 0 to 24 follow the export order of the C library; later numbers are core functions
//! that have no C export yet. Parts 1 and 2 give the calls of 41 functions; the others answer status 100.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_frame::{
    Bar, Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss,
    diagram::{self, LinearLoad},
    element, fixed_end, frame, linalg, model, projection, release,
    thermal::fef_thermal,
    truss, varying,
};
use ricemath_frame_capi::{
    RmFrameErrorDetail, checked_band_from_dense, checked_band_ldlt_solve, checked_half_bandwidth,
    checked_inclined_restore, checked_inclined_restrain, fault_of,
};

/// Status of a call with a wrong count, an unknown number or a number not yet served.
pub const RM_FRAME_WASM_BAD_CALL: i32 = 100;
/// Most values in an argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 54] = [
    c"frame_local_stiffness",
    c"frame_global_stiffness",
    c"truss_global_stiffness",
    c"released_local_stiffness",
    c"released_fixed_end",
    c"local_load",
    c"projected_load",
    c"fef_uniform",
    c"fef_partial_uniform",
    c"fef_point",
    c"fef_couple",
    c"fef_linear",
    c"fef_axial_uniform",
    c"fef_axial_point",
    c"fef_thermal",
    c"section_forces",
    c"section_deflection",
    c"ldlt_solve",
    c"work_len",
    c"truss_check",
    c"frame_check",
    c"truss_solve",
    c"bar_forces",
    c"frame_solve",
    c"member_end_forces",
    c"section_forces_point",
    c"section_forces_linear",
    c"section_forces_couple",
    c"section_deflection_point",
    c"section_deflection_couple",
    c"section_deflection_linear",
    c"frame_local_geometric_stiffness",
    c"frame_global_geometric_stiffness",
    c"frame_solve_with_axial",
    c"frame_solve_p_delta",
    c"frame_solve_prescribed",
    c"check_slices",
    c"timoshenko_local_stiffness",
    c"timoshenko_global_stiffness",
    c"spring_local_stiffness",
    c"spring_fixed_end",
    c"truss_solve_imposed",
    c"bar_forces_imposed",
    c"frame3d_rotation",
    c"frame3d_local_stiffness",
    c"frame3d_global_stiffness",
    c"frame3d_amplify_p_delta_af",
    c"frame3d_combine",
    c"inclined_rotation",
    c"inclined_restrain",
    c"inclined_restore",
    c"half_bandwidth",
    c"band_from_dense",
    c"band_ldlt_solve",
];

/// Number of functions that the C library exports (per precision).
pub const C_EXPORT_COUNT: usize = 54;

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call itself is wrong: count, number or size.
    BadCall(&'static str),
    /// A core error with its C code and detail.
    Core(ricemath_frame_capi::Fault),
}

fn bad(reason: &'static str) -> Fault {
    Fault::BadCall(reason)
}

fn fixed<T: Float, const N: usize>(args: &[f64]) -> Result<[T; N], Fault> {
    let list = <[f64; N]>::try_from(args).map_err(|_| bad("wrong argument count"))?;
    Ok(list.map(T::from_f64))
}

fn core<V>(result: Result<V, Error>, names: &[&str]) -> Result<V, Fault> {
    result.map_err(|e| Fault::Core(fault_of(&e, names)))
}

fn matrix<T: Float, const N: usize>(
    out: &mut Vec<f64>,
    result: Result<[[T; N]; N], Error>,
    names: &[&str],
) -> Result<(), Fault> {
    out.extend(core(result, names)?.iter().flatten().map(|v| v.to_f64()));
    Ok(())
}

fn vector<T: Float, const N: usize>(
    out: &mut Vec<f64>,
    result: Result<[T; N], Error>,
    names: &[&str],
) -> Result<(), Fault> {
    out.extend(core(result, names)?.iter().map(|v| v.to_f64()));
    Ok(())
}

fn release_of<T: Float>(code: T, names: &[&str]) -> Result<Release, Fault> {
    let code = code.to_f64().to_bits();
    let found = [0.0_f64, 1.0, 2.0, 3.0]
        .iter()
        .position(|v| v.to_bits() == code);
    match found {
        Some(0) => Ok(Release::Neither),
        Some(1) => Ok(Release::Start),
        Some(2) => Ok(Release::End),
        Some(3) => Ok(Release::Both),
        _ => core(
            Err(Error::InvalidInput {
                name: "release",
                reason: "the code is not 0, 1, 2 or 3",
            }),
            names,
        ),
    }
}

/// A count in an f64 slot: a whole number from 0 to 2^53.
fn count(v: f64) -> Option<usize> {
    let bits = v.to_bits();
    if bits == 0 {
        return Some(0);
    }
    let exponent = u32::try_from((bits >> 52) & 0x7ff).ok()?;
    if bits >> 63 != 0 || !(1023..=1075).contains(&exponent) {
        return None;
    }
    let shift = 1075 - exponent;
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    if mantissa & ((1_u64 << shift) - 1) != 0 {
        return None;
    }
    usize::try_from(mantissa >> shift).ok()
}

fn counted(v: f64) -> Result<usize, Fault> {
    count(v).ok_or_else(|| bad("a length is not a whole number"))
}

fn values<T: Float>(list: &[f64]) -> Vec<T> {
    list.iter().map(|v| T::from_f64(*v)).collect()
}

fn ldlt<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let (head, rest) = args
        .split_first()
        .ok_or_else(|| bad("wrong argument count"))?;
    let (a, b) = rest
        .split_at_checked(counted(*head)?)
        .ok_or_else(|| bad("wrong argument count"))?;
    let (mut a, mut b) = (values::<T>(a), values::<T>(b));
    core(
        linalg::ldlt_solve(&mut a, &mut b),
        &["a", "a_len", "b", "n"],
    )?;
    out.extend(b.iter().map(|v| v.to_f64()));
    Ok(())
}

fn work_len(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let [n] = fixed::<f64, 1>(args)?;
    let n = counted(n)?;
    let names = &["n", "out"];
    let fits = n.checked_add(1).and_then(|next| n.checked_mul(next));
    let invalid = Error::InvalidInput {
        name: "n",
        reason: "n * (n + 1) must fit in usize",
    };
    let len = fits.map(|_| model::work_len(n)).ok_or(invalid);
    let len = core(len, names)?;
    let len = u32::try_from(len).map_err(|_| {
        Fault::Core(fault_of(
            &Error::InvalidInput {
                name: "n",
                reason: "the length must fit in 32 bits",
            },
            names,
        ))
    })?;
    out.push(f64::from(len));
    Ok(())
}

/// Numbers 43 to 47: the 3-D functions that need no model. `combine` takes
/// `[count, len, factors (count), cases (count * len, row-major)]`.
fn frame3d_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_frame::frame3d;
    match function {
        43 => {
            let [a, b, c, d, e, f, g, h, i] = fixed::<T, 9>(args)?;
            let names = &["start", "end", "up", "out"];
            matrix(
                out,
                frame3d::rotation([a, b, c], [d, e, f], [g, h, i]),
                names,
            )
        }
        44 => {
            let [e, g, area, iy, iz, j, l] = fixed::<T, 7>(args)?;
            let names = &["e", "g", "area", "iy", "iz", "j", "l", "out"];
            matrix(
                out,
                frame3d::local_stiffness(e, g, area, iy, iz, j, l),
                names,
            )
        }
        45 => {
            let [e, g, area, iy, iz, j, sx, sy, sz, ex, ey, ez, ux, uy, uz] = fixed::<T, 15>(args)?;
            let names = &[
                "e", "g", "area", "iy", "iz", "j", "start", "end", "up", "out",
            ];
            let result = frame3d::global_stiffness(
                frame3d::Section3 {
                    e,
                    g,
                    area,
                    iy,
                    iz,
                    j,
                },
                [sx, sy, sz],
                [ex, ey, ez],
                [ux, uy, uz],
            );
            matrix(out, result, names)
        }
        46 => {
            let [first, p, p_cr] = fixed::<T, 3>(args)?;
            let names = &["first_order", "p", "p_cr", "out"];
            out.push(core(frame3d::amplify_p_delta_af(first, p, p_cr), names)?.to_f64());
            Ok(())
        }
        _ => {
            let (head, rest) = args.split_at_checked(2).ok_or(COUNT)?;
            let (count, len) = match *head {
                [c, l] => (counted(c)?, counted(l)?),
                _ => return Err(COUNT),
            };
            let total = count.checked_mul(len).ok_or(COUNT)?;
            let (factors, cases) = rest.split_at_checked(count).ok_or(COUNT)?;
            if cases.len() != total {
                return Err(COUNT);
            }
            let (factors, cases) = (values::<T>(factors), values::<T>(cases));
            let rows: Vec<&[T]> = if len == 0 {
                vec![&[][..]; count]
            } else {
                cases.chunks_exact(len).collect()
            };
            let mut result = vec![T::from_f64(0.0); len];
            let names = &["cases", "factors", "out"];
            core(frame3d::combine(&rows, &factors, &mut result), names)?;
            out.extend(result.iter().map(|v| v.to_f64()));
            Ok(())
        }
    }
}

/// Numbers 48 to 50: inclined supports. The lists are `rotation [cos, sin]`,
/// `restrain [n, node, cos, sin, k (n * n), f (n)]` giving `k` then `f`, and
/// `restore [node, cos, sin, v]`.
#[rustfmt::skip]
fn inclined_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        48 => {
            let [cos, sin] = fixed::<T, 2>(args)?;
            matrix(out, ricemath_frame::inclined::inclined_rotation(cos, sin), &["cos", "sin", "out"])
        }
        49 => {
            let (&[n, node, cos, sin], rest) = args.split_first_chunk().ok_or(COUNT)?;
            let n = counted(n)?;
            let (k, f) = n.checked_mul(n).and_then(|len| rest.split_at_checked(len)).filter(|(_, f)| f.len() == n).ok_or(COUNT)?;
            let (mut k, mut f) = (values::<T>(k), values::<T>(f));
            let done = checked_inclined_restrain(&mut k, &mut f, counted(node)?, T::from_f64(cos), T::from_f64(sin));
            core(done, &["k", "k_len", "f", "n", "node", "cos", "sin"])?;
            emit(out, k.into_iter().chain(f));
            Ok(())
        }
        _ => {
            let (&[node, cos, sin], v) = args.split_first_chunk().ok_or(COUNT)?;
            let mut v = values::<T>(v);
            let done = checked_inclined_restore(&mut v, counted(node)?, T::from_f64(cos), T::from_f64(sin));
            core(done, &["v", "n", "node", "cos", "sin"])?;
            emit(out, v);
            Ok(())
        }
    }
}

/// Numbers 51 to 53: banded storage. The lists are `half_bandwidth [n, a]`,
/// `band_from_dense [n, bw, a (n * n)]` and
/// `band_ldlt_solve [bw, n, band (n * (bw + 1)), b (n)]` giving `x`.
#[rustfmt::skip]
fn band_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        51 => {
            let (n, a) = args.split_first().ok_or(COUNT)?;
            let bw = core(checked_half_bandwidth(&values::<T>(a), counted(*n)?), &["a", "a_len", "n", "out"])?;
            out.push(f64::from(u32::try_from(bw).map_err(|_| COUNT)?));
            Ok(())
        }
        52 => {
            let (&[n, bw], a) = args.split_first_chunk().ok_or(COUNT)?;
            let (n, bw) = (counted(n)?, counted(bw)?);
            // The result is allocated here, so its size is limited first.
            let len = bw.checked_add(1).and_then(|w| n.checked_mul(w)).filter(|len| *len <= MAX_VALUES).ok_or_else(|| bad("the list is too long"))?;
            let mut band = vec![T::from_f64(0.0); len];
            core(checked_band_from_dense(&values::<T>(a), n, bw, &mut band), &["a", "a_len", "n", "bw", "band", "band_len"])?;
            emit(out, band);
            Ok(())
        }
        _ => {
            let (&[bw, n], rest) = args.split_first_chunk().ok_or(COUNT)?;
            let (band, b) = rest.len().checked_sub(counted(n)?).and_then(|at| rest.split_at_checked(at)).ok_or(COUNT)?;
            let (mut band, mut b) = (values::<T>(band), values::<T>(b));
            core(checked_band_ldlt_solve(&mut band, counted(bw)?, &mut b), &["band", "band_len", "bw", "b", "n"])?;
            emit(out, b);
            Ok(())
        }
    }
}

fn check_slices<T: Float>(args: &[f64]) -> Result<(), Fault> {
    let (head, rest) = args
        .split_at_checked(3)
        .ok_or_else(|| bad("wrong argument count"))?;
    let (n, work_len, disp_len) = match *head {
        [n, w, d] => (counted(n)?, counted(w)?, counted(d)?),
        _ => return Err(bad("wrong argument count")),
    };
    let (work, rest) = rest
        .split_at_checked(work_len)
        .ok_or_else(|| bad("wrong argument count"))?;
    let (disp, react) = rest
        .split_at_checked(disp_len)
        .ok_or_else(|| bad("wrong argument count"))?;
    let (work, disp, react) = (values::<T>(work), values::<T>(disp), values::<T>(react));
    core(
        model::check_slices(n, &work, &disp, &react),
        &["n", "work", "disp", "react"],
    )
}

fn element_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => {
            let [e, a, i, l] = fixed::<T, 4>(args)?;
            matrix(
                out,
                element::frame_local_stiffness(e, a, i, l),
                &["e", "a", "i", "l", "out"],
            )
        }
        1 => {
            let [e, a, i, sx, sy, ex, ey] = fixed::<T, 7>(args)?;
            let names = &["e", "a", "i", "start", "end", "out"];
            matrix(
                out,
                element::frame_global_stiffness(e, a, i, [sx, sy], [ex, ey]),
                names,
            )
        }
        2 => {
            let [e, a, sx, sy, ex, ey] = fixed::<T, 6>(args)?;
            let names = &["e", "a", "start", "end", "out"];
            matrix(
                out,
                element::truss_global_stiffness(e, a, [sx, sy], [ex, ey]),
                names,
            )
        }
        31 => {
            let [n, l] = fixed::<T, 2>(args)?;
            matrix(
                out,
                element::frame_local_geometric_stiffness(n, l),
                &["n", "l", "out"],
            )
        }
        _ => {
            let [n, sx, sy, ex, ey] = fixed::<T, 5>(args)?;
            let names = &["n", "start", "end", "out"];
            matrix(
                out,
                element::frame_global_geometric_stiffness(n, [sx, sy], [ex, ey]),
                names,
            )
        }
    }
}

fn fixed_end_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        7 => {
            let [w, l] = fixed::<T, 2>(args)?;
            vector(out, fixed_end::fef_uniform(w, l), &["w", "l", "out"])
        }
        8 => {
            let [w, a, b, l] = fixed::<T, 4>(args)?;
            vector(
                out,
                fixed_end::fef_partial_uniform(w, a, b, l),
                &["w", "a", "b", "l", "out"],
            )
        }
        9 => {
            let [p, a, l] = fixed::<T, 3>(args)?;
            vector(out, fixed_end::fef_point(p, a, l), &["p", "a", "l", "out"])
        }
        _ => {
            let [m, a, l] = fixed::<T, 3>(args)?;
            vector(out, fixed_end::fef_couple(m, a, l), &["m", "a", "l", "out"])
        }
    }
}

fn projection_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 5 {
        let [qx, qy, sx, sy, ex, ey] = fixed::<T, 6>(args)?;
        let names = &["qx", "qy", "start", "end", "out"];
        vector(
            out,
            projection::local_load(qx, qy, [sx, sy], [ex, ey]),
            names,
        )
    } else {
        let [qy, sx, sy, ex, ey] = fixed::<T, 5>(args)?;
        let names = &["qy", "start", "end", "out"];
        vector(
            out,
            projection::projected_load(qy, [sx, sy], [ex, ey]),
            names,
        )
    }
}

fn release_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        3 => {
            let [e, a, i, l, r] = fixed::<T, 5>(args)?;
            let names = &["e", "a", "i", "l", "release", "out"];
            let r = release_of(r, names)?;
            matrix(out, release::released_local_stiffness(e, a, i, l, r), names)
        }
        4 => {
            let [l, f0, f1, f2, f3, f4, f5, r] = fixed::<T, 8>(args)?;
            let names = &["l", "fef", "release", "out"];
            let r = release_of(r, names)?;
            vector(
                out,
                release::released_fixed_end(l, [f0, f1, f2, f3, f4, f5], r),
                names,
            )
        }
        37 => {
            let [e, g, a, shear, i, l] = fixed::<T, 6>(args)?;
            let names = &["e", "g", "a", "a_shear", "i", "l", "out"];
            matrix(
                out,
                release::timoshenko_local_stiffness(e, g, a, shear, i, l),
                names,
            )
        }
        38 => {
            let [e, g, a, shear, i, sx, sy, ex, ey] = fixed::<T, 9>(args)?;
            let names = &["e", "g", "a", "a_shear", "i", "start", "end", "out"];
            let result =
                release::timoshenko_global_stiffness(e, g, a, shear, i, [sx, sy], [ex, ey]);
            matrix(out, result, names)
        }
        39 => {
            let [e, a, i, l, k1, k2] = fixed::<T, 6>(args)?;
            let names = &["e", "a", "i", "l", "k1", "k2", "out"];
            matrix(
                out,
                release::spring_local_stiffness(e, a, i, l, k1, k2),
                names,
            )
        }
        _ => {
            let [e, i, l, k1, k2, f0, f1, f2, f3, f4, f5] = fixed::<T, 11>(args)?;
            let names = &["e", "i", "l", "k1", "k2", "fef", "out"];
            let result = release::spring_fixed_end(e, i, l, k1, k2, [f0, f1, f2, f3, f4, f5]);
            vector(out, result, names)
        }
    }
}

type Res<V> = Result<V, Fault>;

fn flag(v: f64) -> Res<bool> {
    let one = count(v).filter(|n| *n < 2);
    one.map(|n| n == 1)
        .ok_or_else(|| bad("a fix flag is not 0 or 1"))
}

fn names(list: &str) -> Vec<&str> {
    list.split(' ').collect()
}

fn cn<V>(result: Result<V, Error>, list: &str) -> Res<V> {
    core(result, &names(list))
}

type Io<'a> = (&'a [f64], &'a mut Vec<f64>, &'a str);

fn plain<T: Float, const N: usize, const K: usize>(
    (args, out, list): Io<'_>,
    f: impl FnOnce([T; N]) -> Result<[T; K], Error>,
) -> Res<()> {
    vector(out, f(fixed::<T, N>(args)?), &names(list))
}

fn sec<T: Float, const M: usize, const K: usize>(
    (args, out, list): Io<'_>,
    f: impl FnOnce([T; 6], [T; M]) -> Result<[T; K], Error>,
) -> Res<()> {
    let (head, tail) = args
        .split_first_chunk::<6>()
        .ok_or_else(|| bad("wrong argument count"))?;
    let (lead, rest) = ((*head).map(T::from_f64), fixed::<T, M>(tail)?);
    vector(out, f(lead, rest), &names(list))
}

/// Calls a core function of plain scalars; the argument names are the parameter names.
macro_rules! plain {
    ($args:expr, $out:expr, $f:path, $($a:ident),+) => {
        plain::<T, { [$(stringify!($a)),+].len() }, 6>(($args, $out, concat!(stringify!($($a)+), " out")), |[$($a),+]| $f($($a),+))
    };
}

fn load_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    match function {
        11 => plain!(args, out, varying::fef_linear, w1, w2, a, b, l),
        12 => plain!(args, out, varying::fef_axial_uniform, n, l),
        13 => plain!(args, out, varying::fef_axial_point, p, a, l),
        _ => plain!(args, out, fef_thermal, e, a, i, alpha, dt, dt_grad, depth),
    }
}

fn diagram_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    match function {
        15 => sec::<T, 4, 3>((args, out, "q w n l x out"), |q, [w, n, l, x]| {
            diagram::section_forces(q, w, n, l, x)
        }),
        16 => sec::<T, 5, 2>((args, out, "d e i w l x out"), |d, [e, i, w, l, x]| {
            diagram::section_deflection(d, e, i, w, l, x)
        }),
        25 => sec::<T, 4, 3>((args, out, "q p a l x out"), |q, [p, a, l, x]| {
            diagram::section_forces_point(q, p, a, l, x)
        }),
        26 => sec::<T, 6, 3>(
            (args, out, "q w1 w2 a b l x out"),
            |q, [w1, w2, a, b, l, x]| diagram::section_forces_linear(q, w1, w2, a, b, l, x),
        ),
        27 => sec::<T, 4, 3>((args, out, "q m a l x out"), |q, [m, a, l, x]| {
            diagram::section_forces_couple(q, m, a, l, x)
        }),
        28 => sec::<T, 6, 2>((args, out, "d e i p a l x out"), |d, [e, i, p, a, l, x]| {
            diagram::section_deflection_point(d, e, i, p, a, l, x)
        }),
        29 => sec::<T, 6, 2>((args, out, "d e i m a l x out"), |d, [e, i, m, a, l, x]| {
            diagram::section_deflection_couple(d, e, i, m, a, l, x)
        }),
        _ => sec::<T, 8, 2>(
            (args, out, "d e i load l x out"),
            |d, [e, i, w1, w2, a, b, l, x]| {
                let load = LinearLoad { w1, w2, a, b };
                diagram::section_deflection_linear(d, e, i, load, l, x)
            },
        ),
    }
}

const COUNT: Fault = Fault::BadCall("wrong argument count");

struct Cursor<'a>(&'a [f64]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Res<&'a [f64]> {
        let (head, tail) = self.0.split_at_checked(n).ok_or(COUNT)?;
        self.0 = tail;
        Ok(head)
    }
    fn count(&mut self) -> Res<usize> {
        counted(self.take(1)?.first().copied().unwrap_or(0.0))
    }
    fn rows<const K: usize, V>(&mut self, n: usize, f: impl Fn([f64; K]) -> Res<V>) -> Res<Vec<V>> {
        let rows = self.take(n.checked_mul(K).ok_or(COUNT)?)?;
        rows.chunks_exact(K)
            .filter_map(|r| <[f64; K]>::try_from(r).ok())
            .map(f)
            .collect()
    }
}

/// Nodes, middle rows (bars or members), supports and loads, with `n` their four counts.
type Shared<T, M> = (Vec<[T; 2]>, Vec<M>, Vec<Support<T>>, Vec<NodalLoad<T>>);

#[rustfmt::skip]
fn shared<T: Float, M, const K: usize>(
    c: &mut Cursor<'_>,
    n: [usize; 4],
    mid: impl Fn([f64; K]) -> Res<M>,
) -> Res<Shared<T, M>> {
    let nodes = c.rows(n[0], |r: [f64; 2]| Ok(r.map(T::from_f64)))?;
    let mid = c.rows(n[1], mid)?;
    let supports = c.rows(n[2], |[node, a, b, r, k0, k1, k2]: [f64; 7]| {
        let spring = [k0, k1, k2].map(T::from_f64);
        Ok(Support { node: counted(node)?, fix: [flag(a)?, flag(b)?, flag(r)?], spring })
    })?;
    let loads = c.rows(n[3], |[node, fx, fy, mz]: [f64; 4]| {
        Ok(NodalLoad { node: counted(node)?, force: [fx, fy, mz].map(T::from_f64) })
    })?;
    Ok((nodes, mid, supports, loads))
}

/// Runs a solver on zeroed work, displacement and reaction lists; the result is the
/// displacements, then the reactions.
fn solved<T: Float, R>(
    dofs: usize,
    out: &mut Vec<f64>,
    run: impl FnOnce(&mut [T], &mut [T], &mut [T]) -> Res<R>,
) -> Res<R> {
    if dofs
        .checked_mul(dofs.saturating_add(1))
        .is_none_or(|w| w > MAX_VALUES)
    {
        return Err(bad("the model is too large"));
    }
    let mut work = vec![T::ZERO; model::work_len(dofs)];
    let (mut disp, mut react) = (vec![T::ZERO; dofs], vec![T::ZERO; dofs]);
    let done = run(&mut work, &mut disp, &mut react)?;
    emit(out, disp.into_iter().chain(react));
    Ok(done)
}

fn emit<T: Float>(out: &mut Vec<f64>, list: impl IntoIterator<Item = T>) {
    out.extend(list.into_iter().map(Float::to_f64));
}

#[rustfmt::skip]
fn truss_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    let mut c = Cursor(args);
    let n = [c.count()?, c.count()?, c.count()?, c.count()?];
    let (nodes, bars, supports, loads) = shared::<T, _, 4>(&mut c, n, |[s, e, young, area]| {
        Ok(Bar { start: counted(s)?, end: counted(e)?, e: T::from_f64(young), area: T::from_f64(area) })
    })?;
    let t = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
    let len = if function == 41 || function == 42 { c.count()? } else { 0 };
    let strain = values::<T>(c.take(len)?);
    let rest = values::<T>(c.0);
    match function {
        21 if rest.is_empty() => solved(t.dofs(), out, |w, d, r| cn(truss::truss_solve(&t, w, d, r), "model work work_len disp disp_len react react_len")),
        41 => solved(t.dofs(), out, |w, d, r| {
            let result = truss::truss_solve_imposed(&t, &strain, &rest, w, d, r);
            cn(result, "model strain strain_len prescribed prescribed_len work work_len disp disp_len react react_len")
        }),
        21 => Err(COUNT),
        _ => {
            let mut f = vec![T::ZERO; bars.len()];
            if function == 42 {
                let result = truss::bar_forces_imposed(&t, &strain, &rest, &mut f);
                cn(result, "model strain strain_len disp disp_len out out_len")?;
            } else {
                cn(truss::bar_forces(&t, &rest, &mut f), "model disp disp_len out out_len")?;
            }
            emit(out, f);
            Ok(())
        }
    }
}

#[rustfmt::skip]
fn frame_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    let mut c = Cursor(args);
    let n = [c.count()?, c.count()?, c.count()?, c.count()?];
    let ml = c.count()?;
    let (nodes, members, supports, loads) = shared::<T, _, 6>(&mut c, n, |[s, end, young, a, i, code]| {
        let release = release_of(T::from_f64(code), &["frame"])?;
        let [e, area, inertia] = [young, a, i].map(T::from_f64);
        Ok(Member { start: counted(s)?, end: counted(end)?, e, area, inertia, release })
    })?;
    let member_loads = c.rows(ml, |[member, f0, f1, f2, f3, f4, f5]: [f64; 7]| {
        Ok(MemberLoad { member: counted(member)?, fef: [f0, f1, f2, f3, f4, f5].map(T::from_f64) })
    })?;
    let f = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &member_loads };
    let rest = values::<T>(c.0);
    match function {
        23 if rest.is_empty() => solved(f.dofs(), out, |w, d, r| cn(frame::frame_solve(&f, w, d, r), "model work work_len disp disp_len react react_len")),
        24 => {
            let mut forces = vec![[T::ZERO; 6]; members.len()];
            cn(frame::member_end_forces(&f, &rest, &mut forces), "model disp disp_len out out_len")?;
            emit(out, forces.into_iter().flatten());
            Ok(())
        }
        33 => solved(f.dofs(), out, |w, d, r| {
            let result = frame::frame_solve_with_axial(&f, &rest, w, d, r);
            cn(result, "model axial axial_len work work_len disp disp_len react react_len")
        }),
        34 if rest.len() == 2 => {
            let max_iter = counted(rest.first().map_or(-1.0, |v| v.to_f64()))?;
            let tol = rest.get(1).copied().unwrap_or(T::ZERO);
            let mut axial = vec![T::ZERO; members.len()];
            let steps = solved(f.dofs(), out, |w, d, r| {
                let result = frame::frame_solve_p_delta(&f, max_iter, tol, &mut axial, w, d, r);
                cn(result, "model max_iter tol axial axial_len work work_len disp disp_len react react_len")
            })?;
            emit(out, axial);
            out.push(u32::try_from(steps).map_or(0.0, f64::from));
            Ok(())
        }
        23 | 34 => Err(COUNT),
        _ => solved(f.dofs(), out, |w, d, r| {
            let result = frame::frame_solve_prescribed(&f, &rest, w, d, r);
            cn(result, "model prescribed prescribed_len work work_len disp disp_len react react_len")
        }),
    }
}

/// Calls one function. The count of `args` and the number are checked; core errors are `Core`.
/// Floats are rounded to `T`. A matrix result is row-major and a struct result is in field order.
/// A slice argument is the rest of the list; where two slices meet, a length comes first.
/// # Errors
/// `BadCall` for a wrong count, an unknown number, a list above 16777216 values or a number
/// that a later part adds; `Core` for a core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(bad("the list is too long"));
    }
    match function {
        0..=2 | 31 | 32 => element_call::<T>(function, args, out),
        7..=10 => fixed_end_call::<T>(function, args, out),
        5 | 6 => projection_call::<T>(function, args, out),
        3 | 4 | 37..=40 => release_call::<T>(function, args, out),
        17 => ldlt::<T>(args, out),
        18 => work_len(args, out),
        36 => check_slices::<T>(args),
        11..=14 => load_call::<T>(function, args, out),
        15 | 16 | 25..=30 => diagram_call::<T>(function, args, out),
        21 | 41 | 42 | 22 => truss_call::<T>(function, args, out),
        23 | 24 | 33..=35 => frame_call::<T>(function, args, out),
        43..=47 => frame3d_call::<T>(function, args, out),
        48..=50 => inclined_call::<T>(function, args, out),
        51..=53 => band_call::<T>(function, args, out),
        _ => Err(bad("unknown function number")),
    }
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmFrameErrorDetail,
}

fn clear_detail(code: i32) -> RmFrameErrorDetail {
    RmFrameErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State {
        args: Vec::new(),
        result: Vec::new(),
        detail: RmFrameErrorDetail {
            code: 0, set: 0, expected: 0, found: 0, index: 0,
            expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128],
        },
    }) };
}

fn address<P>(pointer: *const P) -> u32 {
    u32::try_from(pointer.addr()).unwrap_or(0)
}

/// Runs the call on the stored argument list; gives the status (0, a C code or 100).
#[must_use]
pub fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|state| {
        state.result.clear();
        let State {
            args,
            result,
            detail,
        } = state;
        match call::<T>(function, args, result) {
            Ok(()) => {
                *detail = clear_detail(0);
                0
            }
            Err(fault) => {
                result.clear();
                *detail = match fault {
                    Fault::BadCall(_) => clear_detail(RM_FRAME_WASM_BAD_CALL),
                    Fault::Core(core) => core.detail(),
                };
                detail.code
            }
        }
    })
}

/// Sets the argument list to `count` values and gives its address; 0 when `count` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|state| match usize::try_from(count) {
        Ok(n) if n <= MAX_VALUES => {
            state.args.clear();
            state.args.resize(n, 0.0);
            address(state.args.as_ptr())
        }
        _ => 0,
    })
}

/// Calls a function with f64 arguments; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Calls a function with each float argument rounded to f32; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|state| address(state.result.as_ptr()))
}

/// Number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_result_len() -> u32 {
    STATE.with_borrow(|state| u32::try_from(state.result.len()).unwrap_or(0))
}

/// Address of the detail record of the last call (the C library struct).
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|state| address(&raw const state.detail))
}

/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the nul-terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|k| FUNCTION_NAMES.get(k))
        .map_or(0, |name| address(name.as_ptr()))
}

/// Address of the nul-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_status_name(status: i32) -> u32 {
    if status == RM_FRAME_WASM_BAD_CALL {
        address::<c_char>(c"bad_call".as_ptr())
    } else {
        address(ricemath_frame_capi::rm_frame_error_kind_name(status))
    }
}

/// Address of the nul-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_version() -> u32 {
    address(ricemath_frame_capi::rm_frame_version())
}

mod uncertain_table;
use uncertain_table::UNCERTAIN;

/// The pointers of one propagate call.
pub(crate) struct UPointers {
    pub(crate) value: *const f64,
    pub(crate) std_dev: *const f64,
    pub(crate) corr: *const f64,
    pub(crate) release: i32,
    pub(crate) out_value: *mut f64,
    pub(crate) out_std_dev: *mut f64,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut f64,
    pub(crate) detail: *mut RmFrameErrorDetail,
}

/// The release code is a small integer stored as an f64; 0 when it is missing or not a code.
fn release_code(x: Option<&f64>) -> i32 {
    x.map_or(0, |v| {
        (0_i32..=63)
            .find(|k| (f64::from(*k) - *v).abs() < 0.5)
            .unwrap_or(0)
    })
}

fn u_row(function: u32) -> Option<(&'static str, usize, usize, bool)> {
    let name = usize::try_from(function)
        .ok()
        .and_then(|k| FUNCTION_NAMES.get(k))?
        .to_str()
        .ok()?;
    UNCERTAIN.iter().copied().find(|row| row.0 == name)
}

/// Runs the uncertain form on the stored argument list; gives the status (0, a C code or 100).
///
/// Argument list: N values, the release code when the function has one, N standard deviations,
/// and optionally the N x N correlation matrix row by row. Result list: M values, M standard
/// deviations, M notes, then the gradient (M x N, row by row).
#[must_use]
pub fn run_u(function: u32) -> i32 {
    STATE.with_borrow_mut(|state| {
        state.result.clear();
        let State {
            args,
            result,
            detail,
        } = state;
        *detail = clear_detail(0);
        let Some((name, n, m, rel)) = u_row(function) else {
            *detail = clear_detail(RM_FRAME_WASM_BAD_CALL);
            return RM_FRAME_WASM_BAD_CALL;
        };
        let base = 2 * n + usize::from(rel);
        if args.len() != base && args.len() != base + n * n {
            *detail = clear_detail(RM_FRAME_WASM_BAD_CALL);
            return RM_FRAME_WASM_BAD_CALL;
        }
        let mut notes = vec![0_i32; m];
        let mut out = vec![0.0_f64; 2 * m + m * n];
        let (out_value, rest) = out.split_at_mut(m);
        let (out_std_dev, out_grad) = rest.split_at_mut(m);
        let std_at = n + usize::from(rel);
        let ptrs = UPointers {
            value: args.as_ptr(),
            std_dev: args
                .get(std_at..)
                .map_or(core::ptr::null(), <[f64]>::as_ptr),
            corr: args.get(base..).map_or(core::ptr::null(), |t| {
                if t.is_empty() {
                    core::ptr::null()
                } else {
                    t.as_ptr()
                }
            }),
            release: if rel { release_code(args.get(n)) } else { 0 },
            out_value: out_value.as_mut_ptr(),
            out_std_dev: out_std_dev.as_mut_ptr(),
            out_note: notes.as_mut_ptr(),
            out_grad: out_grad.as_mut_ptr(),
            detail: &raw mut *detail,
        };
        // SAFETY: the buffers have the sizes of the table row and `detail` is a separate struct.
        let status =
            unsafe { uncertain_table::propagate(name, &ptrs) }.unwrap_or(RM_FRAME_WASM_BAD_CALL);
        if status != 0 {
            return status;
        }
        result.extend_from_slice(out_value);
        result.extend_from_slice(out_std_dev);
        result.extend(notes.iter().map(|k| f64::from(*k)));
        result.extend_from_slice(out_grad);
        0
    })
}

/// Calls the uncertain form of a function; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_call_u(function: u32) -> i32 {
    run_u(function)
}

/// Shape of the uncertain form: inputs + 256 * outputs + 2^24 if it takes a release code; 0 if
/// the function has no uncertain form.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_wasm_u_info(function: u32) -> u32 {
    u_row(function).map_or(0, |(_, n, m, rel)| {
        u32::try_from(n + 256 * m).unwrap_or(0) + if rel { 1 << 24 } else { 0 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits<T: Float>(r: Result<impl IntoIterator<Item = T>, Error>) -> Vec<u64> {
        r.unwrap()
            .into_iter()
            .map(|v| v.to_f64().to_bits())
            .collect()
    }
    fn flat<T: Float, const N: usize>(r: Result<[[T; N]; N], Error>) -> Vec<u64> {
        bits(r.map(|m| m.into_iter().flatten().collect::<Vec<T>>()))
    }
    fn got<T: Float>(function: u32, args: &[f64]) -> Vec<u64> {
        let mut out = Vec::new();
        call::<T>(function, args, &mut out).unwrap();
        out.iter().map(|v| v.to_bits()).collect()
    }
    fn p<T: Float>(v: f64) -> T {
        T::from_f64(v)
    }

    fn each_function<T: Float>() {
        let (e, a, i, l) = (2e8, 0.004, 1e-5, 4.0);
        let (e_, a_, i_, l_) = (p::<T>(e), p::<T>(a), p::<T>(i), p::<T>(l));
        let (s_, t_) = ([p::<T>(0.0); 2], [p::<T>(3.0), p::<T>(4.0)]);
        assert_eq!(
            got::<T>(0, &[e, a, i, l]),
            flat(element::frame_local_stiffness(e_, a_, i_, l_))
        );
        assert_eq!(
            got::<T>(1, &[e, a, i, 0.0, 0.0, 3.0, 4.0]),
            flat(element::frame_global_stiffness(e_, a_, i_, s_, t_))
        );
        assert_eq!(
            got::<T>(2, &[e, a, 0.0, 0.0, 3.0, 4.0]),
            flat(element::truss_global_stiffness(e_, a_, s_, t_))
        );
        assert_eq!(
            got::<T>(31, &[10.0, l]),
            flat(element::frame_local_geometric_stiffness(p(10.0), l_))
        );
        assert_eq!(
            got::<T>(32, &[10.0, 0.0, 0.0, 3.0, 4.0]),
            flat(element::frame_global_geometric_stiffness(p(10.0), s_, t_))
        );
        assert_eq!(got::<T>(18, &[6.0]), vec![42.0_f64.to_bits()]);
        let mut x = [p::<T>(4.0)];
        let mut b = [p::<T>(8.0)];
        linalg::ldlt_solve(&mut [p::<T>(4.0)], &mut b).unwrap();
        x[0] = b[0];
        assert_eq!(got::<T>(17, &[1.0, 4.0, 8.0]), bits(Ok::<_, Error>(x)));
        assert_eq!(
            got::<T>(
                36,
                &[
                    2.0, 6.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
                ]
            ),
            Vec::<u64>::new()
        );
    }

    fn load_cases<T: Float>() {
        let (l, s_, t_) = (4.0, [p::<T>(0.0); 2], [p::<T>(3.0), p::<T>(4.0)]);
        let l_ = p::<T>(l);
        assert_eq!(
            got::<T>(7, &[5.0, l]),
            bits(fixed_end::fef_uniform(p::<T>(5.0), l_))
        );
        assert_eq!(
            got::<T>(8, &[5.0, 1.0, 3.0, l]),
            bits(fixed_end::fef_partial_uniform(
                p::<T>(5.0),
                p(1.0),
                p(3.0),
                l_
            ))
        );
        assert_eq!(
            got::<T>(9, &[5.0, 1.0, l]),
            bits(fixed_end::fef_point(p::<T>(5.0), p(1.0), l_))
        );
        assert_eq!(
            got::<T>(10, &[5.0, 1.0, l]),
            bits(fixed_end::fef_couple(p::<T>(5.0), p(1.0), l_))
        );
        assert_eq!(
            got::<T>(5, &[1.0, -2.0, 0.0, 0.0, 3.0, 4.0]),
            bits(projection::local_load(p::<T>(1.0), p(-2.0), s_, t_))
        );
        assert_eq!(
            got::<T>(6, &[-2.0, 0.0, 0.0, 3.0, 4.0]),
            bits(projection::projected_load(p::<T>(-2.0), s_, t_))
        );
    }

    fn release_cases<T: Float>() {
        let (e, a, i, l, g) = (2e8, 0.004, 1e-5, 4.0, 8e7);
        let fef = [0.0, 5.0, 3.0, 0.0, 5.0, -3.0];
        let f6 = fef.map(p::<T>);
        let (e_, a_, i_, l_, g_) = (p::<T>(e), p::<T>(a), p::<T>(i), p::<T>(l), p::<T>(g));
        let (s_, t_) = ([p::<T>(0.0); 2], [p::<T>(3.0), p::<T>(4.0)]);
        for (code, r) in [
            Release::Neither,
            Release::Start,
            Release::End,
            Release::Both,
        ]
        .into_iter()
        .enumerate()
        {
            let c = f64::from(u8::try_from(code).unwrap());
            assert_eq!(
                got::<T>(3, &[e, a, i, l, c]),
                flat(release::released_local_stiffness(e_, a_, i_, l_, r))
            );
            let mut args = vec![l];
            args.extend(fef);
            args.push(c);
            assert_eq!(
                got::<T>(4, &args),
                bits(release::released_fixed_end(l_, f6, r))
            );
        }
        assert_eq!(
            got::<T>(37, &[e, g, a, 0.003, i, l]),
            flat(release::timoshenko_local_stiffness(
                e_,
                g_,
                a_,
                p(0.003),
                i_,
                l_
            ))
        );
        assert_eq!(
            got::<T>(38, &[e, g, a, 0.003, i, 0.0, 0.0, 3.0, 4.0]),
            flat(release::timoshenko_global_stiffness(
                e_,
                g_,
                a_,
                p(0.003),
                i_,
                s_,
                t_
            ))
        );
        assert_eq!(
            got::<T>(39, &[e, a, i, l, 1e4, 2e4]),
            flat(release::spring_local_stiffness(
                e_,
                a_,
                i_,
                l_,
                p(1e4),
                p(2e4)
            ))
        );
        let mut args = vec![e, i, l, 1e4, 2e4];
        args.extend(fef);
        assert_eq!(
            got::<T>(40, &args),
            bits(release::spring_fixed_end(e_, i_, l_, p(1e4), p(2e4), f6))
        );
    }

    #[test]
    fn core_bits_f64_and_f32() {
        each_function::<f64>();
        each_function::<f32>();
        load_cases::<f64>();
        load_cases::<f32>();
        release_cases::<f64>();
        release_cases::<f32>();
    }

    fn detail_of(function: u32, args: &[f64]) -> (i32, RmFrameErrorDetail) {
        STATE.with_borrow_mut(|s| s.args = args.to_vec());
        let status = run::<f64>(function);
        (status, STATE.with_borrow(|s| s.detail))
    }
    fn field(d: &RmFrameErrorDetail) -> Vec<u8> {
        d.field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
            .collect()
    }

    fn eq<T: Float>(no: u32, args: &[f64], want: Result<impl IntoIterator<Item = T>, Error>) {
        assert_eq!(got::<T>(no, args), bits(want));
    }

    macro_rules! chk {
        ($t:ty, $no:expr, $f:path, $($a:expr),+) => {
            eq::<$t>($no, &[$($a),+], $f($(p::<$t>($a)),+))
        };
        ($t:ty, $no:expr, $f:path, $q:ident; $($a:expr),+) => {
            eq::<$t>($no, &[&$q[..], &[$($a),+]].concat(), $f($q.map(p::<$t>), $(p::<$t>($a)),+))
        };
    }

    #[rustfmt::skip]
    fn more_cases<T: Float>() {
        let q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        chk!(T, 11, varying::fef_linear, 2.0, 3.0, 1.0, 3.0, 4.0);
        chk!(T, 12, varying::fef_axial_uniform, 2.0, 4.0);
        chk!(T, 13, varying::fef_axial_point, 2.0, 1.0, 4.0);
        chk!(T, 14, fef_thermal, 2e8, 0.004, 1e-5, 1.2e-5, 20.0, 5.0, 0.3);
        chk!(T, 15, diagram::section_forces, q; 2.0, 1.0, 4.0, 1.5);
        chk!(T, 16, diagram::section_deflection, q; 2e8, 1e-5, 2.0, 4.0, 1.5);
        chk!(T, 25, diagram::section_forces_point, q; 3.0, 1.0, 4.0, 1.5);
        chk!(T, 26, diagram::section_forces_linear, q; 2.0, 3.0, 1.0, 3.0, 4.0, 1.5);
        chk!(T, 27, diagram::section_forces_couple, q; 3.0, 1.0, 4.0, 1.5);
        chk!(T, 28, diagram::section_deflection_point, q; 2e8, 1e-5, 3.0, 1.0, 4.0, 1.5);
        chk!(T, 29, diagram::section_deflection_couple, q; 2e8, 1e-5, 3.0, 1.0, 4.0, 1.5);
        let load = LinearLoad { w1: p::<T>(2.0), w2: p(3.0), a: p(1.0), b: p(3.0) };
        let want = diagram::section_deflection_linear(q.map(p), p(2e8), p(1e-5), load, p(4.0), p(1.5));
        eq::<T>(30, &[&q[..], &[2e8, 1e-5, 2.0, 3.0, 1.0, 3.0, 4.0, 1.5]].concat(), want);
    }

    fn f64s<T: Float>(list: &[T]) -> Vec<f64> {
        list.iter().map(|v| v.to_f64()).collect()
    }

    fn zeros<T: Float>(n: usize) -> Vec<T> {
        vec![p::<T>(0.0); n]
    }

    /// Runs a solver on fresh lists; gives the displacements, then the reactions.
    fn solve<T: Float>(n: usize, f: impl FnOnce(&mut [T], &mut [T], &mut [T])) -> Vec<T> {
        let (mut w, mut d, mut r) = (zeros(model::work_len(n)), zeros(n), zeros(n));
        f(&mut w, &mut d, &mut r);
        d.extend(r);
        d
    }

    #[rustfmt::skip]
    fn sup<T: Float>(node: usize, fix: [bool; 3]) -> Support<T> {
        Support { node, fix, spring: [p::<T>(0.0); 3] }
    }

    #[rustfmt::skip]
    fn truss_cases<T: Float>() {
        let nodes = [[0.0, 0.0], [4.0, 0.0]].map(|n| n.map(p::<T>));
        let bars = [Bar { start: 0, end: 1, e: p::<T>(2e8), area: p(0.004) }];
        let supports = [sup(0, [true, true, false]), sup(1, [false, true, false])];
        let loads = [NodalLoad { node: 1, force: [5.0, 0.0, 0.0].map(p::<T>) }];
        let t = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
        let head = [2.0, 1.0, 2.0, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0, 1.0, 2e8, 0.004, 0.0, 1.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 5.0, 0.0, 0.0];
        let ds = solve::<T>(4, |w, d, r| truss::truss_solve(&t, w, d, r).unwrap());
        eq::<T>(21, &head, Ok(ds.clone()));
        let mut f = zeros::<T>(1);
        truss::bar_forces(&t, &ds[..4], &mut f).unwrap();
        eq::<T>(22, &[&head[..], &f64s(&ds[..4])].concat(), Ok(f.clone()));
        let (strain, presc) = ([1e-5], [0.0, 0.0, 0.0, 0.001]);
        let ds = solve::<T>(4, |w, d, r| {
            truss::truss_solve_imposed(&t, &strain.map(p), &presc.map(p), w, d, r).unwrap();
        });
        eq::<T>(41, &[&head[..], &[1.0], &strain, &presc].concat(), Ok(ds.clone()));
        truss::bar_forces_imposed(&t, &strain.map(p), &ds[..4], &mut f).unwrap();
        eq::<T>(42, &[&head[..], &[1.0], &strain, &f64s(&ds[..4])].concat(), Ok(f));
    }

    #[rustfmt::skip]
    fn frame_cases<T: Float>() {
        let nodes = [[0.0, 0.0], [4.0, 0.0]].map(|n| n.map(p::<T>));
        let members = [Member { start: 0, end: 1, e: p::<T>(2e8), area: p(0.004), inertia: p(1e-5), release: Release::Neither }];
        let supports = [sup(0, [true; 3])];
        let loads = [NodalLoad { node: 1, force: [-5.0, -10.0, 0.0].map(p::<T>) }];
        let member_loads = [MemberLoad { member: 0, fef: [0.0, 5.0, 3.0, 0.0, 5.0, -3.0].map(p::<T>) }];
        let f = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &member_loads };
        let head = [2.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0, 1.0, 2e8, 0.004, 1e-5, 0.0, 0.0, 1.0,
            1.0, 1.0, 0.0, 0.0, 0.0, 1.0, -5.0, -10.0, 0.0, 0.0, 0.0, 5.0, 3.0, 0.0, 5.0, -3.0];
        let ds = solve::<T>(6, |w, d, r| frame::frame_solve(&f, w, d, r).unwrap());
        eq::<T>(23, &head, Ok(ds.clone()));
        let mut forces = [[p::<T>(0.0); 6]];
        frame::member_end_forces(&f, &ds[..6], &mut forces).unwrap();
        eq::<T>(24, &[&head[..], &f64s(&ds[..6])].concat(), Ok(forces.into_iter().flatten()));
        let ds = solve::<T>(6, |w, d, r| { frame::frame_solve_with_axial(&f, &[p(-5.0)], w, d, r).unwrap(); });
        eq::<T>(33, &[&head[..], &[-5.0]].concat(), Ok(ds));
        let (mut ax, mut steps) = (zeros::<T>(1), 0);
        let mut ds = solve::<T>(6, |w, d, r| {
            steps = frame::frame_solve_p_delta(&f, 50, p(1e-3), &mut ax, w, d, r).unwrap();
        });
        ds.extend(ax);
        let want = [f64s(&ds), vec![f64::from(u32::try_from(steps).unwrap())]].concat();
        let want: Vec<u64> = want.iter().map(|v| v.to_bits()).collect();
        assert_eq!(got::<T>(34, &[&head[..], &[50.0, 1e-3]].concat()), want);
        let presc = [0.0, 0.002, 0.0, 0.0, 0.0, 0.0];
        let ds = solve::<T>(6, |w, d, r| { frame::frame_solve_prescribed(&f, &presc.map(p), w, d, r).unwrap(); });
        eq::<T>(35, &[&head[..], &presc].concat(), Ok(ds));
    }

    fn frame3d_cases<T: Float>() {
        use ricemath_frame::frame3d as f3;
        let v = |a: [f64; 3]| a.map(p::<T>);
        let (s, t, up) = ([0.0, 0.0, 0.0], [2.0, 3.0, 6.0], [0.0, 0.0, 1.0]);
        let sec = [2e8, 8e7, 0.004, 1e-5, 2e-5, 3e-6];
        let q = sec.map(p::<T>);
        let rot = f3::rotation(v(s), v(t), v(up)).map(|m| m.into_iter().flatten());
        eq::<T>(43, &[s, t, up].concat(), rot);
        let local = f3::local_stiffness(q[0], q[1], q[2], q[3], q[4], q[5], p::<T>(3.0));
        eq::<T>(
            44,
            &[&sec[..], &[3.0]].concat(),
            local.map(|m| m.into_iter().flatten()),
        );
        let global = f3::global_stiffness(
            f3::Section3 {
                e: q[0],
                g: q[1],
                area: q[2],
                iy: q[3],
                iz: q[4],
                j: q[5],
            },
            v(s),
            v(t),
            v(up),
        );
        eq::<T>(
            45,
            &[&sec[..], &s, &t, &up].concat(),
            global.map(|m| m.into_iter().flatten()),
        );
        eq::<T>(
            46,
            &[2.0, 100.0, 400.0],
            f3::amplify_p_delta_af(p::<T>(2.0), p(100.0), p(400.0)).map(|x| [x]),
        );
        let cases = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let cs = cases.map(p::<T>);
        let mut want = [p::<T>(0.0); 3];
        let result =
            f3::combine(&[&cs[..3], &cs[3..]], &[p(1.5), p(-2.0)], &mut want).map(|()| want);
        eq::<T>(47, &[&[2.0, 3.0, 1.5, -2.0][..], &cases].concat(), result);
        // A short list, a bad length and an invalid member are refused.
        assert_eq!(got_status::<T>(47, &[2.0, 3.0, 1.5, -2.0, 1.0]), 100);
        assert_ne!(
            got_status::<T>(44, &[2e8, 8e7, 0.004, 1e-5, 2e-5, 3e-6, 0.0]),
            0
        );
    }

    #[rustfmt::skip]
    fn inclined_band_cases<T: Float>() {
        use ricemath_frame::{band, inclined};
        let v = |a: &[f64]| a.iter().map(|x| p::<T>(*x)).collect::<Vec<T>>();
        let (cos, sin) = (p::<T>(0.6), p::<T>(0.8));
        eq::<T>(48, &[0.6, 0.8], inclined::inclined_rotation(cos, sin).map(|m| m.into_iter().flatten()));
        let k = [10.0, 2.0, 0.0, 2.0, 20.0, 1.0, 0.0, 1.0, 5.0];
        let f = [7.0, 3.0, 1.0];
        let (mut rk, mut rf, mut back, mut low, mut x) = (v(&k), v(&f), v(&f), v(&[0.0; 6]), v(&f));
        let done = inclined::inclined_restrain(&mut rk, &mut rf, 0, cos, sin);
        eq::<T>(49, &[&[3.0, 0.0, 0.6, 0.8][..], &k, &f].concat(), done.map(|()| rk.into_iter().chain(rf)));
        let done = inclined::inclined_restore(&mut back, 0, cos, sin);
        eq::<T>(50, &[&[0.0, 0.6, 0.8][..], &f].concat(), done.map(|()| back));
        let bw = band::half_bandwidth(&v(&k), 3).map(|n| [p::<T>(f64::from(u32::try_from(n).unwrap()))]);
        eq::<T>(51, &[&[3.0][..], &k].concat(), bw);
        let done = band::band_from_dense(&v(&k), 3, 1, &mut low);
        eq::<T>(52, &[&[3.0, 1.0][..], &k].concat(), done.map(|()| low.clone()));
        let list: Vec<f64> = low.iter().map(|x| x.to_f64()).collect();
        let done = band::band_ldlt_solve(&mut low, 1, &mut x);
        eq::<T>(53, &[&[1.0, 3.0][..], &list, &f].concat(), done.map(|()| x));
        // A node outside the system and a bad axis pair give core codes.
        assert_eq!(got_status::<T>(50, &[1.0, 0.6, 0.8, 1.0, 2.0, 3.0]), 769);
        assert_eq!(got_status::<T>(48, &[1.0, 1.0]), 257);
        assert_eq!(got_status::<T>(53, &[1.0]), 100);
    }

    #[test]
    fn core_bits_inclined_band() {
        inclined_band_cases::<f64>();
        inclined_band_cases::<f32>();
    }

    fn got_status<T: Float>(function: u32, args: &[f64]) -> i32 {
        STATE.with_borrow_mut(|s| s.args = args.to_vec());
        run::<T>(function)
    }

    #[test]
    fn core_bits_frame3d() {
        frame3d_cases::<f64>();
        frame3d_cases::<f32>();
    }

    #[test]
    fn core_bits_more_functions() {
        more_cases::<f64>();
        more_cases::<f32>();
        truss_cases::<f64>();
        truss_cases::<f32>();
        frame_cases::<f64>();
        frame_cases::<f32>();
    }

    #[test]
    fn core_errors_and_wrong_counts_more_functions() {
        let q = [0.0; 6];
        for (no, args, status, name) in [
            (11, vec![1.0, 1.0, 0.0, 1.0, 0.0], 1281, "l"),
            (14, vec![0.0, 0.004, 1e-5, 1e-5, 1.0, 1.0, 0.3], 257, "e"),
            (15, [&q[..], &[1.0, 1.0, 4.0, 9.0]].concat(), 1281, "x"),
            (22, vec![0.0; 5], 513, "disp"),
            (23, vec![1e9, 0.0, 0.0, 0.0, 0.0], 100, ""),
        ] {
            let (got_status, d) = detail_of(no, &args);
            assert_eq!((got_status, field(&d)), (status, name.as_bytes().to_vec()));
        }
        for function in [11_u32, 14, 15, 21, 22, 23, 24, 30, 33, 34, 35, 41, 42] {
            STATE.with_borrow_mut(|s| (s.args, s.result) = (vec![1.0, 2.0], vec![1.0]));
            assert_eq!(run::<f64>(function), 100);
            assert!(STATE.with_borrow(|s| s.result.is_empty()));
            assert_eq!(run::<f32>(function), 100);
        }
    }

    #[test]
    fn core_errors_give_c_codes() {
        let (status, d) = detail_of(0, &[2e8, 0.004, 1e-5, 0.0]);
        assert_eq!((status, d.code, field(&d)), (1025, 1025, b"l".to_vec()));
        let (status, d) = detail_of(7, &[1.0, 0.0]);
        assert_eq!((status, field(&d)), (513, b"l".to_vec()));
        let (status, d) = detail_of(17, &[1.0, 0.0, 1.0]);
        assert_eq!((status, d.set, d.index), (2, 4, 0));
        let (status, d) = detail_of(36, &[2.0, 0.0, 0.0]);
        assert_eq!((status, field(&d)), (513, b"work".to_vec()));
        let (status, d) = detail_of(5, &[1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!((status & 255, field(&d)), (1, b"end".to_vec()));
        let (status, d) = detail_of(3, &[2e8, 0.004, 1e-5, 4.0, 9.0]);
        assert_eq!((status, field(&d)), (1281, b"release".to_vec()));
    }

    #[test]
    fn slice_errors_keep_c_argument_positions() {
        // Given two slices, the C ABI counts each pointer and its length separately.
        for (function, args, expected) in [
            (41, vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0], 1025),
            (42, vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0], 1025),
        ] {
            let (status, detail) = detail_of(function, &args);
            assert_eq!((status, detail.code), (expected, expected));
            assert_eq!(run::<f32>(function), expected);
        }
    }

    #[test]
    fn wrong_calls_give_100_and_no_result() {
        for (function, args) in [
            (0_u32, vec![1.0]),
            (0, vec![0.0; 5]),
            (54, vec![]),
            (49, vec![3.0, 0.0, 1.0, 0.0]),
            (52, vec![1.0]),
            (19, vec![]),
            (20, vec![]),
            (7, vec![]),
        ] {
            STATE.with_borrow_mut(|s| {
                s.args = args;
                s.result = vec![1.0];
            });
            assert_eq!(run::<f64>(function), 100);
            assert!(STATE.with_borrow(|s| s.result.is_empty()));
            assert_eq!(run::<f32>(function), 100);
        }
    }

    #[test]
    fn names_and_exports() {
        assert_eq!(FUNCTION_NAMES.len(), C_EXPORT_COUNT);
        assert_eq!(rm_frame_wasm_function_count(), 54);
        assert_eq!(rm_frame_wasm_function_name(54), 0);
        // Native addresses do not fit in 32 bits, so only the size limit is checked here.
        assert_eq!(rm_frame_wasm_args(16_777_217), 0);
    }
}
