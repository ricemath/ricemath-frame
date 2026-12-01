//! Linear elastic analysis of a plane frame: displacements, reactions, member end forces.
//!
//! Status: implemented. Row `FRAME-SOLVE` writes this module and its test file `tests/frame.rs`,
//! and sets `status: implemented` in `spec/frame.yaml`.
//! It uses the module `release` (row `RELEASES`).
//!
//! The model is `crate::model::Frame` (nodes, members with end releases, supports, nodal
//! loads, member loads as local fixed-end forces). A node has the degrees of freedom
//! `ux, uy, rz`: global index `3 * node + j`. Results go into caller slices: `disp` and
//! `react` hold one value per degree of freedom (`n = frame.dofs()`), `work` holds at least
//! `crate::model::work_len(n) = n * (n + 1)` values, and `out` of `member_end_forces` one
//! `[N1, V1, M1, N2, V2, M2]` per member (local axes, forces on the member). The reaction of
//! a fixed component is the force or moment that the support applies to the node; of a
//! spring component `-spring * u`; of a free component 0. A node rotation with no stiffness
//! (every member end at the node released, no rotational support or spring) is a mechanism:
//! `Error::Unstable`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn frame_solve<T: Float>(frame: &Frame<'_, T>, work: &mut [T], disp: &mut [T],
//!     react: &mut [T]) -> Result<(), Error>
//! pub fn member_end_forces<T: Float>(frame: &Frame<'_, T>, disp: &[T], out: &mut [[T; 6]])
//!     -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/frame.yaml` | `frame_solve`, `member_end_forces` | `values.tsv frame_solve`, `member_end_forces` |
//!
//! Input rules (checked first, in this order): `frame.check()` (names `nodes`, `members`,
//! `supports`, `loads`, `member_loads`); then `frame_solve`:
//! `crate::model::check_slices(n, work, disp, react)` (`work`, `disp`, `react`);
//! `member_end_forces`: `disp.len() == n` (`disp`), `out.len() == frame.members.len()`
//! (`out`). A mechanism: `Error::Unstable { dof }` with the global degree of freedom of the
//! failed pivot. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `element`, `to_global`, `rotate`, `solve`):
//!
//! ```text
//! T u (local from global) per end: [c*x + s*y, c*y - s*x, rz]; T^T q: [c*x - s*y, s*x + c*y, m]
//! Per member (in order): (c, s, l) = crate::element::direction(start node, end node);
//!   k = crate::release::released_local_stiffness(e, area, inertia, l, release);
//!   fef = the sum (start from 0, in the order of frame.member_loads) of the fef of its
//!         member loads, then crate::release::released_fixed_end(l, fef, release);
//!   kg = crate::element::frame_global_stiffness(...) when release is Neither, else
//!        T^T k T: kt[r][c] = sum over m in order (from 0) of k[r][m] * t[m][c], then
//!        kg[r][c] = sum over m in order (from 0) of t[m][r] * kt[m][c]
//!        (t = the 6x6 block rotation [[c, s, 0], [-s, c, 0], [0, 0, 1]] twice)
//! 1. fixed and spring per dof as in the module truss; free dofs in index order 0..nf.
//! 2. K = work[0 .. nf*nf] (row-major, set to 0), rhs = work[nf*nf .. nf*nf + nf] (set to 0).
//! 3. For each member in order: subtract T^T fef from rhs at its free dofs, then add kg[a][b]
//!    to K for each pair of free dofs (dof list [3s, 3s+1, 3s+2, 3e, 3e+1, 3e+2]).
//! 4. For each load in order: add force[j] to rhs at each free dof of its node.
//! 5. Add spring[d] to the diagonal of K for each free dof d.
//! 6. crate::linalg::ldlt_solve(K, rhs); Unstable { dof: j } becomes Unstable { dof: the
//!    global index of free number j }.
//! 7. disp: the solution at the free dofs, 0 at the fixed dofs.
//! 8. react = 0; for each member in order: q[r] = (sum over m in order, from 0, of
//!    k[r][m] * ul[m]) + fef[r] with ul = T u_e; add T^T q to react at its fixed dofs. Then
//!    for each load in order subtract force[j] at its fixed dofs. Then react[d] =
//!    -(spring[d] * disp[d]) at each free dof.
//! member_end_forces: q of step 8 for each member.
//! ```

use crate::element::{direction, frame_global_stiffness};
use crate::error::{Error, invalid, values};
use crate::float::Float;
use crate::model::{Frame, Member, Release, check_slices};
use crate::release::{released_fixed_end, released_local_stiffness};

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}
fn add<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = *x + v;
    }
}
fn restraint<T: Float>(f: &Frame<'_, T>, d: usize) -> (bool, T) {
    let (mut fixed, mut spring) = (false, T::ZERO);
    for s in f.supports.iter().filter(|s| s.node == d / 3) {
        fixed |= s.fix.get(d % 3).copied().unwrap_or(false);
        spring = spring + get(&s.spring, d % 3);
    }
    (fixed, spring)
}
fn free<T: Float>(f: &Frame<'_, T>, d: usize) -> Option<usize> {
    (!restraint(f, d).0).then(|| (0..d).filter(|&i| !restraint(f, i).0).count())
}
fn dofs<T>(m: &Member<T>) -> [usize; 6] {
    let (a, b) = (3 * m.start, 3 * m.end);
    [a, a + 1, a + 2, b, b + 1, b + 2]
}
fn rotate<T: Float>(v: [T; 6], c: T, s: T) -> [T; 6] {
    [
        c * v[0] + s * v[1],
        c * v[1] - s * v[0],
        v[2],
        c * v[3] + s * v[4],
        c * v[4] - s * v[3],
        v[5],
    ]
}
struct Parts<T> {
    c: T,
    s: T,
    k: [[T; 6]; 6],
    fef: [T; 6],
}
fn parts<T: Float>(f: &Frame<'_, T>, i: usize, m: &Member<T>) -> Result<Parts<T>, Error> {
    let a = f.nodes.get(m.start).copied().unwrap_or([T::ZERO; 2]);
    let b = f.nodes.get(m.end).copied().unwrap_or([T::ZERO; 2]);
    let (c, s, l) = direction(a, b)?;
    let k = released_local_stiffness(m.e, m.area, m.inertia, l, m.release)?;
    let mut fef = [T::ZERO; 6];
    for load in f.member_loads.iter().filter(|load| load.member == i) {
        for (v, x) in fef.iter_mut().zip(load.fef) {
            *v = *v + x;
        }
    }
    let fef = released_fixed_end(l, values(fef)?, m.release)?;
    Ok(Parts { c, s, k, fef })
}
fn global<T: Float>(p: &Parts<T>) -> [[T; 6]; 6] {
    let (c, s, z, o) = (p.c, p.s, T::ZERO, T::ONE);
    let t = [
        [c, s, z, z, z, z],
        [-s, c, z, z, z, z],
        [z, z, o, z, z, z],
        [z, z, z, c, s, z],
        [z, z, z, -s, c, z],
        [z, z, z, z, z, o],
    ];
    let mut kt = [[z; 6]; 6];
    for (out, row) in kt.iter_mut().zip(p.k) {
        for (j, v) in out.iter_mut().enumerate() {
            for (x, tr) in row.iter().zip(t) {
                *v = *v + *x * get(&tr, j);
            }
        }
    }
    let mut kg = [[z; 6]; 6];
    for (i, row) in kg.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            for (tr, kr) in t.iter().zip(kt) {
                *v = *v + get(tr, i) * get(&kr, j);
            }
        }
    }
    kg
}
fn forces<T: Float>(p: &Parts<T>, ds: [usize; 6], u: &[T]) -> Result<[T; 6], Error> {
    let ul = rotate(ds.map(|d| get(u, d)), p.c, p.s);
    let mut q = p.fef;
    for ((v, row), fef) in q.iter_mut().zip(p.k).zip(p.fef) {
        let mut sum = T::ZERO;
        for (x, y) in row.iter().zip(ul) {
            sum = sum + *x * y;
        }
        *v = sum + fef;
    }
    values(q)
}

/// Solves `K u = P - sum(T^T fef)` and recovers support reactions.
/// Checks `frame.check()`, then the lengths of `work`, `disp`, and `react` in order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid model or slice lengths,
/// [`Error::Unstable`] for a mechanism, and [`Error::NoValue`] for nonfinite results.
///
/// # Examples
/// ```
/// use ricemath_frame::{Frame, frame::frame_solve};
/// let f = Frame::<f64> { nodes: &[], members: &[], supports: &[], loads: &[], member_loads: &[] };
/// frame_solve(&f, &mut [], &mut [], &mut []).unwrap(); // Empty solution is exact.
/// ```
pub fn frame_solve<T: Float>(
    frame: &Frame<'_, T>,
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    frame.check()?;
    let n = frame.dofs();
    check_slices(n, work, disp, react)?;
    let nf = (0..n).filter(|&d| !restraint(frame, d).0).count();
    let (matrix, rest) = work.split_at_mut(nf * nf);
    let (rhs, _) = rest.split_at_mut(nf);
    matrix.fill(T::ZERO);
    rhs.fill(T::ZERO);
    for (i, m) in frame.members.iter().enumerate() {
        let p = parts(frame, i, m)?;
        let kg = if m.release == Release::Neither {
            frame_global_stiffness(
                m.e,
                m.area,
                m.inertia,
                frame.nodes.get(m.start).copied().unwrap_or([T::ZERO; 2]),
                frame.nodes.get(m.end).copied().unwrap_or([T::ZERO; 2]),
            )?
        } else {
            global(&p)
        };
        let fg = rotate(p.fef, p.c, -p.s);
        let ds = dofs(m);
        for ((d, v), row) in ds.iter().zip(fg).zip(kg) {
            if let Some(a) = free(frame, *d) {
                add(rhs, a, -v);
                for (d, x) in ds.iter().zip(row) {
                    if let Some(b) = free(frame, *d) {
                        add(matrix, a * nf + b, x);
                    }
                }
            }
        }
    }
    for load in frame.loads {
        for (j, v) in load.force.iter().enumerate() {
            if let Some(a) = free(frame, 3 * load.node + j) {
                add(rhs, a, *v);
            }
        }
    }
    for d in 0..n {
        if let Some(a) = free(frame, d) {
            add(matrix, a * nf + a, restraint(frame, d).1);
        }
    }
    crate::linalg::ldlt_solve(matrix, rhs).map_err(|e| match e {
        Error::Unstable { dof } => Error::Unstable {
            dof: (0..n)
                .filter(|&d| !restraint(frame, d).0)
                .nth(dof)
                .unwrap_or(n),
        },
        other => other,
    })?;
    for (d, u) in disp.iter_mut().enumerate() {
        *u = free(frame, d).map_or(T::ZERO, |a| get(rhs, a));
        values([*u])?;
    }
    reactions(frame, disp, react)
}

fn reactions<T: Float>(frame: &Frame<'_, T>, disp: &[T], react: &mut [T]) -> Result<(), Error> {
    react.fill(T::ZERO);
    for (i, m) in frame.members.iter().enumerate() {
        let p = parts(frame, i, m)?;
        let ds = dofs(m);
        let q = rotate(forces(&p, ds, disp)?, p.c, -p.s);
        for (d, v) in ds.iter().zip(q) {
            if restraint(frame, *d).0 {
                add(react, *d, v);
            }
        }
    }
    for load in frame.loads {
        for (j, v) in load.force.iter().enumerate() {
            let d = 3 * load.node + j;
            if restraint(frame, d).0 {
                add(react, d, -*v);
            }
        }
    }
    for (d, r) in react.iter_mut().enumerate() {
        if !restraint(frame, d).0 {
            *r = -(restraint(frame, d).1 * get(disp, d));
        }
        values([*r])?;
    }
    Ok(())
}

/// Recovers local forces on each member, `q = k T u + fef`.
/// Checks `frame.check()`, then `disp.len() == frame.dofs()` and one `out` per member.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid model or slice length and
/// [`Error::NoValue`] for nonfinite results.
///
/// # Examples
/// ```
/// use ricemath_frame::{Frame, frame::member_end_forces};
/// let f = Frame::<f32> { nodes: &[], members: &[], supports: &[], loads: &[], member_loads: &[] };
/// member_end_forces(&f, &[], &mut []).unwrap(); // Exact empty force vector.
/// ```
pub fn member_end_forces<T: Float>(
    frame: &Frame<'_, T>,
    disp: &[T],
    out: &mut [[T; 6]],
) -> Result<(), Error> {
    frame.check()?;
    if disp.len() != frame.dofs() {
        return Err(invalid("disp", "must hold one value per degree of freedom"));
    }
    if out.len() != frame.members.len() {
        return Err(invalid("out", "must hold one vector per member"));
    }
    for (i, (m, q)) in frame.members.iter().zip(out).enumerate() {
        *q = forces(&parts(frame, i, m)?, dofs(m), disp)?;
    }
    Ok(())
}
