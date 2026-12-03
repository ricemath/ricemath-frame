//! WebAssembly module with a plain C ABI over `ricemath-frame`, with no formulas of its own.
//! The host writes an argument list of f64, calls one numbered export and reads an f64 result list.
//! Numbers 0 to 24 follow the export order of the C library; later numbers are core functions
//! that have no C export yet. Parts 1 and 2 give the calls of 41 functions; the others answer status 100.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_frame::{
    Bar, Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss, diagram,
    element, fixed_end, frame, linalg, model, projection, release, thermal, truss, varying,
};
use ricemath_frame_capi::{RmFrameErrorDetail, fault_of};

/// Status of a call with a wrong count, an unknown number or a number not yet served.
pub const RM_FRAME_WASM_BAD_CALL: i32 = 100;
/// Most values in an argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 43] = [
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
];

/// Number of functions that the C library exports (per precision).
pub const C_EXPORT_COUNT: usize = 25;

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
    match count(v) {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => core(
            Err(Error::InvalidInput {
                name: "supports",
                reason: "a fix flag is not 0 or 1",
            }),
            &[],
        ),
    }
}

fn names(list: &str) -> Vec<&str> {
    list.split(' ').collect()
}

type Io<'a> = (&'a [f64], &'a mut Vec<f64>, &'a str);

fn plain<T: Float, const N: usize, const K: usize>(
    (args, out, list): Io<'_>,
    f: impl FnOnce([T; N]) -> Result<[T; K], Error>,
) -> Res<()> {
    vector(out, f(fixed::<T, N>(args)?), &names(list))
}

fn section<T: Float, const M: usize, const K: usize>(
    (args, out, list): Io<'_>,
    f: impl FnOnce([T; 6], [T; M]) -> Result<[T; K], Error>,
) -> Res<()> {
    let (head, tail) = args
        .split_first_chunk::<6>()
        .ok_or_else(|| bad("wrong argument count"))?;
    vector(
        out,
        f((*head).map(T::from_f64), fixed::<T, M>(tail)?),
        &names(list),
    )
}

fn load_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    match function {
        11 => plain::<T, _, _>((args, out, "w1 w2 a b l out"), |[w1, w2, a, b, l]| {
            varying::fef_linear(w1, w2, a, b, l)
        }),
        12 => plain::<T, _, _>((args, out, "n l out"), |[n, l]| {
            varying::fef_axial_uniform(n, l)
        }),
        13 => plain::<T, _, _>((args, out, "p a l out"), |[p, a, l]| {
            varying::fef_axial_point(p, a, l)
        }),
        _ => plain::<T, _, _>(
            (args, out, "e a i alpha dt dt_grad depth out"),
            |[e, a, i, al, dt, g, h]| thermal::fef_thermal(e, a, i, al, dt, g, h),
        ),
    }
}

fn diagram_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    let io = |s| (args, out, s);
    match function {
        15 => section::<T, _, _>(io("q w n l x out"), |q, [w, n, l, x]| {
            diagram::section_forces(q, w, n, l, x)
        }),
        16 => section::<T, _, _>(io("d e i w l x out"), |d, [e, i, w, l, x]| {
            diagram::section_deflection(d, e, i, w, l, x)
        }),
        25 => section::<T, _, _>(io("q p a l x out"), |q, [p, a, l, x]| {
            diagram::section_forces_point(q, p, a, l, x)
        }),
        26 => section::<T, _, _>(io("q w1 w2 a b l x out"), |q, [w1, w2, a, b, l, x]| {
            diagram::section_forces_linear(q, w1, w2, a, b, l, x)
        }),
        27 => section::<T, _, _>(io("q m a l x out"), |q, [m, a, l, x]| {
            diagram::section_forces_couple(q, m, a, l, x)
        }),
        28 => section::<T, _, _>(io("d e i load a l x out"), |d, [e, i, p, a, l, x]| {
            diagram::section_deflection_point(d, e, i, p, a, l, x)
        }),
        29 => section::<T, _, _>(io("d e i load a l x out"), |d, [e, i, m, a, l, x]| {
            diagram::section_deflection_couple(d, e, i, m, a, l, x)
        }),
        _ => section::<T, _, _>(io("d e i load l x out"), |d, [e, i, w1, w2, a, b, l, x]| {
            let load = diagram::LinearLoad { w1, w2, a, b };
            diagram::section_deflection_linear(d, e, i, load, l, x)
        }),
    }
}

struct Cursor<'a>(&'a [f64]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Res<&'a [f64]> {
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| bad("wrong argument count"))?;
        self.0 = tail;
        Ok(head)
    }
    fn count(&mut self) -> Res<usize> {
        counted(self.take(1)?.first().copied().unwrap_or(0.0))
    }
    fn rows<const K: usize, V>(&mut self, n: usize, f: impl Fn([f64; K]) -> Res<V>) -> Res<Vec<V>> {
        let len = n
            .checked_mul(K)
            .ok_or_else(|| bad("wrong argument count"))?;
        let rows = self.take(len)?.chunks_exact(K);
        rows.filter_map(|r| <[f64; K]>::try_from(r).ok())
            .map(f)
            .collect()
    }
    fn done(&self) -> Res<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(bad("wrong argument count"))
        }
    }
    fn prefixed<T: Float>(&mut self) -> Res<Vec<T>> {
        let n = self.count()?;
        Ok(values(self.take(n)?))
    }
}

/// The node, support and load rows that truss and frame share; `mid` reads the rows between.
type Shared<T> = (Vec<[T; 2]>, Vec<Support<T>>, Vec<NodalLoad<T>>);

fn shared<T: Float>(
    c: &mut Cursor<'_>,
    n: [usize; 4],
    mid: impl FnOnce(&mut Cursor<'_>) -> Res<()>,
) -> Res<Shared<T>> {
    let nodes = c.rows(n[0], |r: [f64; 2]| Ok(r.map(T::from_f64)))?;
    mid(c)?;
    let supports = c.rows(n[2], |[node, a, b, r, k0, k1, k2]: [f64; 7]| {
        let spring = [k0, k1, k2].map(T::from_f64);
        Ok(Support {
            node: counted(node)?,
            fix: [flag(a)?, flag(b)?, flag(r)?],
            spring,
        })
    })?;
    let loads = c.rows(n[3], |[node, fx, fy, mz]: [f64; 4]| {
        Ok(NodalLoad {
            node: counted(node)?,
            force: [fx, fy, mz].map(T::from_f64),
        })
    })?;
    Ok((nodes, supports, loads))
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
    out.extend(disp.iter().chain(&react).map(|v| v.to_f64()));
    Ok(done)
}

fn emit<T: Float>(out: &mut Vec<f64>, list: impl IntoIterator<Item = T>) {
    out.extend(list.into_iter().map(|v| v.to_f64()));
}

fn truss_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    let mut c = Cursor(args);
    let counts = [c.count()?, c.count()?, c.count()?, c.count()?];
    let mut bars = Vec::new();
    let (nodes, supports, loads) = shared::<T>(&mut c, counts, |c| {
        bars = c.rows(counts[1], |[start, end, e, area]: [f64; 4]| {
            Ok(Bar {
                start: counted(start)?,
                end: counted(end)?,
                e: T::from_f64(e),
                area: T::from_f64(area),
            })
        })?;
        Ok(())
    })?;
    let t = Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &supports,
        loads: &loads,
    };
    let strain = if function == 41 || function == 42 {
        c.prefixed::<T>()?
    } else {
        Vec::new()
    };
    let rest = values::<T>(c.0);
    match function {
        21 => {
            c.done()?;
            solved(t.dofs(), out, |w, d, r| {
                core(
                    truss::truss_solve(&t, w, d, r),
                    &names("model work disp react"),
                )
            })
        }
        41 => solved(t.dofs(), out, |w, d, r| {
            let list = names("model strain prescribed work disp react");
            core(
                truss::truss_solve_imposed(&t, &strain, &rest, w, d, r),
                &list,
            )
        }),
        _ => {
            let mut f = vec![T::ZERO; bars.len()];
            if function == 42 {
                core(
                    truss::bar_forces_imposed(&t, &strain, &rest, &mut f),
                    &names("model strain disp out"),
                )?;
            } else {
                core(
                    truss::bar_forces(&t, &rest, &mut f),
                    &names("model disp out"),
                )?;
            }
            emit(out, f);
            Ok(())
        }
    }
}

fn frame_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Res<()> {
    let mut c = Cursor(args);
    let counts = [c.count()?, c.count()?, c.count()?, c.count()?];
    let ml = c.count()?;
    let mut members = Vec::new();
    let (nodes, supports, loads) = shared::<T>(&mut c, counts, |c| {
        members = c.rows(
            counts[1],
            |[start, end, e, area, inertia, code]: [f64; 6]| {
                let release = release_of(T::from_f64(code), &["frame"])?;
                let (e, area, inertia) = (T::from_f64(e), T::from_f64(area), T::from_f64(inertia));
                Ok(Member {
                    start: counted(start)?,
                    end: counted(end)?,
                    e,
                    area,
                    inertia,
                    release,
                })
            },
        )?;
        Ok(())
    })?;
    let member_loads = c.rows(ml, |[member, f0, f1, f2, f3, f4, f5]: [f64; 7]| {
        Ok(MemberLoad {
            member: counted(member)?,
            fef: [f0, f1, f2, f3, f4, f5].map(T::from_f64),
        })
    })?;
    let f = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &member_loads,
    };
    let rest = values::<T>(c.0);
    match function {
        23 => {
            c.done()?;
            solved(f.dofs(), out, |w, d, r| {
                core(
                    frame::frame_solve(&f, w, d, r),
                    &names("model work disp react"),
                )
            })
        }
        24 => {
            let mut forces = vec![[T::ZERO; 6]; members.len()];
            core(
                frame::member_end_forces(&f, &rest, &mut forces),
                &names("model disp out"),
            )?;
            emit(out, forces.into_iter().flatten());
            Ok(())
        }
        33 => solved(f.dofs(), out, |w, d, r| {
            core(
                frame::frame_solve_with_axial(&f, &rest, w, d, r),
                &names("model axial work disp react"),
            )
        }),
        34 => {
            let max_iter = counted(c.0.first().copied().unwrap_or(-1.0))?;
            let tol = rest.get(1).copied().filter(|_| rest.len() == 2);
            let tol = tol.ok_or_else(|| bad("wrong argument count"))?;
            let mut axial = vec![T::ZERO; members.len()];
            let list = names("model max_iter tol axial work disp react");
            let steps = solved(f.dofs(), out, |w, d, r| {
                core(
                    frame::frame_solve_p_delta(&f, max_iter, tol, &mut axial, w, d, r),
                    &list,
                )
            })?;
            emit(out, axial);
            out.push(u32::try_from(steps).map_or(0.0, f64::from));
            Ok(())
        }
        _ => solved(f.dofs(), out, |w, d, r| {
            core(
                frame::frame_solve_prescribed(&f, &rest, w, d, r),
                &names("model prescribed work disp react"),
            )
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

    fn more_cases<T: Float>() {
        let q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let q_ = q.map(p::<T>);
        let cat = |head: &[f64], tail: &[f64]| [head, tail].concat();
        assert_eq!(
            got::<T>(11, &[2.0, 3.0, 1.0, 3.0, 4.0]),
            bits(varying::fef_linear(
                p::<T>(2.0),
                p(3.0),
                p(1.0),
                p(3.0),
                p(4.0)
            ))
        );
        assert_eq!(
            got::<T>(12, &[2.0, 4.0]),
            bits(varying::fef_axial_uniform(p::<T>(2.0), p(4.0)))
        );
        assert_eq!(
            got::<T>(13, &[2.0, 1.0, 4.0]),
            bits(varying::fef_axial_point(p::<T>(2.0), p(1.0), p(4.0)))
        );
        let th = [2e8, 0.004, 1e-5, 1.2e-5, 20.0, 5.0, 0.3];
        let [e, a, i, al, dt, g, h] = th.map(p::<T>);
        assert_eq!(
            got::<T>(14, &th),
            bits(thermal::fef_thermal(e, a, i, al, dt, g, h))
        );
        let (w, n, l, x) = (p::<T>(2.0), p::<T>(1.0), p::<T>(4.0), p::<T>(1.5));
        assert_eq!(
            got::<T>(15, &cat(&q, &[2.0, 1.0, 4.0, 1.5])),
            bits(diagram::section_forces(q_, w, n, l, x))
        );
        assert_eq!(
            got::<T>(16, &cat(&q, &[2e8, 1e-5, 2.0, 4.0, 1.5])),
            bits(diagram::section_deflection(q_, e, i, w, l, x))
        );
        let (pt, at) = (p::<T>(3.0), p::<T>(1.0));
        assert_eq!(
            got::<T>(25, &cat(&q, &[3.0, 1.0, 4.0, 1.5])),
            bits(diagram::section_forces_point(q_, pt, at, l, x))
        );
        assert_eq!(
            got::<T>(26, &cat(&q, &[2.0, 3.0, 1.0, 3.0, 4.0, 1.5])),
            bits(diagram::section_forces_linear(q_, w, pt, at, pt, l, x))
        );
        assert_eq!(
            got::<T>(27, &cat(&q, &[3.0, 1.0, 4.0, 1.5])),
            bits(diagram::section_forces_couple(q_, pt, at, l, x))
        );
        assert_eq!(
            got::<T>(28, &cat(&q, &[2e8, 1e-5, 3.0, 1.0, 4.0, 1.5])),
            bits(diagram::section_deflection_point(q_, e, i, pt, at, l, x))
        );
        assert_eq!(
            got::<T>(29, &cat(&q, &[2e8, 1e-5, 3.0, 1.0, 4.0, 1.5])),
            bits(diagram::section_deflection_couple(q_, e, i, pt, at, l, x))
        );
        let load = diagram::LinearLoad {
            w1: w,
            w2: pt,
            a: at,
            b: pt,
        };
        assert_eq!(
            got::<T>(30, &cat(&q, &[2e8, 1e-5, 2.0, 3.0, 1.0, 3.0, 4.0, 1.5])),
            bits(diagram::section_deflection_linear(q_, e, i, load, l, x))
        );
    }

    const EA: [f64; 2] = [2e8, 0.004];

    fn truss_args() -> Vec<f64> {
        let mut v = vec![3.0, 3.0, 2.0, 1.0];
        v.extend([0.0, 0.0, 4.0, 0.0, 2.0, 3.0]);
        v.extend([0.0, 1.0]);
        v.extend(EA);
        v.extend([1.0, 2.0]);
        v.extend(EA);
        v.extend([0.0, 2.0]);
        v.extend(EA);
        v.extend([0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        v.extend([1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        v.extend([2.0, 3.0, -10.0, 0.0]);
        v
    }

    fn truss_cases<T: Float>() {
        let nodes = [[0.0, 0.0], [4.0, 0.0], [2.0, 3.0]].map(|n| n.map(p::<T>));
        let bar = |start, end| Bar {
            start,
            end,
            e: p::<T>(EA[0]),
            area: p(EA[1]),
        };
        let bars = [bar(0, 1), bar(1, 2), bar(0, 2)];
        let sup = |node, fix| Support {
            node,
            fix,
            spring: [p::<T>(0.0); 3],
        };
        let supports = [sup(0, [true, true, false]), sup(1, [false, true, false])];
        let loads = [NodalLoad {
            node: 2,
            force: [3.0, -10.0, 0.0].map(p::<T>),
        }];
        let t = Truss {
            nodes: &nodes,
            bars: &bars,
            supports: &supports,
            loads: &loads,
        };
        let z = vec![p::<T>(0.0); 6];
        let (mut w, mut d, mut r) = (vec![p::<T>(0.0); 42], z.clone(), z.clone());
        truss::truss_solve(&t, &mut w, &mut d, &mut r).unwrap();
        let both = |d: &[T], r: &[T]| bits(Ok::<_, Error>(d.iter().chain(r).copied()));
        assert_eq!(got::<T>(21, &truss_args()), both(&d, &r));
        let mut f = vec![p::<T>(0.0); 3];
        truss::bar_forces(&t, &d, &mut f).unwrap();
        let dv: Vec<f64> = d.iter().map(|v| v.to_f64()).collect();
        let with = |head: &[f64]| [truss_args(), head.to_vec()].concat();
        assert_eq!(got::<T>(22, &with(&dv)), bits(Ok::<_, Error>(f.clone())));
        let strain = [1e-5, 0.0, -2e-5];
        let s_ = strain.map(p::<T>);
        let mut presc = [0.0; 6];
        presc[3] = 0.001;
        let pres: Vec<T> = presc.iter().map(|v| p::<T>(*v)).collect();
        let (mut w, mut d, mut r) = (vec![p::<T>(0.0); 42], z.clone(), z);
        truss::truss_solve_imposed(&t, &s_, &pres, &mut w, &mut d, &mut r).unwrap();
        let args = with(&[&[3.0], &strain[..], &presc[..]].concat());
        assert_eq!(got::<T>(41, &args), both(&d, &r));
        truss::bar_forces_imposed(&t, &s_, &d, &mut f).unwrap();
        let dv: Vec<f64> = d.iter().map(|v| v.to_f64()).collect();
        let args = with(&[&[3.0], &strain[..], &dv[..]].concat());
        assert_eq!(got::<T>(42, &args), bits(Ok::<_, Error>(f)));
    }

    fn frame_args() -> Vec<f64> {
        let mut v = vec![3.0, 2.0, 1.0, 1.0, 1.0];
        v.extend([0.0, 0.0, 4.0, 0.0, 8.0, 0.0]);
        v.extend([0.0, 1.0, 2e8, 0.004, 1e-5, 0.0]);
        v.extend([1.0, 2.0, 2e8, 0.004, 1e-5, 0.0]);
        v.extend([0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0]);
        v.extend([2.0, -5.0, -10.0, 0.0]);
        v.extend([0.0, 0.0, 5.0, 3.0, 0.0, 5.0, -3.0]);
        v
    }

    fn frame_cases<T: Float>() {
        let nodes = [[0.0, 0.0], [4.0, 0.0], [8.0, 0.0]].map(|n| n.map(p::<T>));
        let member = |start, end, release| Member {
            start,
            end,
            e: p::<T>(2e8),
            area: p(0.004),
            inertia: p(1e-5),
            release,
        };
        let members = [
            member(0, 1, Release::Neither),
            member(1, 2, Release::Neither),
        ];
        let supports = [Support {
            node: 0,
            fix: [true; 3],
            spring: [p::<T>(0.0); 3],
        }];
        let loads = [NodalLoad {
            node: 2,
            force: [-5.0, -10.0, 0.0].map(p::<T>),
        }];
        let member_loads = [MemberLoad {
            member: 0,
            fef: [0.0, 5.0, 3.0, 0.0, 5.0, -3.0].map(p::<T>),
        }];
        let f = Frame {
            nodes: &nodes,
            members: &members,
            supports: &supports,
            loads: &loads,
            member_loads: &member_loads,
        };
        let z = vec![p::<T>(0.0); 9];
        let fresh = || (vec![p::<T>(0.0); 90], z.clone(), z.clone());
        let both = |d: &[T], r: &[T]| bits(Ok::<_, Error>(d.iter().chain(r).copied()));
        let with = |tail: &[f64]| [frame_args(), tail.to_vec()].concat();
        let (mut w, mut d, mut r) = fresh();
        frame::frame_solve(&f, &mut w, &mut d, &mut r).unwrap();
        assert_eq!(got::<T>(23, &frame_args()), both(&d, &r));
        let mut forces = [[p::<T>(0.0); 6]; 2];
        frame::member_end_forces(&f, &d, &mut forces).unwrap();
        let dv: Vec<f64> = d.iter().map(|v| v.to_f64()).collect();
        assert_eq!(
            got::<T>(24, &with(&dv)),
            bits(Ok::<_, Error>(forces.into_iter().flatten()))
        );
        let (mut w, mut d, mut r) = fresh();
        let axial = [p::<T>(-5.0), p(-5.0)];
        frame::frame_solve_with_axial(&f, &axial, &mut w, &mut d, &mut r).unwrap();
        assert_eq!(got::<T>(33, &with(&[-5.0, -5.0])), both(&d, &r));
        let (mut w, mut d, mut r) = fresh();
        let mut ax = [p::<T>(0.0); 2];
        let tol = p::<T>(1e-3);
        let steps = frame::frame_solve_p_delta(&f, 50, tol, &mut ax, &mut w, &mut d, &mut r);
        let mut want = both(&d, &r);
        want.extend(ax.iter().map(|v| v.to_f64().to_bits()));
        want.push(f64::from(u32::try_from(steps.unwrap()).unwrap()).to_bits());
        assert_eq!(got::<T>(34, &with(&[50.0, 1e-3])), want);
        let (mut w, mut d, mut r) = fresh();
        let mut presc = [0.0; 9];
        presc[1] = 0.002;
        let pres = presc.map(p::<T>);
        frame::frame_solve_prescribed(&f, &pres, &mut w, &mut d, &mut r).unwrap();
        assert_eq!(got::<T>(35, &with(&presc)), both(&d, &r));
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
    fn core_errors_more_functions() {
        let (status, d) = detail_of(11, &[1.0, 1.0, 0.0, 1.0, 0.0]);
        assert_eq!((status, field(&d)), (1281, b"l".to_vec()));
        let (status, d) = detail_of(14, &[0.0, 0.004, 1e-5, 1e-5, 1.0, 1.0, 0.3]);
        assert_eq!((status, field(&d)), (257, b"e".to_vec()));
        let q = [0.0; 6];
        let (status, d) = detail_of(15, &[&q[..], &[1.0, 1.0, 4.0, 9.0]].concat());
        assert_eq!((status, field(&d)), (1281, b"x".to_vec()));
        let (status, d) = detail_of(22, &[truss_args(), vec![0.0; 5]].concat());
        assert_eq!((status, field(&d)), (513, b"disp".to_vec()));
        let (status, d) = detail_of(24, &[frame_args(), vec![0.0; 8]].concat());
        assert_eq!((status, field(&d)), (513, b"disp".to_vec()));
    }

    #[test]
    fn wrong_counts_more_functions() {
        for function in [11_u32, 14, 15, 21, 22, 23, 24, 30, 33, 34, 35, 41, 42] {
            STATE.with_borrow_mut(|s| {
                s.args = vec![1.0, 2.0];
                s.result = vec![1.0];
            });
            assert_eq!(run::<f64>(function), 100);
            assert!(STATE.with_borrow(|s| s.result.is_empty()));
            assert_eq!(run::<f32>(function), 100);
        }
        assert_eq!(detail_of(23, &[&frame_args()[..], &[1.0]].concat()).0, 100);
        assert_eq!(detail_of(21, &[1e9, 0.0, 0.0, 0.0]).0, 100);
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
    fn wrong_calls_give_100_and_no_result() {
        for (function, args) in [
            (0_u32, vec![1.0]),
            (0, vec![0.0; 5]),
            (43, vec![]),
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
        assert_eq!(FUNCTION_NAMES.len(), C_EXPORT_COUNT + 18);
        assert_eq!(rm_frame_wasm_function_count(), 43);
        assert_eq!(rm_frame_wasm_function_name(43), 0);
        // Native addresses do not fit in 32 bits, so only the size limit is checked here.
        assert_eq!(rm_frame_wasm_args(16_777_217), 0);
    }
}
